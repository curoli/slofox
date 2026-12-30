"""Optional Linux integration checks; run with /usr/bin/python3 -B tests/live-window-helper.py.

Only a private, simulated portal and generated test patterns are used.
"""
import importlib.util
import io
import os
from pathlib import Path
import struct
import subprocess
import sys
import unittest

HELPER = Path(__file__).resolve().parents[1] / "scripts" / "live-window.py"
spec = importlib.util.spec_from_file_location("live_window_helper", HELPER)
helper = importlib.util.module_from_spec(spec)
spec.loader.exec_module(helper)
Gst, Gio, GLib = helper.Gst, helper.Gio, helper.GLib
Gst.init(None)


class TestVideo(unittest.TestCase):
    def test_video_frame_format_and_aspect(self):
        for width, height in [(320, 240), (2560, 1080), (1080, 1920)]:
            with self.subTest(width=width, height=height):
                source = Gst.ElementFactory.make("videotestsrc")
                source.set_property("num-buffers", 2)
                source.set_property("pattern", "ball")
                box = Gst.Bin.new(None)
                caps = Gst.ElementFactory.make("capsfilter")
                caps.set_property("caps", Gst.Caps.from_string(
                    f"video/x-raw,width={width},height={height},framerate=30/1"
                ))
                box.add(source)
                box.add(caps)
                self.assertTrue(source.link(caps))
                box.add_pad(Gst.GhostPad.new("src", caps.get_static_pad("src")))
                pipeline, sink = helper.video_pipeline(box)
                sink.set_property("emit-signals", False)
                sink.set_property("drop", False)
                try:
                    self.assertNotEqual(pipeline.set_state(Gst.State.PLAYING), Gst.StateChangeReturn.FAILURE)
                    images = []
                    for _ in range(2):
                        output = io.BytesIO()
                        self.assertEqual(helper.emit_sample(sink, output), Gst.FlowReturn.OK)
                        data = output.getvalue()
                        magic, w, h = struct.unpack("<4sII", data[:12])
                        self.assertEqual(magic, b"SFX1")
                        self.assertLessEqual(w, helper.MAX_WIDTH)
                        self.assertLessEqual(h, helper.MAX_HEIGHT)
                        self.assertAlmostEqual(w / h, width / height, delta=0.005)
                        self.assertEqual(len(data), 12 + w * h * 4)
                        images.append(data)
                    self.assertNotEqual(*images)
                finally:
                    pipeline.set_state(Gst.State.NULL)


class TestPortal(unittest.TestCase):
    def test_cancellation_and_no_unapproved_capture(self):
        # Always create our own private bus before registering a simulated portal.
        daemon = subprocess.Popen(
            ["dbus-daemon", "--session", "--nofork", "--print-address=1"],
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True
        )
        self.addCleanup(daemon.wait, 5)
        self.addCleanup(daemon.terminate)
        address = daemon.stdout.readline().strip()
        daemon.stdout.close()
        self.assertTrue(address)
        bus = Gio.DBusConnection.new_for_address_sync(
            address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT |
            Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None
        )
        requested = bus.call_sync(
            "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
            "RequestName", GLib.Variant("(su)", (helper.BUS, 4)),
            GLib.VariantType.new("(u)"), Gio.DBusCallFlags.NONE, 3000, None
        ).unpack()[0]
        self.assertEqual(requested, 1, "Run this test in an isolated dbus-run-session")
        cast = Gio.DBusNodeInfo.new_for_xml(f"""<node><interface name="{helper.CAST}">
        <method name="CreateSession"><arg type="a{{sv}}" direction="in"/><arg type="o" direction="out"/></method>
        <method name="SelectSources"><arg type="o" direction="in"/><arg type="a{{sv}}" direction="in"/><arg type="o" direction="out"/></method>
        <method name="Start"><arg type="o" direction="in"/><arg type="s" direction="in"/><arg type="a{{sv}}" direction="in"/><arg type="o" direction="out"/></method>
        <method name="OpenPipeWireRemote"><arg type="o" direction="in"/><arg type="a{{sv}}" direction="in"/><arg type="h" direction="out"/></method>
        <property name="AvailableCursorModes" type="u" access="read"/>
        </interface></node>""").interfaces[0]
        session_iface = Gio.DBusNodeInfo.new_for_xml(f"""<node><interface name="{helper.SESSION}">
        <method name="Close"/></interface></node>""").interfaces[0]
        calls = []
        selection = {}
        session_path = helper.OBJECT + "/session/test/session"
        loop = GLib.MainLoop()

        def close(_bus, _sender, _path, _interface, method, _args, invocation):
            calls.append(method)
            invocation.return_value(None)

        registrations = [bus.register_object(session_path, session_iface, close, None, None)]

        def handle(_bus, sender, _path, _interface, method, args, invocation):
            calls.append(method)
            values = args.unpack()[-1]
            path = f"{helper.OBJECT}/request/{sender[1:].replace('.', '_')}/{values['handle_token']}"
            if method == "CreateSession":
                response = (0, {"session_handle": GLib.Variant("s", session_path)})
            elif method == "SelectSources":
                selection.update(values)
                response = (0, {})
            elif method == "Start":
                response = (1, {})
            else:
                invocation.return_dbus_error("org.freedesktop.DBus.Error.Failed", "Unexpected capture")
                return
            invocation.return_value(GLib.Variant("(o)", (path,)))
            bus.emit_signal(sender, path, helper.REQUEST, "Response", GLib.Variant("(ua{sv})", response))

        registrations.append(bus.register_object(
            helper.OBJECT, cast, handle, lambda *_: GLib.Variant("u", 3), None
        ))
        child = subprocess.Popen(
            [sys.executable, "-I", "-u", str(HELPER)],
            stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
            env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address)
        )

        def poll():
            if child.poll() is not None:
                loop.quit()
                return False
            return True

        GLib.timeout_add(25, poll)
        timeout = GLib.timeout_add_seconds(8, lambda: (loop.quit(), False)[1])
        try:
            loop.run()
            self.assertIsNotNone(child.poll(), "helper never exited")
            output, error = child.communicate()
            self.assertEqual(output, b"")
            self.assertNotEqual(child.returncode, 0)
            self.assertIn(b"cancelled or denied", error)
            self.assertEqual(calls, ["CreateSession", "SelectSources", "Start", "Close"])
            self.assertEqual(selection["types"], 2)
            self.assertFalse(selection["multiple"])
            self.assertEqual(selection["cursor_mode"], 2)
            self.assertNotIn("restore_token", selection)
        finally:
            if child.poll() is None:
                child.kill()
                child.communicate()
            if GLib.MainContext.default().find_source_by_id(timeout):
                GLib.source_remove(timeout)
            for registration in registrations:
                bus.unregister_object(registration)
            bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus",
                          "org.freedesktop.DBus", "ReleaseName",
                          GLib.Variant("(s)", (helper.BUS,)), None,
                          Gio.DBusCallFlags.NONE, 3000, None)


if __name__ == "__main__":
    unittest.main()

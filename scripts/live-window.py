"""Private Slofox helper: user-approved portal window -> bounded RGBA frames.

Only stdout carries frames. The parent owns stdin; EOF also stops capture when
the parent crashes (including while the portal chooser is open).
"""
import os
import struct
import sys
import threading
import time
import uuid

import gi

gi.require_version("Gst", "1.0")
gi.require_version("GstVideo", "1.0")
from gi.repository import Gio, GLib, Gst, GstVideo

BUS = "org.freedesktop.portal.Desktop"
OBJECT = "/org/freedesktop/portal/desktop"
CAST = "org.freedesktop.portal" + ".ScreenCast"
REQUEST = "org.freedesktop.portal" + ".Request"
SESSION = "org.freedesktop.portal" + ".Session"
MAX_WIDTH = 1920
MAX_HEIGHT = 1080


def parent_watch():
    sys.stdin.buffer.read(1)
    os._exit(0)


def request(bus, method, parameters, token, timeout_seconds=30):
    # Subscribe before calling to avoid missing a fast portal response.
    sender = bus.get_unique_name()[1:].replace(".", "_")
    expected = f"{OBJECT}/request/{sender}/{token}"
    loop = GLib.MainLoop()
    result = []

    def response(_bus, _sender, _path, _iface, _signal, value):
        result.append(value.unpack())
        loop.quit()

    subscription = bus.signal_subscribe(
        BUS, REQUEST, "Response", expected, None, Gio.DBusSignalFlags.NONE, response
    )
    timer = GLib.timeout_add_seconds(timeout_seconds, lambda: (loop.quit(), False)[1])
    try:
        (handle,) = bus.call_sync(
            BUS, OBJECT, CAST, method, parameters, GLib.VariantType.new("(o)"),
            Gio.DBusCallFlags.NONE, 15000, None
        ).unpack()
        if handle != expected:
            raise RuntimeError("Unexpected portal request handle")
        if not result:
            loop.run()
        if not result:
            raise RuntimeError("Window selection timed out")
        code, values = result[0]
        if code != 0:
            raise RuntimeError("Window selection cancelled or denied")
        return values
    finally:
        if GLib.MainContext.default().find_source_by_id(timer):
            GLib.source_remove(timer)
        bus.signal_unsubscribe(subscription)


def token():
    return "slofox_" + uuid.uuid4().hex


def opts(**values):
    return {k: GLib.Variant(t, v) for k, (t, v) in values.items()}


def emit_sample(sink, output):
    sample = sink.emit("pull-sample")
    if sample is None:
        return Gst.FlowReturn.EOS
    caps = sample.get_caps()
    info = GstVideo.VideoInfo.new_from_caps(caps)
    width, height = info.width, info.height
    if not (1 <= width <= MAX_WIDTH and 1 <= height <= MAX_HEIGHT):
        raise RuntimeError("Unexpected video dimensions")
    buffer = sample.get_buffer()
    meta = GstVideo.buffer_get_video_meta(buffer)
    stride = meta.stride[0] if meta else info.stride[0]
    offset = meta.offset[0] if meta else info.offset[0]
    ok, mapping = buffer.map(Gst.MapFlags.READ)
    if not ok:
        raise RuntimeError("Cannot map video frame")
    try:
        data = memoryview(mapping.data)
        row = width * 4
        if stride < row or offset < 0 or offset + (height - 1) * stride + row > len(data):
            raise RuntimeError("Invalid RGBA frame layout")
        output.write(struct.pack("<4sII", b"SFX1", width, height))
        if stride == row:
            output.write(data[offset:offset + row * height])
        else:
            for y in range(height):
                start = offset + y * stride
                output.write(data[start:start + row])
        output.flush()
    finally:
        buffer.unmap(mapping)
    return Gst.FlowReturn.OK


def video_pipeline(source):
    pipeline = Gst.Pipeline.new("slofox-window-video")
    convert = Gst.ElementFactory.make("videoconvert")
    scale = Gst.ElementFactory.make("videoscale")
    filt = Gst.ElementFactory.make("capsfilter")
    sink = Gst.ElementFactory.make("appsink")
    elements = [source, convert, scale, filt, sink]
    if any(element is None for element in elements):
        raise RuntimeError("Install GStreamer PipeWire and base plugins")
    # A range retains the native size/aspect where possible. Negotiate square
    # pixels and a bounded raw RGBA frame, not an encoded video stream.
    filt.set_property("caps", Gst.Caps.from_string(
        f"video/x-raw,format=RGBA,width=(int)[1,{MAX_WIDTH}],"
        f"height=(int)[1,{MAX_HEIGHT}],"
        "pixel-aspect-ratio=1/1"
    ))
    sink.set_property("emit-signals", True)
    sink.set_property("sync", False)
    sink.set_property("max-buffers", 1)
    sink.set_property("drop", True)
    for element in elements:
        pipeline.add(element)
    for a, b in zip(elements, elements[1:]):
        if not a.link(b):
            raise RuntimeError("Unable to link video pipeline")
    return pipeline, sink



def limit_video_rate(pad):
    # A compositor can repeat an unchanged frame or restart its timestamps
    # when the source reconnects. Limit by monotonic arrival time instead of
    # videorate/PTS, which may discard those frames for many seconds.
    last = -1.0

    def limit(_pad, _info):
        nonlocal last
        now = time.monotonic()
        if now - last < 1 / 30:
            return Gst.PadProbeReturn.DROP
        last = now
        return Gst.PadProbeReturn.OK

    pad.add_probe(Gst.PadProbeType.BUFFER, limit)


def capture():
    Gst.init(None)
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    session = None
    pipeline = None
    subscription = None
    loop = GLib.MainLoop()
    problem = []

    def fail(message):
        if not problem:
            problem.append(str(message))
        loop.quit()
        return False

    def closed(*_args):
        fail("Window sharing ended")

    try:
        t = token()
        session = request(bus, "CreateSession", GLib.Variant(
            "(a{sv})", (opts(handle_token=("s", t), session_handle_token=("s", token())),)
        ), t)["session_handle"]
        subscription = bus.signal_subscribe(
            BUS, SESSION, "Closed", session, None, Gio.DBusSignalFlags.NONE, closed
        )
        t = token()
        selection = opts(handle_token=("s", t), types=("u", 2), multiple=("b", False))
        try:
            available = bus.call_sync(
                BUS, OBJECT, "org.freedesktop.DBus.Properties", "Get",
                GLib.Variant("(ss)", (CAST, "AvailableCursorModes")),
                GLib.VariantType.new("(v)"), Gio.DBusCallFlags.NONE, 3000, None
            ).unpack()[0]
            if available & 2:
                selection["cursor_mode"] = GLib.Variant("u", 2)
        except GLib.Error:
            pass  # Older portals default to a hidden cursor.
        request(bus, "SelectSources", GLib.Variant("(oa{sv})", (session, selection)), t)
        t = token()
        streams = request(bus, "Start", GLib.Variant(
            "(osa{sv})", (session, "", opts(handle_token=("s", t)))
        ), t, timeout_seconds=300)["streams"]
        if problem or len(streams) != 1:
            raise RuntimeError("Select exactly one application window")
        node, properties = streams[0]
        if properties.get("source_type", 2) != 2:
            raise RuntimeError("Select an application window, not a monitor")
        reply, fds = bus.call_with_unix_fd_list_sync(
            BUS, OBJECT, CAST, "OpenPipeWireRemote", GLib.Variant("(oa{sv})", (session, {})),
            GLib.VariantType.new("(h)"), Gio.DBusCallFlags.NONE, 15000, None, None
        )
        fd = fds.get(reply.unpack()[0])
        source = Gst.ElementFactory.make("pipewiresrc")
        if source is None:
            raise RuntimeError("Install gstreamer1.0-pipewire")
        source.set_property("fd", fd)
        source.set_property("keepalive-time", 1000)
        # New portals may supply a stable PipeWire object serial. The older
        # node ID remains supported by the portal's restricted connection.
        serial = properties.get("pipewire-serial")
        if serial is not None:
            source.set_property("target-object", str(serial))
        else:
            source.set_property("path", str(node))
        limit_video_rate(source.get_static_pad("src"))
        pipeline, sink = video_pipeline(source)

        def sample_callback(element):
            try:
                return emit_sample(element, sys.stdout.buffer)
            except Exception as exc:
                GLib.idle_add(fail, f"Video frame error: {exc}")
                return Gst.FlowReturn.ERROR

        sink.connect("new-sample", sample_callback)
        gst_bus = pipeline.get_bus()
        gst_bus.add_signal_watch()
        gst_bus.connect("message::error", lambda _b, msg: fail(msg.parse_error()[0]))
        gst_bus.connect("message::eos", lambda *_: fail("Window sharing ended"))
        if pipeline.set_state(Gst.State.PLAYING) == Gst.StateChangeReturn.FAILURE:
            raise RuntimeError("Unable to start window video stream")
        if not problem:
            loop.run()
        if problem:
            raise RuntimeError(problem[0])
    finally:
        if pipeline:
            pipeline.set_state(Gst.State.NULL)
        if subscription is not None:
            bus.signal_unsubscribe(subscription)
        if session:
            try:
                bus.call_sync(BUS, session, SESSION, "Close", None, None,
                              Gio.DBusCallFlags.NONE, 1000, None)
            except GLib.Error:
                pass


if __name__ == "__main__":
    threading.Thread(target=parent_watch, daemon=True).start()
    try:
        capture()
    except Exception as exc:
        # Keep UI errors short and on stderr, never frame stdout.
        print(str(exc).replace("\n", " ")[:200], file=sys.stderr, flush=True)
        sys.exit(1)

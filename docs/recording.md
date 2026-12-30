# Recording and audio routing (Linux / PipeWire)

[Back to Slofox](../README.md) · [Studio guide](studio.md)

## Prepare a recording

Start `slofox` or `slofox --shorts` without `--demo`. The app opens idle
and does not capture audio or alter audio routing until preparation. The
synthetic demo never opens live audio devices. Use headphones to avoid the AI
voice being picked up by your microphone.

1. Open a ChatGPT voice session in Firefox, another browser or the desktop app
   and let it speak. In Slofox press **F3** (or F2 → Recording setup), click
   **Refresh sources**, and choose the exact active playback stream. Select by
   application/media title and binary when available. Resolve ambiguous
   duplicate streams before proceeding; Slofox does not guess which one is AI.
2. Choose your microphone. Device selection alone does not open either source.
3. Click **Prepare recording**. Slofox creates the dedicated `Slofox Browser`
   virtual output if needed, forwards it to the previous listening output,
   routes only the identified playback stream and starts two independent
   local captures. Both statuses and RMS meters should be live. Only Jati
   should react to the AI voice, and only Oli to your microphone.
4. If a stream is recreated with the same unique identity it is matched again.
   If a source disappears, becomes ambiguous, or the microphone disconnects,
   stop and refresh/reselect. A manual move of the playback stream is respected;
   if the dedicated sink has unrelated playback, resolve it before recording.
   If your headphones/default output change, Stop and Prepare again.
5. Close setup/settings, hide diagnostics with **H**, then record in OBS.
   Stop the OBS recording first; return to F3 and click **Stop / Cancel**.
   Slofox stops its owned captures, restores the previously verified audio
   route when safe and releases its owned loopback. Closing the app also
   releases owned resources. It does not kill a compatible externally owned
   loopback or silently fall back to another microphone.

## OBS Studio

Slofox supplies the animated window, not a video encoder or audio recorder.
OBS captures the original independent voices directly. On GNOME/Wayland:

1. Create a separate OBS profile and scene collection for each aspect ratio you
   record. Set base canvas and output to **1280 × 720, 30 fps** (Classic) or
   **720 × 1280, 30 fps** (Shorts).
2. Add **Screen Capture (PipeWire)** / **Window Capture (PipeWire)**. Choose the
   Slofox window in GNOME's sharing dialog and fit the source to the canvas.
3. Add **Audio Output Capture (PulseAudio)** for `Slofox Browser`
   (`slofox_browser.monitor`; prepare Slofox first) and **Audio Input Capture
   (PulseAudio)** for the same microphone selected in F3. PipeWire's PulseAudio
   compatibility service exposes both. Names of sources vary by OBS version.
4. Disable duplicate global Desktop Audio/Mic sources and monitoring of these
   inputs (to avoid echo/feed-back). In Advanced Audio Properties place both
   voices on the mixed track and, optionally, each on a separate additional track.
   Record MKV for separate tracks; OBS can remux later.
5. Make a short test with alternating and overlapping speech. Adjust individual
   Slofox mouth delay or OBS synchronization offsets as needed. Hide diagnostics
   and close menus before the real recording. OBS does not start/stop automatically.

If you created a matching profile and collection named `Slofox Recording`, open
it after preparation with `obs --collection 'Slofox Recording' --profile 'Slofox Recording'`.

## Troubleshooting

- AI audible but Jati's meter stays at zero: let the AI speak, refresh F3 and
  select its current unique playback stream. Voice sessions can recreate a
  stream; the old title or output may no longer be valid. Check `pavucontrol`
  Playback if the issue persists. Stop and prepare again rather than route all
  browser audio or capture a different mic by accident.
- No Oli movement: check the microphone selected in F3 and verify that the meter
  responds to speech. Adjust microphone gain/threshold in F2 if needed.
- Delays: independently tune the animation delay for each channel (up to 2000 ms).
  Gains/threshold affect animation, never OBS audio levels.
- No sound in OBS: check the two selected sources, tracks and monitoring. Do a
  short recording and play it back. Test end-to-end synchronization on the actual
  recording machine.

## Explicit command-line audio routing (advanced)

Use the interactive F3 workflow for most sessions. Explicit `--browser`,
`--route-browser-tab`, `--browser-application` or `--microphone` chooses a manual
capture path (unless `--demo` is set). To use your own dedicated sink:

```sh
bash scripts/browser-audio.sh  # keep running in a separate terminal
slofox --list-devices
slofox --browser slofox_browser --microphone auto
```

The script creates a temporary dedicated output forwarded to the listening
output. Route the intended browser stream in `pavucontrol` Playback, keeping
unrelated audio quiet. `--list-devices` lists exact PipeWire node names, object
serials, application and media titles. `auto` selects the default microphone.
For an explicit uniquely titled tab use:

```sh
slofox --route-browser-tab 'Exact conversation title' --browser-application Firefox
```

Matching uses the exact application/media title and WirePlumber `target.object`
metadata. Identical titles can be ambiguous; don't use broad matching with
unrelated audio. Stop Slofox before ending the companion script. If the script
or PipeWire is restarted, reconnect by restarting/Preparing again.

See [audio pipeline and tuning](audio.md) for analysis details and diagnostics.

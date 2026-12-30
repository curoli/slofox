# Development and visual QA

[Back to Slofox](../README.md) · [Architecture](architecture.md)

## Build and tests

Rust 1.95+, Linux with Vulkan driver and PipeWire (see README installation).

```sh
cargo run --locked -- --demo --clean
cargo build --release --locked -j 2
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The default test suite uses synthetic audio and does not open live audio
sources. The optional PipeWire integration tests use temporary virtual nodes
rather than the physical mic/speakers; they require a running PipeWire session:

```sh
cargo test --locked --test pipewire -- --ignored
```

For offline analysis of an audio recording you are authorized to process,
convert to mono float 48 kHz and use the audio-analysis example:

```sh
ffmpeg -v error -i /path/to/vowels.wav -ac 1 -ar 48000 -f f32le /tmp/vowels.f32
cargo run --locked --example analyze_audio -- /tmp/vowels.f32
```

The opt-in test `tests/private_vowels.rs` analyzes a private 25-second vocal
reference (not distributed). Only run it when you have the authorized reference.
The synthetic tests stand alone and do not claim perfect phoneme recognition.

```sh
SLOFOX_VOWELS_F32=/tmp/vowels.f32 cargo test --locked --test private_vowels -- --ignored --nocapture
```

## Reproducible screenshots and visual regression

Use the actual Bevy app, not concept art or a separately redrawn screenshot.
`--demo` means synthetic input: no PipeWire capture. Set a separate tuning
directory to avoid modifying the recording setup, hide diagnostics, freeze
artwork gaze and jaw when inspecting seams. In these examples 0 = left,
1 = front, 2 = right; fractional keys inspect interpolated pose. A value of
`--demo-jaw 0` holds closed mouths and a positive value opens them.

```sh
export SLOFOX_TUNING_DIR=/tmp/slofox-visual-qa
slofox --demo --clean --demo-gaze 1 --demo-jaw 0 --demo-gesture 0 --seconds 15 --screenshot /tmp/studio.png
slofox --demo --clean --portrait-preview --demo-gaze 0.5 --demo-jaw 0.85 --seconds 15 --screenshot /tmp/portrait.png
slofox --shorts --demo --clean --shorts-view wide --shorts-drinks
slofox --shorts --demo --clean --shorts-view jati
slofox --shorts --demo --clean --studio-layout demo --demo-screen /path/to/image.png
slofox --demo --clean --christmas --calendar-date 2026-12-24 --calendar-time 20:00
```

For a simultaneous-speaker test use `--demo --demo-overlap`. For deterministic
Shorts framing use `--shorts-view wide|jati|oli`; the automatic speaker director
is otherwise active. Allow enough time for artwork preparation before capturing
(extend `--screenshot-after` and `--seconds` if needed). Inspect both the studio
and portrait screenshots after geometry, lighting, materials or avatar changes.
Keep screenshots representative of the current installed app; avoid rendering
new character artwork just to make screenshots. Store current dated previews
under `docs/screenshots/`, and update documentation links in the same PR.

The current gallery is captured from the main build (`9a049d8`): 1280 × 720
Classic and 720 × 1280 Shorts. The two Christmas previews were rendered with
24 December 2026, 20:00 Europe/Berlin; the wide and demo/Shorts previews show
1 January 2027, 00:00. No live audio was used or user settings changed.

## Links

[Bevy](https://bevy.org/) · [PipeWire loopback](https://docs.pipewire.org/page_module_loopback.html)
· [PipeWire pw-record](https://docs.pipewire.org/page_man_pw-cat_1.html)
· [OBS window capture](https://obsproject.com/kb/window-capture-sources)


## Optional live-window helper tests

On Linux with the optional GStreamer/Python GI packages from the studio guide,
run `/usr/bin/python3 -B tests/live-window-helper.py -v`. The tests negotiate
synthetic animated video in several aspect ratios and exercise cancellation on
a private mock D-Bus portal. No desktop content or audio is captured. For real
desktop acceptance, open F2, select a harmless application window, verify moving
content in Classic and Shorts, switch to Talk and back, and stop sharing. Check
that the default or selected PNG returns and that OBS audio is unaffected.

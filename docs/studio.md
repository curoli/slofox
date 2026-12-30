# Studio, controls and configuration

[Back to Slofox](../README.md) · [Recording guide](recording.md)

## Classic and Shorts

Both modes use the same executable and two independent audio channels.
Start `slofox` for Classic (1280 × 720, 16:9) or `slofox --shorts` for Shorts
(720 × 1280, 9:16). Use `--shorts-width 540` for a 540 × 960 window. Close
and restart Slofox to change aspect ratio; F4/D changes layout **within** the
current mode. Set the matching OBS canvas separately.

| | Talk | Demo |
| --- | --- | --- |
| Classic | Seated hosts behind a desk. | The hosts and chairs slide outward, with a large monitor between them. |
| Shorts | Standing hosts in the ballroom; automatic speaker close-ups. | Presentation above, two fixed host portraits below. |

In Classic, **F2 → Portrait framing** shows a closer two-host view.

![Classic portrait framing](screenshots/classic-portrait-2026-12-30.png)

In Shorts Talk, after about 0.65 seconds of solo speech Slofox cuts to the
speaker's close-up. While they continue, it alternates between approximately
five seconds close-up and 1.8 seconds wide. Pauses under 1.4 seconds hold the
current view and pause the cut timer. A longer silence, another speaker or
both speaking returns to the full-length two-host view. Demo has no automatic
camera cuts. **Shorts host gap** in F2 (or `--shorts-gap`, range 0–0.30) adjusts
the distance in Talk, default 0.06.

### Show a presentation

Load a local PNG (up to 4096 × 4096 and 25 MB) using **F2 → Demo monitor image**
or `--demo-screen /path/to/image.png`. The image is fitted without stretching;
clear the field to restore the default sign. This is still-image display, not
live screen sharing. F4/D changes Talk/Demo; the recording session is independent.

```sh
slofox --studio-layout demo --demo-screen /path/to/image.png
slofox --shorts --studio-layout demo --demo-screen /path/to/image.png
```

### Date, time, decorations and drinks

Set F2 **Studio date** and **Studio time**, or pass `--calendar-date YYYY-MM-DD`
and `--calendar-time HH:MM` (24-hour local time). Without either option, Slofox
uses the local date/time at startup and keeps the studio timestamp fixed for the
session. Editing one preserves the other. Blank resets the respective setting
to the current local date/time. Skipped local times at the spring DST transition
are rejected; for the repeated hour in autumn the earlier occurrence is selected.
The title sign's subtitle is configurable (`--subtitle TEXT`, empty to hide it).
The calendar and the Shorts Moon update immediately. The Moon's illumination is
computed offline; its orientation is stylized, not location-specific (see
[architecture](architecture.md)).

In Classic, **F2 → Christmas decorations** adds a tree, gifts, Advent wreath,
lights, winter pictures and Christmas biscuits. It is off by default and
session-local. Both Christmas screenshots use **24 December 2026**, 20:00.

![Christmas close-up](screenshots/christmas-portrait-2026-12-24.png)

In Shorts, **T / F7** raises or lowers both hosts' lavender tonic glasses (lemon,
ice, straw and rosemary). Only their inward arms change. The glasses are
calibrated for the default gap 0.06; smaller gaps can overlap, larger gaps move
them apart. The pose persists across Shorts Talk, close-ups and Demo. The
close-up crop can hide the glass. Use `--shorts-drinks` to enable it at startup.
Date, time, gap and effects are not saved as tuning defaults.

## Keyboard and settings

| Key | Action |
| --- | --- |
| F2 | Open/close settings |
| F3 | Open/close recording setup |
| F4 / D | Toggle Talk/Demo (F4 works over menus) |
| F5 / − | Reduce the window while preserving aspect ratio |
| F6 / + | Enlarge the window while preserving aspect ratio |
| T / F7 | Toggle Shorts drinks (F7 works over menus) |
| H | Show/hide diagnostics |
| Esc | Cancel pending edit, close menu or quit |

Click an editable field, type and apply with Enter or **Apply edit**. Tab and
Shift+Tab move between controls; Enter also operates toggles. Scroll the menu
on a small window. Invalid values do not apply. F2/F3 are drawn in the window,
so close them before recording. Use the function keys rather than text
shortcuts while editing. Window-size changes are session-local and respect the
monitor bounds; they do not change OBS configuration.

**Save tuning** saves numeric and animation settings to
`~/.config/slofox/tuning.json` (or `$XDG_CONFIG_HOME/slofox/tuning.json`).
Explicit command-line values take precedence. Audio, device and media titles,
subtitle, studio date/time and command-only flags are not saved. Formant
normalization and terminal diagnostics apply on the next managed Prepare or CLI
restart, not while existing captures run. For an isolated settings directory use
`SLOFOX_TUNING_DIR=/path/to/tuning`.

## Command-line examples

```sh
slofox --help
slofox --shorts --shorts-width 540 --calendar-date 2027-01-01 --calendar-time 00:00
slofox --browser-gain 12 --microphone-gain 6 --threshold 0.012
slofox --browser-delay-ms 100 --microphone-delay-ms 50
slofox --demo --clean --seconds 12 --screenshot /tmp/slofox.png
```

Gains change mouth sensitivity, not recorded volume. Threshold is linear RMS.
Per-input delays postpone animation, maximum 2000 ms; use OBS offsets to shift
the actual recorded audio. `--fps` sets a pacing target from 15 to 120 fps;
performance depends on rendering load and device. `--clean` hides diagnostics.
`--screenshot` saves only the app window after five seconds by default; change
this with `--screenshot-after` and use a longer `--seconds`.

For deterministic screenshot/animation inspection, see [development](development.md).

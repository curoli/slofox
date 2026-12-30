# Architecture and artwork

[Back to Slofox](../README.md) · [Development](development.md) · [Audio pipeline](audio.md)

Slofox is a Rust/Bevy desktop application. It processes independent audio
signals into speech features and uses those features to animate the illustrated
hosts in an embedded studio. It does not rely on speech recognition or a remote
animation service. All bundled studio, avatar and font assets are built into the
binary. A typical run uses the installed executable alone; source photographs
are not distributed. User-supplied Demo PNGs are read locally.

## Modules

| Module | Responsibility |
| --- | --- |
| `src/main.rs` | Bevy app, systems, inputs/animation coordination and window |
| `src/audio.rs`, `src/formants.rs` | PipeWire capture, feature buffers, RMS and local spectral/resonance analysis |
| `src/recording.rs`, `src/recording_ui.rs`, `src/routing.rs` | Explicit audio selection, managed routing and recording setup |
| `src/config.rs`, `src/settings.rs`, `src/tuning.rs` | CLI, validation, settings UI and saved tuning |
| `src/window_size.rs` | Proportional resizing and monitor bounds |
| `src/studio.rs`, `src/studio/art.rs`, `src/studio/art_blend.wgsl` | Classic set, layered avatar compositing and gaze/mouth rendering |
| `src/studio/attention.rs`, `src/studio/portrait.rs` | Attention and framing |
| `src/studio/demo_set.rs`, `src/studio/christmas.rs`, `src/signs.rs` | Layout transitions, decorated set, calendar and signs |
| `src/studio/shorts.rs`, `src/studio/moon.rs` | Vertical layouts, director, standing arms and offline Moon lighting |

## Layered illustrations

Both formats share the audio-driven gaze and mouth animation. The artwork is
limited-angle 2.5D, composited within the 3D studio rather than a fully rigged
3D model. Five authored gaze keys per host (left, mid-left, front, mid-right,
right) have corresponding contour and facial guides. Aligned meshes and an
alpha-aware dual-texture shader interpolate the outer and internal contours
between adjacent keys, reducing unmatched translucent edges. Head and rear
hair/ear layers are composited with the separate body/neck. The speech texture
is registered to the face, so the upper lip and nose stay stable while the jaw
moves with maximum travel near the chin and less toward the joints. Mouth
shape remains independently driven during gaze changes and simultaneous speech.
Some local morphing/texture artifacts may occur, especially at intermediate poses.

Classic Talk and Demo use the same seated body artwork and chair geometry;
the hosts and chairs translate outwards, not swap between body poses. The
heads, blinks and speech keep animating during the transition. In both formats
body and head geometry remain distinct. Shorts standing bodies and inward
arms are separate; switching the tonic pose swaps only those arm layers. The
embedded ballroom plate stays consistent through the wide/portrait/Demo views.

Bundled assets are under `assets/avatars/cartoon`, `assets/avatars/shorts` and
`assets/studio`. Relevant generation scripts live in `scripts/`:
`trace-cartoon-contours.py`, `trace-cartoon-layers.py`, `pack-cartoon-patches.py`,
`pack-layered-mouths.py`, `split-oli-head.py`, `split-shorts-heads.py`,
`split-shorts-standing.py`, `trace-shorts-anatomy.py`, `trace-shorts-jati-right.py`,
`pack-shorts-sdf.py` and `register-shorts-drink-arms.py`. They regenerate masks,
registered patches and geometry guides from the corresponding source artwork;
review actual live renders and edge seams after changing them. The generated
artwork is embedded in the installation. Python/Pillow/NumPy/OpenCV are asset
preparation tools, not runtime requirements.

The host sign uses the self-contained `assets/studio/slofox-logo.svg` and its
PNG export. `scripts/build-host-logo.py` rebuilds it from frontal artwork
with Inkscape, Pillow and NumPy. Calendar and subtitle textures are generated in
Rust using bundled DejaVu Sans Bold (`assets/studio/FONT-LICENSE.txt`). To
regenerate static sign artwork use `scripts/render-studio-signs.py` with Pillow.

## Moon and scene time

The Shorts ballroom's embedded Moon is shaded by a spherical terminator.
Approximate solar/lunar ephemerides compute the illuminated fraction for the
selected studio date and time converted from the computer's local timezone
to UTC. The bright side is oriented continuously: near full Moon it points
right when waxing and left when waning; as illumination decreases it tilts
increasingly downward, with a 45-degree inclination at half Moon. This
stylized orientation changes no illuminated area. Location-dependent altitude,
sky orientation and eclipses are not simulated. Changing date/time updates all
views without a network request or additional dependency.

References: [USNO solar coordinates](https://aa.usno.navy.mil/faq/sun_approx),
[NASA lunar ephemerides, Appendix H](https://ntrs.nasa.gov/api/citations/19890007522/downloads/19890007522.pdf),
[USNO phase dates](https://aa.usno.navy.mil/calculated/moon/phases).

## Runtime boundaries

The actual video/audio recording is external (OBS). Slofox runs local
animation and audio analysis; it does not save audio samples, automate OBS or
contact ChatGPT. The managed recording path selects a unique PipeWire stream
and mic rather than using general desktop audio. A browser or OS can recreate
streams and devices; the app checks identities and does not silently capture
another microphone. See [recording](recording.md) for operational details and
[audio](audio.md) for the feature selection model.

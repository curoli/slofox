<h1><img src="assets/studio/slofox-logo.svg" width="90" alt="Jati and Oli"> Slofox</h1>

A Rust/Bevy app that renders two cartoon talk show hosts in a 3D studio.
Host 1 reacts to ChatGPT's browser audio; host 2 reacts to your microphone.
OBS records the app window and the two audio channels.

![Default studio with the illustrated Jati and Oli](docs/studio-preview-2026-12-26-cartoon-five-keys.png)

## Cartoon avatars (default bundled artwork and optional local 3D models)

Slofox can load an explicitly chosen pair of local GLB head models, use the
existing audio-driven host/head/arm animation, and switch to red and champagne
sleeveless clothing. The illustrated avatars are the default, with the original procedural 3D
avatars available via `--classic-avatars` or F2. The GLB models are not
bundled: put your own compatible `jati.glb` and `oli.glb` in
`$XDG_DATA_HOME/slofox/cartoon-models/` (default `~/.local/share/slofox/cartoon-models/`),
or pass `--cartoon-model-dir DIRECTORY`. The loader accepts self-contained glTF
2 binary scenes with no linked resources, cameras or lights, at most 48 MiB per
file, at most eight embedded PNG images, eight texture instances (including
repeated references to the same image), eight samplers, and a cumulative
decoded texture-instance budget of 128 MiB per model. The JSON metadata is
bounded to 256 KiB and at most 32 used materials. Rigid head models must use dense bounded
accessors and triangle meshes; sparse accessors, morph targets, skins,
animations and unsupported extensions are rejected. The loader caps mesh
expansion, instancing, primitive count and the node hierarchy. Custom files
must be regular files; validated
bytes are snapshotted for loading, so later disk changes cannot alter them. Each requires uniquely named `EyeLeft`, `EyeRight`, `UpperLip`, `LowerLip`,
`MouthInterior`, and `Teeth` animation pivots; optional `HairSwing` moves subtly.
Both must load successfully before **F2 → Cartoon 3D model (prototype)** can
switch the appearance. Missing/invalid models leave the original avatars visible.
The setting is session-local and can also be requested at startup:

```sh
slofox --demo --clean --cartoon-avatars --portrait-preview --camera-angle left
```

This prototype uses the existing procedural upper-body rig; head assets are
separate. It does not change the audio routing, OBS setup or recorded audio.
The experimental GLB files and original reference photographs are not included.

### Artwork-based 2.5D default

![Studio with the bundled Jati and Oli artwork](docs/studio-preview-2026-12-26-cartoon-five-keys.png)

![Side-angle portrait with the bundled Jati and Oli artwork](docs/portrait-preview-2026-12-26-cartoon-five-keys.png)

The default artwork mode retains the 3D studio and audio pipeline, but uses
bundled illustrated characters instead of the procedural bodies. For optional
custom artwork, the local directory expects an `art.json` manifest (version 1) describing the normalized subject, face,
idle mouth patch and speaking mouth patch (and optional normalized facial
landmarks: forehead, image-left eye, image-right eye, nose, left/right mouth
corners, chin, left/right cheeks) for left/front/right views of each
host, plus PNGs named `jati-art-{left,front,right}-{idle,speech}.png`
and the equivalent `oli` files. Bundled art adds `mid-left` and `mid-right`
for both hosts (five keys each). Custom manifests may include both additional
views for both hosts, or retain the original three-view format. Custom images must be regular 8-bit-or-less PNGs
up to 4096 pixels per side with bounded total compressed and decoded sizes.
The bundled speech textures store only the lossless mouth crops (plus an
8-pixel filter border); the complete generated source poses remain in the
repository for reproducibility via `scripts/pack-cartoon-patches.py`. The
manifest speech rectangles are normalized to the actual sampled textures.
Each view is a textured, world-space image mesh;
the mouth is a locally blended patch and the lower face mesh moves with the jaw.
The existing attention system chooses the gaze view; transitions align the face
and leave the torso in place. The independent jaw/rounded/wide envelope drives
the mouth even during a gaze transition and simultaneous speech. The artwork
mode morphs through five prepared gaze key poses (the intermediate poses use
landmark-aligned optical flow; `scripts/morph-cartoon-poses.py` regenerates
them), with continuous aligned facial interpolation and an alpha-correct
dual-texture shader. Roughly 0.68 seconds per quarter turn shows multiple
intermediate frames while the mouth moves independently. It uses synchronized display
presentation; Oli has a stronger jaw response and an independent optional
microphone threshold (`--microphone-threshold` or F2), with a lower automatic
artwork-mode threshold. Jati’s original mouth response is unchanged. Use
`--demo --demo-overlap` for a synthetic, simultaneous-speech demonstration.
This is a limited-angle prototype, not a fully rigged 3D replacement. Artwork
mode does not yet support independently articulated arm gestures. It is mutually
exclusive with the GLB model mode. Disable or re-enable it with **F2 → Cartoon
artwork (2.5D prototype)**. Launch normally or explicitly with:

```sh
slofox --demo --clean --cartoon-art
````

The generated Jati and Oli illustrations are embedded in the binary and
licensed under MIT OR Apache-2.0, like Slofox. Original reference photographs
and the experimental personal GLB models are not distributed.
For a side-by-side installation, set `SLOFOX_TUNING_DIR` to a separate local
directory to load and save its `tuning.json` independently of the stable app.

## Christmas studio (optional)

In **F2 Settings**, click **Christmas decorations** to switch on a festive
studio immediately, or launch with `--christmas`:

```sh
./target/release/slofox --demo --clean --christmas
```

A star-topped fir with ornaments and warmer lights replaces the floor plant,
with ribboned gifts underneath; an Advent wreath with four candles sits on
the bookshelf. Warm strings flank the title sign, the two pictures show a
snowy forest and cabin, and a plate of Christmas biscuits replaces the
ordinary desk accessories. Turn the switch off to restore the normal set.
The theme defaults to off, is session-only (not part of **Save tuning**),
and requires no extra assets, network, audio device or recording setup.
Close the menu before recording, as usual.

![Front camera with the Christmas studio](docs/studio-preview-2026-12-24-christmas.png)

![Portrait view with winter pictures and lights](docs/portrait-preview-2026-12-24-christmas.png)

## Prototype

The framed host logo in the studio uses a PNG exported from the same SVG as
the README logo. To regenerate the studio texture, run
`inkscape assets/studio/slofox-logo.svg --export-width=960 --export-background='#26221e' --export-background-opacity=1 --export-filename=assets/studio/slofox-logo.png`.

- Physical studio signs show "AI Talks with Jati & Oli", the configurable subtitle
  "An AI and a human talk about AI and humans", a glowing red "On Air" sign,
  a wall calendar and a discreet "Powered by Slofox" desk plaque.
  The calendar defaults to the local date at startup; its German month, weekday,
  day and year are derived from that date automatically.
  The title, subtitle and illuminated sign are mounted on the back wall,
  not overlaid on the camera image. They follow perspective and occlusion naturally.
  They are independent of the diagnostics panel and `--clean`.
  Two framed landscapes, a filled bookshelf and a floor plant decorate the 3D
  set; a book, handwritten-style notes and a pencil cup furnish the desk.
- Two lightweight, procedural 3D upper-body avatars inspired by the supplied
  portraits, with smoothly sculpted cheeks/jaws, recessed almond-shaped eyes
  with blinking eyelids, individual brows and nose profiles, and smiles:
  voluminous black hair loosely gathered into a ponytail, a higher hairline
  without loose face-framing strands and a strapless
  orange/navy patterned top for host 1;
  swept-back, chin-length wavy brown hair with lighter strands but no drawn part, a broader
  forehead and firmer jaw for host 2. He sits slightly taller with broader
  shoulders and stronger arms, wearing a short-sleeved patchwork shirt in
  teal, burgundy, ochre, navy and cream, with small printed ornaments.
  The shirt has a clean open neckline without protruding collar pieces.
  Side and rear hair locks taper into the scalp cap without flat, exposed root edges.
  Lower upper arms and forearms remain bare; both hosts keep the desk at navel height.
  Both hosts close their lips at rest. Speech independently controls mouth
  opening and lip shapes; teeth are hidden in pauses and kept subtle when speaking.
  The upper lips follow the opening's curved outline as the jaw moves, instead
  of keeping a fixed smile curve with raised tips.
  Individual lip contours, separate tooth crowns and fine crown-hair strands
  add detail without photo textures.
  Neck, shoulders and arms share one smooth, connected skin surface rather
  than intersecting ellipsoids, with tapered forearms and a broader shoulder
  profile for host 2. Five-joint GPU skinning blends shoulder gestures into
  the torso without opening gaps; the surface is generated only at startup.
  Shoulder lifts rotate about the base of the neck and carry the whole upper
  shoulder edge upward, more strongly outside than inside. Smooth clavicle
  weights preserve the neck and chest shape; clothing follows the same rig.
  Higher armpits and continuously tapered upper arms avoid a low shoulder web
  and midpoint bulges; slimmer elbow transitions avoid rounded joint knobs.
  Analytic convex shoulder envelopes create a continuously descending outline
  with no reversal of curvature, rather than smoothing a rippled outline.
  The rounded envelopes join the torso to the tapered upper arms, with a
  localized lower transition that preserves the higher armpits. Surface
  generation remains cached at startup, with no per-frame remeshing.
  The neck root tapers without an added collar-like bulge, and the full torso
  contour is retained below the armpits rather than pinched by the shoulder patch.
  Heads and upper necks sit 25 mm lower, retaining their original overlap.
  Local filtering softens the front shoulder surfaces without changing the
  convex top outline, underarm clearance or torso width.
  Host 1's chest has
  two rounded, hemisphere-like contours with a central valley, shared by skin
  and top. The shoulder-to-chest gap equals the height of the rounded chest
  contours (excluding the soft blending rim). Her top follows the upper edge
  of both chest contours, including the soft blending rim; the rest of its
  side and back neckline stays unchanged.
- Independent audio-driven mouth opening and vowel-like lip shapes, with a
  noise threshold and smooth transitions. Local spectral/formant analysis approximates
  open A, wide E/I and rounded O/U shapes; it is not phoneme recognition.
- Blinking, breathing, head turns, leaning and calm speech-dependent hand gestures.
  Host 1 is left-handed and host 2 right-handed. A slow repertoire alternates
  between asymmetric rests, dominant-hand circles with the other hand resting,
  and approximately symmetric two-handed gestures. Palms can face the speaker,
  upward or toward each other; relaxed fingers curl slightly, and resting hands
  can lie flat or rest on their side with the thumb up.
  Two-second eased transitions and a smoothed speech envelope keep the hands
  from snapping or pumping with individual syllables. During silence, small
  occasional shifts vary their tabletop positions instead of mirroring both arms.
  Flatter palms and approximately palm-length fingers with continuous rounded
  shafts avoid pinched joints; the middle fingers are slightly longer than the others.
  Fingers have three phalanges, with rounded bends at the middle and end joints
  rather than merely tilting at their base. Joint transitions keep their thickness.
  The thumb follows one continuous tapered curve, with matching positions and
  normals across its joint. Hand bounds include these curved surfaces.
  Both hosts occasionally glance toward each other, with stronger, longer turns
  while listening to the other voice. Smooth transitions, short speech-gap
  tolerance and periodic forward-facing breaks avoid abrupt turns or staring.
  Their glance schedules differ, and their existing nods and head tilts remain.
  Arms, hands and fingers stay above the desk surface during these movements
  using a lightweight geometric constraint over arm-surface vertices and hand
  bounds, including the animated wrist turns and finger curls, without a physics engine.
  Both hosts sit far enough back for their scaled torso and clothing to stay
  behind the desk edge during leaning and breathing, while their hands still
  reach the tabletop.
  Both hosts sit higher, with the desk at navel height and their upper arms
  hanging down into a relaxed, bent-elbow posture.
- A shared desk, studio lighting, microphones and three smoothly changing
  camera angles. Rendering starts at 1280 × 720 with a 30 fps target.
  The rounded tabletop and inset apron are closed meshes, avoiding overlapping
  coplanar cube/cylinder surfaces and flickering at the front seam.
- A diagnostic overlay showing both audio levels and capture status, which can
  be hidden for recording. Rendering continues while the browser has focus.
- A silent demo mode that does not access the microphone or browser audio.
  `--portrait-preview` frames the faces closely for reference comparison.

The avatars are initial stylized interpretations, not detailed likenesses.
Their geometry is generated locally; no portrait files or external art assets
are bundled. Clothing patterns are vertex colors on the garment meshes, not
floating ornaments or large textures. Live audio capture currently requires Linux and PipeWire.
The renderer and demo use Bevy's platform-independent APIs; Windows/macOS
builds and audio backends have not been tested yet.

### Authored head geometry

Each head now has its own hand-authored control cage in
`assets/avatars/host-1-head.json` and `assets/avatars/host-2-head.json`.
These are manual, reference-guided interpretations, not scans or a claim of
exact likeness. The first head has fuller oval cheeks and a broader smile;
the second has a longer face, higher forehead and stronger nose bridge.
The nose is part of the closed head surface rather than a separate overlay.
Both skulls have rounded, ear-centered profiles: measured along head depth, the
distance from the ear centers to the back of the skull matches the distance to
the central forehead (not the nose tip). Ear positions remain unchanged. This
replaces the earlier minimum-depth-versus-width rule. Host 1 has a thicker,
roughly 3 cm scalp-hair layer that partially covers the ears while leaving their
outer portions visible. Crown highlights and ponytail follow that hair volume.
Eyes, brows and animated lips are positioned from that same surface.
The upper tooth row grows downward from a fixed gumline and stays between
the shallow mouth cavity and lips, including rounded and wide mouth shapes.

Each section stores `[height, half_width, back_depth, front_depths]` in local
head coordinates. `lateral_coordinates` specifies the normalized horizontal
positions of the front depths, from the center to the temple. Smooth interpolation
preserves continuous surface slopes between authored landmarks. The data is
embedded at compile time, so editing it requires rebuilding but running the app
does not depend on the working directory or a network connection.

For a close comparison without audio capture:

```sh
cargo run --locked -- --demo --clean --portrait-preview
```

![Default portrait view with Jati and Oli](docs/portrait-preview-2026-12-26-cartoon-five-keys.png)

Set the wall subtitle and calendar date with startup options, for example:

```sh
cargo run --locked -- --demo --subtitle "Sonderausgabe: Iris hat Geburtstag" --calendar-date 2026-10-17
```

Omit `--calendar-date` to use today's local date, including when recording live
audio. Dates must be valid `YYYY-MM-DD` values. Use `--subtitle ""` for no subtitle.
The date defaults to startup, and both date and subtitle can be changed
through the in-app settings menu. Long subtitles are automatically scaled to fit the physical sign.

Title and calendar textures are generated directly in Rust at startup using
the bundled DejaVu Sans Bold font (see `assets/studio/FONT-LICENSE.txt`);
no external fonts or scripts are needed. To regenerate
only the static On Air and credit textures, run
`python3 scripts/render-studio-signs.py` with Pillow installed. The default
font is the bundled DejaVu Sans Bold; `--font /path/to/font.ttf` selects another font.
Python and Pillow are not required to build or run the app.

## Build and demo

Requires Rust 1.95 or newer and a Vulkan-capable GPU/driver on Linux. The
initial build downloads and compiles Bevy and can take several minutes.

On Debian 13 with GNOME/Wayland, install the runtime and build tools if missing:

```sh
sudo apt install build-essential libwayland-client0 libxkbcommon0 mesa-vulkan-drivers pipewire-bin pavucontrol obs-studio
cargo run --locked -- --demo
```

For recording, use an optimized build:

```sh
cargo build --release --locked -j 2
./target/release/slofox --demo --clean --auto-camera
```

Wayland libraries are loaded dynamically, so Wayland development packages are
not needed. X11 support is also enabled. All animation is computed locally;
Slofox does not connect to ChatGPT, need an API key, send audio anywhere, or
save audio files.

## Prepare a recording in Slofox (Linux/PipeWire)

Launch without audio-source routing arguments:

```sh
./target/release/slofox
```

The studio opens idle, not prepared, without starting either capture process or
requiring the browser-audio script. `--demo` remains synthetic and cannot open
live audio. Open **F3** (or **Recording setup** in F2):

1. Start a ChatGPT voice session in Firefox, another browser, or the desktop
   app, and let it speak. Click **Refresh sources** in Slofox. Playback streams
   are offered by their exact application/media title and, when available, binary.
   Select the active ChatGPT stream with **Choose next playback stream**. Slofox
   does not guess which browser tab/app is ChatGPT. If identical streams make
   the choice ambiguous, close the unrelated session and refresh.
2. Select your microphone with **Choose next microphone**. These choices do not
   open devices. Prefer headphones to keep ChatGPT's voice out of your mic.
3. Click **Prepare recording**. Slofox creates the dedicated `Slofox Browser`
   virtual output if needed, forwards it to the listening output that was the
   default before preparation, and starts its two independent local capture
   processes. The exact selected playback stream is routed there, including a
   recreated stream with the same identity. Other applications are never moved.
   An already running compatible legacy loopback is borrowed and never killed.
4. Check **both** RMS meters: only Jati should react to ChatGPT and only Oli to
   your microphone. Wait for the routing and capture statuses to be live. If
   the source disappears, changes title, becomes ambiguous, or the selected
   microphone disconnects, don't record until resolved. Stop and refresh/reselect
   when necessary. The app does not silently capture a different microphone.
   If a user manually moves the selected playback elsewhere, Slofox respects
   that change; if another stream uses the dedicated sink, resolve the conflict
   before recording. Slofox cannot prevent other apps from being manually
   connected to the dedicated sink in the operating system.
5. Close the setup and settings panels (F3 / F2), hide diagnostics with H, and
   start recording deliberately in OBS. Stop the OBS recording first, then
   return to F3 and click **Stop / Cancel**. Slofox stops its own capture and
   restores the selected stream to its previously verified output where safe;
   if the prior device disappeared it reports the problem instead of guessing.
   Closing the app also releases owned capture and loopback resources.

This setup works with any uniquely identifiable PipeWire playback stream; the
actual desktop-app identity is discovered on the machine, not hardcoded. If
headphones/default output change mid-session, Stop and Prepare again. A separate
OBS profile/collection can use the dedicated PulseAudio output monitor
`slofox_browser.monitor` and the same microphone chosen in Slofox; see below.
OBS is not started or controlled automatically.
If you already created the separate OBS profile and collection named
`Slofox Recording`, open it only after preparation with:

```sh
obs --collection 'Slofox Recording' --profile 'Slofox Recording'
```

On Wayland, select the Slofox window in the first-use sharing dialog. Start and
stop the OBS recording yourself; no OBS recording action is automated.

### Legacy manual-script/CLI workflow

The existing explicit CLI audio options keep their prior behavior: specifying
`--browser`, `--route-browser-tab`, `--browser-application` or `--microphone`
starts the manual live-capture path unless `--demo` is set. Use this path with
an existing sink (e.g. the companion script).

1. Create a temporary, dedicated browser output in a separate terminal:

   ```sh
   bash scripts/browser-audio.sh
   ```

   Keep it running. Its playback side forwards browser audio to your current
   default output, so you can still hear ChatGPT. Prefer headphones to keep
   ChatGPT's voice out of the microphone.

2. Play ChatGPT audio in Firefox or Chrome. Open `pavucontrol`, then in
   **Playback** change that browser's output to **Slofox Browser**. This routes
   that browser's playback streams, not just one tab; keep other browser audio
   quiet during recording. The script does not change your default output or
   automatically move any existing streams.

3. List available inputs and outputs:

   ```sh
   ./target/release/slofox --list-devices
   ```

4. Start the studio:

   ```sh
   ./target/release/slofox --browser slofox_browser --microphone auto
   ```

   `auto` uses the default microphone. To select another one, pass its
   `node.name` or `object.serial` from the device list. For host 1, select an
   output sink; Slofox captures its monitor ports. Using the dedicated browser
   sink prevents unrelated desktop sounds from driving that avatar.

5. Speak and play ChatGPT audio separately. Check that only the corresponding
   host's meter and mouth respond. Both channels can also animate simultaneously.
   Press **H** to hide diagnostics once the levels look right.

6. Quit Slofox with **Esc**, then stop the routing script with **Ctrl+C**. The
   temporary sink disappears. If needed, select your normal browser output
   again in `pavucontrol`.

Slofox starts two `pw-record` subprocesses and reads raw mono float audio at
48 kHz in 10 ms blocks. The processes are stopped on normal app exit. Device
selection is done at startup; after unplugging a device or restarting PipeWire,
restart the app. Capture failures appear in diagnostics and the terminal.

## Controls and tuning

| Key | Action |
| --- | --- |
| F2 | Open/close the settings menu |
| F3 | Open/close recording setup |
| H | Show/hide the diagnostic overlay |
| 1 | Front camera |
| 2 | Camera from the left |
| 3 | Camera from the right |
| A | Enable/disable automatic camera changes every 14 seconds |
| Esc | Cancel the active menu edit, close settings, or quit when settings are closed |

Press **F2** to open the settings menu, including while using `--clean`.
Click a subtitle, date, gain, RMS threshold, mouth delay or frame-rate value,
type a replacement and press **Enter** or **Apply edit**. Use **Tab** /
**Shift+Tab** to move between values and **Enter** to operate toggles. An empty date uses
today's local date; an empty subtitle hides the subtitle. Invalid entries are
not applied: the menu uses the same validation as the command line.
Click the camera, mouth mode, auto-camera, portrait or diagnostics toggle to
change it immediately. In a smaller window, scroll the menu with the mouse
wheel to reach the action buttons, or enlarge the window. Close the menu before recording: it is drawn on the
studio window and is hidden by default. **Escape** cancels a pending edit;
closing the menu does not undo previously applied settings.

Changes take effect in the current session. Formant normalization and terminal
audio diagnostics apply on the next managed Prepare (or CLI restart), not while
existing captures are running. **Save tuning** explicitly saves only numeric and
animation settings into `~/.config/slofox/tuning.json` (or `$XDG_CONFIG_HOME`).
The next idle managed launch loads those saved defaults; explicit CLI tuning
values take precedence. No audio, app/media titles, selected devices, studio
subtitle/date or command-only flags are saved. Without Save tuning, changes are
session-local. Demo and legacy CLI launches keep their command-line behavior.

```sh
./target/release/slofox --help
./target/release/slofox --browser-gain 12 --microphone-gain 6 --threshold 0.012
./target/release/slofox --browser-delay-ms 100 --microphone-delay-ms 50
./target/release/slofox --demo --clean --seconds 12 --screenshot /tmp/slofox.png
```

Gains change mouth sensitivity, not recorded volume. The threshold is a linear
RMS noise gate. Each input has its own bounded, timestamped analysis buffer.
Positive delay settings postpone that host's mouth movement by up to 2000 ms;
use OBS audio offsets when the sound needs delaying instead. The screenshot
option captures only the app window after five seconds (or `--screenshot-after`); use a longer run when
combining it with `--seconds`.

`--fps` sets the frame pacing target (15–120 fps), not a guaranteed frame
rate. Actual performance depends on the GPU, driver, OBS settings and window
size. The diagnostic panel shows measured fps. Resize the window if a different
resolution is needed.

## Record with OBS on GNOME/Wayland

1. Set OBS's canvas and output to **1280 × 720**, **30 fps**.
2. Add **Screen Capture (PipeWire)** / **Window Capture (PipeWire)**, depending
   on your OBS version, and choose the Slofox window in GNOME's sharing dialog.
3. Add an **Audio Output Capture (PulseAudio)** source selecting **Slofox Browser**
   (monitor `slofox_browser.monitor`; first prepare the Slofox session),
   plus an **Audio Input Capture (PulseAudio)** source selecting the same
   microphone as Slofox. If you select a non-default microphone in Slofox, select
   that same device in OBS rather than Default. PipeWire's PulseAudio compatibility service exposes
   these devices. Source labels can differ between OBS versions.
4. Disable any duplicate global Desktop Audio/Mic sources. Disable OBS audio
   monitoring for these sources to avoid echo or feeding audio back into capture.
5. In Advanced Audio Properties, put both voices on the mixed track and,
   optionally, each on its own additional track. Recording to MKV allows
   separate audio tracks; OBS can remux the recording later.
6. Make a short test recording with alternating speech. Adjust Slofox's
   per-input mouth delays or OBS's per-source audio synchronization offsets
   until sound and movement match, then hide the diagnostic overlay.

Slofox outputs video through its window. OBS captures the original audio
directly, so Slofox does not replay or mix the microphone. End-to-end OBS
synchronization must be checked on the recording machine.

## Browser avatar stays silent

Firefox/Chrome may create a new audio stream when a voice session restarts.
Moving the previous stream in `pavucontrol` does not guarantee that the new
stream follows it. If ChatGPT is audible but its Slofox RMS stays at zero,
check the active browser stream's destination again while ChatGPT is speaking.

For automatic routing of one selected tab, first start the browser-audio script
and ChatGPT's voice output, then run `slofox --list-devices`. The `stream` lines
show the exact application name and media title. Start Slofox with that title:

```sh
cargo run --locked -- --route-browser-tab "Your ChatGPT conversation title"
```

The default application is `Firefox`. For Chrome, add `--browser-application`
with its exact application name from the list. While Slofox runs, it checks
once per second and moves matching streams to `--browser`, including newly
created streams. Other tab titles and other applications are left alone. This
is opt-in; ordinary startup does not change any browser routing. If multiple
tabs share the same media title and application, they all match. If the title
changes, restart with the new title. Routing changes use WirePlumber's
`target.object` metadata; `pw-metadata` is included in `pipewire-bin`.

Start the browser-audio script before Slofox and keep it running. If the script
is restarted, restart Slofox too so its capture reconnects to the recreated sink.

## Vowel-like mouth shapes

Formant mode is enabled by default for both hosts. Launch with your usual
audio/routing options; no extra model, API or download is needed. The demo
cycles through open, wide and rounded shapes without capturing audio:

```sh
cargo run --locked -- --demo
```

Audio is low-pass filtered and downsampled from 48 to 12 kHz. Every 10 ms,
the analyzer uses a 32 ms Hamming window. For voiced, harmonically rich audio,
a small FFT compares power in three bands: 150–600 Hz, 600–1400 Hz and
1800–3200 Hz. Relative middle-band energy drives an open shape, relative high-band
energy a wide shape, and a low-frequency-dominated spectrum a rounded shape.
Power ratios rather than absolute level determine colour, so quiet O/U does
not need to produce two separately resolved LPC poles. These broad heuristics
are approximate mouth cues, not measured or recognized individual vowels.

Burg LPC also estimates the first two resonances (F1/F2).
Resonances are extracted from the LPC poles, including close O/U formants that
can merge into a single spectral peak. Periodicity, bandwidth and spectral
strength checks reject uncertain frames; an estimate can be held for at most
50 ms to bridge brief gaps.
FFT does not unconditionally override LPC. A fresh, accepted F1/F2 pair takes
priority when both poles have bandwidth at most 200 Hz, bandwidth/frequency
ratio at most 0.5 and at least 2% relative spectral power. This conservative
quality heuristic preserves clear rounded LPC vowels whose strong F2 can make
the broad FFT middle band look A-like; it is not a calibrated probability.
Otherwise, FFT colour is used when available. With no FFT evidence, accepted
LPC (including the bounded 50 ms hold) remains a fallback. F1 influences jaw
opening and F2 lip width/rounding; if neither is available, volume drives the jaw.
Loudness still
controls movement strength and closes the mouth below `--threshold`. Both lips,
the mouth cavity and teeth move together with frame-rate-independent smoothing.
Audio delays apply to volume, spectral shape and formants together.

The overlay shows the mouth-driving approximate vowel group with `(spectrum)`
or `(LPC)`, or `volume fallback`. The diagnostic log reports raw spectral and
LPC results, frequencies and the LPC reliability flag; they may disagree.
Capture, animation, overlay and the offline example share the same selection
path through `Features::analyzed` and `Features::selected_shape`: raw LPC
estimates remain available from `Analyzer::analyze`, while captured features
contain only LPC evidence eligible for mouth selection. These are approximate
visual cues, not recognized letters. Whispering, high-pitched voices, background
music, consonants and noise can give uncertain or incorrect estimates. This
version does not detect B/P/M lip closures or distinguish individual phonemes.

If one voice consistently looks too open or wide, try a modest increase in
its formant normalization scale (default 1.0; supported range 0.7–1.5):

```sh
cargo run --locked -- --browser-formant-scale 1.15 --microphone-formant-scale 1.0
```

The scales normalize spectral band frequencies and divide measured F1/F2 before
mapping; they do not alter pitch, sound or raw diagnostic frequencies.
Tune with sustained A, E/I and O/U sounds.
The previous animation remains available with `--mouth-mode volume`.

If O/U is consistently classified as E/I, add `--audio-diagnostics` to your
usual live command. Once per second, stderr prints a `Slofox Microphone` and
`Slofox Browser` line with RMS, analysis status and resonance candidates:
`850Hz/BW150Hz/0.0010` means an 850 Hz resonance, a 150 Hz bandwidth and power
relative to the strongest LPC spectral bin in the 150–3000 Hz range.
The list also includes candidates
rejected for excessive bandwidth or weak power. No samples are printed or
saved, and normal startup does not emit these diagnostics. In demo mode no
capture runs, so this option prints no capture diagnostics.

For troubleshooting, sustain each of A, I, O and U for several seconds and
compare the corresponding microphone lines. A weak eligible F2 now causes a
bounded volume fallback rather than promoting a stronger F3 to F2. Candidates
with 500–900 Hz bandwidth are admitted only if their relative power is at least
2%; otherwise the usual 30–500 Hz bandwidth criterion applies. The selected
F2 must have at least 1% relative power. This preserves strong broad O/U
resonances while avoiding confident E/I labels from very weak high resonances.
If F2 is genuinely missing or too weak, the LPC result is rejected; spectral
colour can still animate the mouth without claiming a measured F2.
These checks cannot reconstruct it. Diagnostics help distinguish that case
from an incorrect mouth mapping. Gain controls
mouth strength, not the measured formant frequencies.

The general formant-to-mouth approach is described by
[Ishi et al., Interspeech 2012](https://www.isca-archive.org/interspeech_2012/ishi12_interspeech.html).
Slofox uses its own simplified mapping, not the paper's complete method.
For background on Burg LPC and formant extraction, see the
[Praat documentation](https://fon.hum.uva.nl/praat/manual/Sound__To_Formant__burg____.html).

## Development

To inspect a recording locally without playing it, an optional `ffmpeg`
conversion can feed the offline analysis example:

```sh
ffmpeg -v error -i /path/to/vowels.wav -ac 1 -ar 48000 -f f32le /tmp/vowels.f32
cargo run --locked --example analyze_audio -- /tmp/vowels.f32
```

`tests/private_vowels.rs` is an opt-in regression for the private 25-second
A/I/O/U/loud-O reference. It uses stable intervals 0.5–3.5, 5.5–8.5,
10.5–13.5, 16–18.5 and 20.5–23 seconds and checks both classification and
animated mouth coefficients at original and half amplitude:

```sh
SLOFOX_VOWELS_F32=/tmp/vowels.f32 cargo test --locked --test private_vowels -- --ignored --nocapture
```

The reference recording is deliberately not distributed or committed. Ordinary
tests do not open audio files; synthetic spectral, normalization, silence and
delay tests remain self-contained. The synthetic 350/850 Hz, 140 Hz pitch
regression explicitly checks conflicting raw FFT evidence, selected source,
and smoothed mouth coefficients; a wider A/I/O matrix covers four pitches and
two amplitudes. Passing one voice reference does not establish
accuracy for other voices or ordinary conversational phonemes.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

An optional integration test exercises real PipeWire sink capture and channel
separation without opening the microphone or playing sound on your speakers:

```sh
cargo test --locked --test pipewire -- --ignored
```

It requires a running PipeWire session and creates two temporary null sinks
and virtual browser/microphone nodes. It tests both sink-monitor and source capture,
including synthetic vowel features and separation of the two inputs.
It is skipped in the normal test suite.

`src/audio.rs` separates capture, timestamped feature buffering, RMS analysis
and the smoothed `SpeechPose`. `src/formants.rs` implements local resonance
analysis and the vowel-like mouth mapping without additional dependencies.
`src/studio.rs` builds the replaceable avatar geometry and stage;
`src/main.rs` connects analysis to animation, cameras and diagnostics.

Future steps include rigged glTF models with mouth blend shapes, more accurate
phoneme-derived visemes, articulated elbow rigs, GUI device selection and native audio backends
for other operating systems.

Reference documentation: [Bevy](https://bevy.org/),
[PipeWire loopback](https://docs.pipewire.org/page_module_loopback.html),
[pw-cat/pw-record](https://docs.pipewire.org/page_man_pw-cat_1.html),
[OBS window capture](https://obsproject.com/kb/window-capture-sources).

## License

This project is dual-licensed under the [MIT License](LICENSE-MIT) or the
[Apache License, Version 2.0](LICENSE-APACHE), at your option.

SPDX license expression: `MIT OR Apache-2.0`.

<h1><img src="assets/studio/slofox-logo.svg" width="90" alt="Jati and Oli"> Slofox</h1>

**Turn a live conversation with AI into an animated video.**

Slofox is an open-source virtual talk-show studio, written in Rust with Bevy.
Jati responds to your AI conversation's audio; Oli responds to your microphone.
Speak naturally and watch both illustrated hosts come to life in real time.
Record the studio window and original voices with OBS Studio. No manual
lip-sync, animation timeline, Slofox account or API key is required.

![Classic Talk: Jati and Oli in the studio](docs/screenshots/classic-talk-2027-01-01.png)

## Two formats, four setups

- **Classic (16:9):** a seated talk show for YouTube videos, interviews and tutorials.
  Switch to Demo to bring down a large presentation screen.
- **Shorts (9:16):** a moonlit ballroom, full-length standing hosts and automatic
  close-ups of the active speaker. Demo gives the presentation the top half of
  the screen and both hosts their own portrait below.
- **Make it yours:** change the subtitle, studio date and time, show a local PNG
  or a live application window, adjust the audio response and add seasonal decorations. In Shorts, raise
  lavender tonics together with a single key. The Moon's illumination follows the
  selected date and time.
- **Local by design:** Slofox processes both audio streams on your computer.
  It neither records nor transmits audio itself, and the bundled artwork needs
  no additional downloads.

![Classic Demo: hosts beside a presentation of Xieqi](docs/screenshots/classic-demo-2027-01-01.png)

| Shorts Talk | Shorts Demo |
| :---: | :---: |
| <img src="docs/screenshots/shorts-talk-toast-2027-01-01.png" width="300" alt="Jati and Oli toast in the moonlit ballroom"> | <img src="docs/screenshots/shorts-demo-2027-01-01.png" width="300" alt="Presentation over two host portraits"> |

## Install on Linux

Slofox currently supports live audio capture on Linux with PipeWire and a
Vulkan-capable graphics driver (including Mesa). Install Rust 1.95 or newer,
Git and OBS Studio. On Debian 13, for example:

```sh
sudo apt install git build-essential libwayland-client0 libxkbcommon0 mesa-vulkan-drivers pipewire-bin pavucontrol obs-studio
```

Build and install the current version shown here from the repository:

```sh
git clone https://github.com/curoli/slofox.git
cd slofox
cargo install --path . --locked -j 2
```

The initial Bevy build takes several minutes. Make sure Cargo's binary directory
(usually `~/.cargo/bin`) is on your `PATH`. [GitHub Releases](https://github.com/curoli/slofox/releases)
also offers Linux binaries; consult the release date for which features are included.

Try both formats **without opening any audio devices**:

```sh
slofox --demo --clean          # Classic
slofox --shorts --demo --clean # Shorts
```

## Record your first conversation

1. Start `slofox` for Classic or `slofox --shorts` for Shorts (without `--demo`).
2. Open a voice conversation and let the AI speak. Use headphones to separate
   its output from your microphone.
3. Press **F3**, refresh the sources, select the exact playback stream and your
   microphone, then click **Prepare recording**. Check that the two meters
   respond independently.
4. In OBS, set the canvas/output to 1280 × 720 or 720 × 1280, capture the Slofox
   window, and add the `Slofox Browser` output and the selected microphone.
   Make a short test recording before starting your real video.
5. Close the setup panels, hide diagnostics with **H**, and start recording in
   OBS. When finished, stop OBS and use **F3 → Stop / Cancel**.

See the [recording guide](docs/recording.md) for precise PipeWire/OBS setup,
separate audio tracks, synchronization and troubleshooting.

## Controls

| Key | Action |
| --- | --- |
| F2 | Settings (subtitle, date/time, Demo image/live window, tuning, Christmas) |
| F3 | Recording setup and audio-source selection |
| F4 / D | Switch Talk and Demo |
| F5 / −; F6 / + | Resize proportionally |
| T / F7 | Toggle lavender tonic pose (Shorts) |
| H | Show/hide diagnostics |
| Esc | Cancel edit, close menu or quit |

Set a Christmas scene using F2, or try:

```sh
slofox --demo --clean --christmas --calendar-date 2026-12-24 --calendar-time 20:00
```

![Christmas studio on 24 December 2026](docs/screenshots/classic-christmas-2026-12-24.png)

## Documentation

- [Studio layouts, settings and command-line options](docs/studio.md)
- [Recording with OBS and troubleshooting](docs/recording.md)
- [Rendering architecture and artwork](docs/architecture.md)
- [Audio analysis and lip synchronization](docs/audio.md)
- [Development, testing and reproducible screenshots](docs/development.md)

MIT OR Apache-2.0: [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE).

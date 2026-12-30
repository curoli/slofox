# Audio analysis and lip synchronization

[Back to Slofox](../README.md) · [Recording guide](recording.md)

Slofox captures two separate PipeWire inputs with `pw-record`, reading raw mono
float audio at 48 kHz in 10 ms blocks. Capture, timestamped feature buffers,
noise gates and smoothed speech pose are implemented in `src/audio.rs`. No
recorded audio is saved or transmitted by Slofox. OBS records the original audio
independently. `src/formants.rs` implements the spectral and resonance analysis.

## Vowel-like mouth shapes

Formant mode is enabled by default for both hosts. Launch with your usual
audio/routing options; no extra model, API or download is needed. The demo
cycles through open, wide and rounded shapes without capturing audio:

```sh
slofox --demo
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
slofox --browser-formant-scale 1.15 --microphone-formant-scale 1.0
```

The scales normalize spectral band frequencies and divide measured F1/F2 before
mapping; they do not alter pitch, sound or raw diagnostic frequencies.
Tune with sustained A, E/I and O/U sounds.
Use `--mouth-mode volume` for RMS-only mouth animation.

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
compare the corresponding microphone lines. A weak eligible F2 causes a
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

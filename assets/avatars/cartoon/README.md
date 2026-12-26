# Jati and Oli cartoon artwork

The generated character PNGs and `art.json` animation landmarks in this directory are part of Slofox and dual-licensed under MIT OR Apache-2.0, at your option. See the repository's `LICENSE-MIT` and `LICENSE-APACHE` files. The original reference photographs and experimental personal GLB models are not distributed.

The full speech pose PNGs in `source/` are the source artwork. The binary and custom artwork directory use only the lossless mouth crops at the root of this directory; regenerate with `python3 scripts/pack-cartoon-patches.py` (Pillow). The original coordinates are retained as `speech_source_patch`.

The three original left/front/right gaze illustrations now include horizontal silhouette guides in `art.json`, traced from their alpha channel, plus manually matched inner skin/hair and neck/collar boundaries with `python3 scripts/trace-cartoon-contours.py` (Pillow and NumPy). The body mesh interpolates corresponding silhouette and skin-boundary vertices directly; the facial warp is confined to the skin interior and cannot displace either guide. Intermediate gaze poses are rendered live, without optical-flow-generated key images. Live jaw and mouth animation remains independent.

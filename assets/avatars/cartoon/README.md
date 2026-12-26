# Jati and Oli cartoon artwork

The generated character PNGs and `art.json` animation landmarks in this directory are part of Slofox and dual-licensed under MIT OR Apache-2.0, at your option. See the repository's `LICENSE-MIT` and `LICENSE-APACHE` files. The original reference photographs and experimental personal GLB models are not distributed.

The full speech pose PNGs in `source/` are the source artwork. The binary and custom artwork directory use only the lossless mouth crops at the root of this directory; regenerate with `python3 scripts/pack-cartoon-patches.py` (Pillow). The original coordinates are retained as `speech_source_patch`.

`mid-left` and `mid-right` are offline optical-flow intermediate key poses derived from the approved original illustrations, using facial landmarks and occlusion-aware blending. Generate them with `python3 scripts/morph-cartoon-poses.py`, then run `scripts/pack-cartoon-patches.py`. The program renders smooth intermediate positions at runtime with independent live mouth animation.

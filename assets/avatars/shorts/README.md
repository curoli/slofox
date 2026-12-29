# Standing artwork for Shorts

The two `*-standing.png` images are original transparent generated illustrations
based on the project's approved bundled seated character references;
no private reference photographs were provided. Like the Classic artwork,
these are project assets released under MIT OR Apache-2.0.

The standing body assets reuse the exact original face pixels, gaze keys,
facial mesh, blink and lip animation of the seated Classic studio. `split-shorts-standing.py`
constructs the new fixed neck from true standing-neck colours, grades Jati's
skin without altering contours, mirrors Oli's standing body only towards Jati,
and traces independent inward-arm layers along their actual garment/skin and
silhouette boundaries. The *original* standing PNGs are kept unchanged. The
separate arm layers can be replaced without redrawing the remaining body.
The optional lavender-tonic pose changes only the inward arm material. Both hosts have a separately registered fixed rear-hair layer, constrained
to the genuine standing silhouette. Each fixed neck extends behind the live
head and owns the only neck skin. The original source neck remains intact
in its visible lower portion. The anatomical trace scripts below separate the animated face/front hair
from rear hair and ears in all five gaze keys. The earlier
`split-shorts-heads.py` provides the legacy exterior-hair support. Hair-only underlap behind the face and body closes
the joins without copying old face or neck skin. The accepted
Classic images and animation paths are unchanged.

Generation prompts (built-in image tool, transparent background): front-facing
standing versions of the referenced Jati and Oli characters, slightly inward
body posture, relaxed arms beside the body, full head-to-shoes coverage, same
hair and facial style. Jati retains the red satin tango gown, opaque coverage,
single high slit and black dance shoes; Oli retains the champagne sleeveless
shirt, black trousers and dress shoes. Jati's warmth and olive-brown complexion
are matched to the Classic grade. The runtime animation reuses the established
heads rather than the generated standing faces.

### Anatomical head contours (2026-12-29)

The standing neck, torso and arms are unchanged. Each gaze is traced from
its original source illustration; the face and the visible pinnae have
separate closed contours. The rear texture contains original hair and
ears, with genuine hair texture continuing behind the fixed neck.
The additional `*-shorts-sdf.png` texture stores the signed distance
to the corresponding front alpha edge in its linear alpha channel.
During Shorts gaze interpolation the shader blends those distances
instead of showing two semitransparent face outlines. Exact gaze keys
use their original alpha. Classic uses its existing asset path unchanged.

Regenerate in this order (Pillow, NumPy, OpenCV, SciPy):

```sh
python3 scripts/trace-shorts-anatomy.py
python3 scripts/trace-shorts-jati-right.py
python3 scripts/pack-shorts-sdf.py
```

The first script regenerates the previous exterior-hair support in a
temporary directory unless `SLOFOX_LEGACY_HAIR_DIR` explicitly points to
the previous artwork. `SLOFOX_TRACE_AUDIT_DIR` may select the local
inspection directory. The right Jati key keeps its independently
approved detailed Bézier trace.


### Lavender-tonic arm pose (2026-12-29)

The separate `*-standing-drink-arm-source.png` PNGs are the individually
isolated arms from the approved toast drawing, generated with the built-in
image tool using the existing Slofox scene as reference. No photograph of a
person is included. Each 660×630 source cutout preserves the selected
anatomical pose, including the thumb-and-finger stem grip, lemon, ice,
straw and rosemary. The original resting arms are unchanged.

The registration script uniformly scales and translates each whole new
arm: no stretching of the forearm, hand or glass. Only the upper arm is
contour-registered and smoothly blended into the original shoulder at the
attachment. The generated full composition is not used as a runtime
image. The separately registered `*-standing-drink-arm.png` outputs
are 1024×1536 and contain only the inner arms and their glasses.
The pose is calibrated to the default 0.06 host gap; very small gaps
can overlap the glasses, and larger ones separate them.

```sh
python3 scripts/register-shorts-drink-arms.py
```

The two runtime arm materials are preloaded and switched on their existing
entities without moving or redrawing any torso, head, outer arm, hair,
background or camera. Toggling back reinstates the original arm texture.

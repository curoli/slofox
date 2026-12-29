# Demo layout artwork (local prototype)

These generated full-body seated character concepts extend the existing Jati
and Oli studio characters. The unchanged seated paintings are registered to
the original layered live head rig for both layouts; at runtime the static head is removed
from the body texture and the original talking/gaze head overlaps the neck.
Jati receives a skin-selective RGB grade at runtime with unchanged alpha and
source pixels. No source photographs or private reference files are included.

Oli now uses separately cut artwork, reproduced by `scripts/trace-oli-seated.py`:
`oli-seated-body.png` contains the mirrored seated shirt, continuous neck,
arms and legs; `oli-seated-rear-hair.png` is a confined rear-hair layer behind
that body. Each of the five `cartoon/oli-art-*-head.png` files has an authored
jaw/hair alpha contour traced at full source resolution, with shape-preserving
curves along the underside of the actual chin and the ear connections.
Original face colors and mouth UVs are preserved. The concave outline is
one closed path: actual jaw underside, left and right inner hair contours,
and original external hair alpha. Shape-preserving interpolation follows
the hair down beside the neck; no color-based classification or added skin
patch is used. The lower side hair is assigned to the rear material using
source-specific face/hair coverage masks that share the traced jaw contour.
The cut excludes the old neck's cast-shadow rim and has a narrow anti-aliased
edge. Each gaze image's coverage is interpolated independently; the rear
coverage is resolved using source-over compositing so that an opaque head
does not acquire a transparent seam between the face and the rear hair.
Only those two head materials render this artwork. Four of the five
head poses have refined side and jaw landmarks measured against the actual
skin/hair and chin/shadow transitions in the source artwork. The accepted
left-facing source cutout is unchanged. For the front-to-mid-right interval,
the tracing script emits contour samples shared by the CPU's limited UV
registration and the shader's interpolated signed jaw distance. This
constrains the lower jaw to one silhouette without changing the lip
registration or fixed pose images. No original neck or shirt overlay is
drawn. The original source illustrations are retained.
Run the tracing script without arguments to regenerate the five head poses
only; `--body` also regenerates the separately authored body and rear hair.

The live rig now also uses independent RGBA `oli-art-*-face.png` and
`oli-art-*-rear.png` textures, produced by `scripts/split-oli-head.py` from
the source artwork and the traced contour guides. This generator needs
Pillow, NumPy and OpenCV (for the bounded edge-color extension). The front
texture contains the face and upper front hair; the rear texture contains
the side hair and ears and overlaps behind the opaque face by a small
amount. Original visible hair is retained at the common seam. The renderer
draws the rear image behind the fixed seated body and the front image
above it. The rear has its own mesh that follows head gaze but not the
animated jaw or eyelid deformation. Cheek contour samples are used for
registration of the foreground during a turn.
The accepted fixed left view retains its previous renderer and assets;
its split textures only participate in a transition.

The seated body owns one fixed, uninterrupted neck, with approximately
parallel sides extended well behind the original head artwork. Its shape,
texture, and position do not depend on gaze or speech. The independent
head and rear hair do not contain a second neck or collar. The hidden inner
rear-hair underpainting prevents the studio background showing between
the neck and moving head/hair. No skin or clothes are included in this fill.

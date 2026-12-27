#!/usr/bin/env python3
"""Build registered lips and neutral skin for the layered face renderer."""
from pathlib import Path
import json
import cv2
import numpy as np
from PIL import Image, ImageChops, ImageDraw, ImageFilter

root = Path(__file__).resolve().parents[1] / "assets/avatars/cartoon"
# Trace only the lips; exclude hair, detached smile folds and nose shadows.
OUTLINES = {
    ("jati", "front"): [(25,47),(43,39),(61,31),(76,35),(89,31),(103,31),(124,28),(142,25),(136,43),(119,64),(102,78),(81,85),(61,77),(43,63)],
    ("jati", "left"): [(29,36),(40,30),(56,25),(70,27),(87,26),(106,24),(130,24),(122,40),(111,57),(91,72),(70,79),(52,68),(36,52)],
    ("jati", "right"): [(31,47),(45,38),(61,32),(73,35),(88,29),(108,26),(125,26),(120,43),(107,62),(93,76),(74,81),(54,72),(38,58)],
    ("oli", "front"): [(43,54),(53,47),(75,42),(99,41),(123,39),(146,37),(171,36),(163,50),(146,66),(124,82),(102,87),(80,81),(58,67)],
    ("oli", "left"): [(39,40),(49,34),(68,30),(86,31),(105,30),(126,30),(119,41),(101,54),(82,64),(66,65),(49,55)],
    ("oli", "right"): [(36,41),(48,35),(63,31),(79,31),(96,29),(123,28),(115,44),(104,57),(87,66),(68,67),(49,55)],
}
for (host, view), points in OUTLINES.items():
    source = Image.open(root / f"{host}-art-{view}-speech.png").convert("RGBA")
    mask = Image.new("L", source.size)
    ImageDraw.Draw(mask).polygon(points, fill=255)
    mask = mask.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(1.7))
    source.putalpha(ImageChops.multiply(source.getchannel("A"), mask))
    source.save(root / f"{host}-art-{view}-layer-mouth.png", optimize=True)

# Closed-lip coverage traced in the idle_patch pixel grid; cover the
# commissures, not just the middle of the lips. The surrounding real cheek
# shading is preserved. These coordinates refer to the unmodified artwork.
CLOSED = {
    ("jati","left"): [(12,20),(26,16),(50,15),(73,15),(100,12),(123,9),(130,13),(122,25),(109,36),(85,48),(60,53),(41,47),(23,34),(12,27)],
    ("jati","mid-left"): [(15,32),(33,29),(55,23),(71,22),(95,17),(115,15),(133,12),(140,17),(132,28),(115,43),(89,55),(61,60),(38,49),(15,39)],
    ("jati","front"): [(12,32),(30,28),(50,21),(69,22),(90,13),(112,10),(131,8),(138,15),(127,27),(109,42),(84,55),(58,61),(38,53),(12,39)],
    ("jati","mid-right"): [(6,32),(27,29),(48,27),(70,24),(91,19),(112,17),(125,14),(132,20),(121,32),(104,45),(81,57),(55,60),(32,54),(6,40)],
    ("jati","right"): [(13,35),(34,31),(55,25),(76,23),(91,20),(116,11),(122,17),(115,31),(104,46),(83,58),(60,65),(42,58),(13,42)],
    ("oli","left"): [(23,25),(35,22),(52,23),(72,20),(90,18),(105,12),(119,8),(127,10),(126,18),(115,25),(99,31),(75,38),(49,39),(31,34),(23,31)],
    ("oli","mid-left"): [(13,32),(25,31),(43,34),(64,34),(89,31),(112,27),(138,20),(161,18),(173,20),(174,28),(161,34),(141,42),(116,50),(74,56),(44,51),(18,43),(13,39)],
    ("oli","front"): [(25,34),(36,32),(55,35),(80,34),(106,32),(131,26),(153,18),(169,17),(180,21),(178,29),(164,35),(146,44),(114,53),(80,57),(50,51),(27,44)],
    ("oli","mid-right"): [(15,34),(28,32),(44,34),(68,35),(94,34),(118,28),(140,21),(161,17),(174,21),(170,29),(152,39),(130,48),(92,56),(58,54),(34,49),(15,42)],
    ("oli","right"): [(20,24),(34,24),(49,25),(68,21),(87,17),(105,12),(119,6),(127,8),(125,16),(110,23),(94,30),(75,38),(53,37),(32,35),(20,31)],
}

manifest = json.loads((root / "art.json").read_text())
for host, views in manifest["hosts"].items():
    for key, spec in views.items():
        source = Image.open(root / f"{host}-art-{key}-idle.png").convert("RGBA")
        w, h = source.size
        x0, y0, x1, y1 = spec["idle_patch"]
        cw, ch = round((x1-x0)*w), round((y1-y0)*h)
        # Work in the source image, with real skin outside the patch supplying
        # the inpaint boundary. Cropping before healing creates artificial
        # dark streaks at the crop edges.
        mask = Image.new("L", source.size)
        points = [(x0*w + (x1-x0)*w*x/cw, y0*h + (y1-y0)*h*y/ch) for x,y in CLOSED[host,key]]
        ImageDraw.Draw(mask).polygon(points, fill=255)
        core = mask.filter(ImageFilter.MaxFilter(7))
        repair = core.filter(ImageFilter.MaxFilter(11))
        pad = 24
        l,t,r,b = repair.getbbox()
        box = (max(0,l-pad),max(0,t-pad),min(w,r+pad),min(h,b+pad))
        rgb = np.array(source.crop(box).convert("RGB"))
        healed = cv2.inpaint(rgb, np.array(repair.crop(box)), 7, cv2.INPAINT_NS)
        # The repaired skin is never exposed outside the old lip footprint,
        # and feathering takes place beyond the fully suppressed contour.
        blend_mask = core.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(2.0))
        repaired = Image.new("RGBA", source.size)
        repaired.paste(Image.fromarray(healed).convert("RGBA"), box)
        repaired.putalpha(ImageChops.multiply(blend_mask,source.getchannel("A")))
        crop = repaired.transform((cw,ch),Image.Transform.EXTENT,(x0*w,y0*h,x1*w,y1*h),Image.Resampling.BICUBIC)
        crop.save(root / f"{host}-art-{key}-mouth-clean.png", optimize=True)

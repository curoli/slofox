#!/usr/bin/env python3
"""Feather only the lips and immediate skin on the existing speech artwork."""
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFilter

root = Path(__file__).resolve().parents[1] / "assets/avatars/cartoon"
# Source crop pixel coordinates, traced around the lips (not the nose,
# cheek contour, hair or chin). The outer halo is soft and transparent.
OUTLINES = {
    ("jati", "front"): [(25,47),(43,39),(61,31),(76,35),(89,31),(103,31),(124,28),(142,25),(136,43),(119,64),(102,78),(81,85),(61,77),(43,63)],
    ("jati", "left"): [(25,33),(40,28),(56,25),(70,27),(87,26),(106,24),(133,20),(125,40),(111,57),(91,72),(70,79),(52,68),(36,52)],
    ("jati", "right"): [(30,47),(45,38),(61,32),(73,35),(88,29),(108,26),(125,26),(120,43),(107,62),(93,76),(74,81),(54,72),(38,58)],
    ("oli", "front"): [(30,53),(51,45),(79,45),(101,50),(125,48),(151,40),(176,35),(167,55),(145,73),(124,88),(101,91),(79,85),(55,68)],
    ("oli", "left"): [(15,34),(33,29),(55,29),(71,31),(87,27),(107,26),(127,21),(118,39),(101,54),(82,65),(66,67),(44,55),(27,43)],
    ("oli", "right"): [(24,39),(44,33),(62,31),(79,34),(94,31),(111,26),(127,24),(120,40),(105,56),(87,68),(68,70),(48,57),(32,47)],
}
for (host, view), points in OUTLINES.items():
    source = Image.open(root / f"{host}-art-{view}-speech.png").convert("RGBA")
    mask = Image.new("L", source.size)
    ImageDraw.Draw(mask).polygon(points, fill=255)
    mask = mask.filter(ImageFilter.MaxFilter(13)).filter(ImageFilter.GaussianBlur(2.4))
    source.putalpha(ImageChops.multiply(source.getchannel("A"), mask))
    source.save(root / f"{host}-art-{view}-layer-mouth.png", optimize=True)

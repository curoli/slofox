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

# Erase the original resting lip line only while the independently registered
# speaking patch is visible. The same transition opacity is used in the
# shader. This retains the closed-mouth source paintings exactly at rest.
import json
import cv2
import numpy as np
CORNERS = {
    "jati": {"left":((.408299,.327718),(.498755,.321593)),"mid-left":((.434855,.332312),(.530290,.319296)),"front":((.458091,.332312),(.555187,.316998)),"mid-right":((.500415,.331547),(.595851,.319296)),"right":((.555187,.330015),(.638174,.315467))},
    "oli": {"left":((.387446,.325499),(.497835,.310223)),"mid-left":((.417957,.318555),(.528638,.307882)),"front":((.450039,.321018),(.557707,.305419)),"mid-right":((.469814,.318555),(.585139,.304598)),"right":((.506494,.323149),(.617965,.310223))},
}
manifest=json.loads((root/"art.json").read_text())
for host,views in manifest["hosts"].items():
    for key,spec in views.items():
        source=Image.open(root/f"{host}-art-{key}-idle.png").convert("RGBA")
        w,h=source.size
        x0,y0,x1,y1=spec["idle_patch"]
        # Sample the existing idle UV rectangle precisely.
        crop=source.transform((round((x1-x0)*w),round((y1-y0)*h)),Image.Transform.EXTENT,(x0*w,y0*h,x1*w,y1*h),Image.Resampling.BICUBIC)
        cw,ch=crop.size
        a,b=[np.array([(x-x0)/(x1-x0)*cw,(y-y0)/(y1-y0)*ch]) for x,y in CORNERS[host][key]]
        mid=(a+b)*.5
        direction=(b-a)/np.linalg.norm(b-a)
        normal=np.array([-direction[1],direction[0]])
        yy,xx=np.mgrid[:ch,:cw]; pos=np.stack([xx-mid[0],yy-mid[1]],axis=-1)
        dx=pos@direction; dy=pos@normal
        # Allow extra coverage at the commissures, particularly Oli's
        # pronounced dark smile crease. Do not touch the nose or hair.
        rx=np.linalg.norm(b-a)*.5+8
        ry=h*(.022 if host=="jati" else .018)
        dist=np.sqrt((dx/rx)**2+(dy/ry)**2)
        core=(dist<=1).astype(np.uint8)*255
        repair=cv2.dilate(core,np.ones((9,9),np.uint8))
        rgb=np.array(crop.convert("RGB")); healed=cv2.inpaint(rgb,repair,5,cv2.INPAINT_TELEA)
        alpha=np.array(Image.fromarray(core).filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(2.0)))
        edge=np.minimum.reduce([xx,yy,cw-1-xx,ch-1-yy])
        alpha=(alpha*np.clip(edge/4.0,0,1)).astype(np.uint8)
        alpha=np.minimum(alpha,np.array(crop.getchannel("A")))
        Image.fromarray(np.dstack((healed,alpha)),"RGBA").save(root/f"{host}-art-{key}-mouth-clean.png",optimize=True)

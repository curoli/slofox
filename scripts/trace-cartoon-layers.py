#!/usr/bin/env python3
"""Authored semantic layer masks for the bundled avatar illustrations.

The masks are labels, not replacement artwork. Each original source pixel
is assigned to exactly one visible layer. Original color/alpha are untouched.
Coordinates are in normalized image space; the rear hair is the remaining
region after the torso, face, and forearms are identified.
"""
import json
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter
import cv2
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets/avatars/cartoon"
SIZE = 768
COLORS = {1:(255,0,0), 2:(0,255,0), 3:(255,255,0), 4:(0,0,255), 5:(255,0,255)}

# Shoulder/hair edge, neck boundary, and hip outline are traced against the
# original art. The ten illustrations share very similar seated silhouettes.
TORSO = {
    "jati": [(0.23,.81),(.25,.68),(.27,.53),(.30,.48),(.34,.455),(.397,.455),
             (.445,.432),(.469,.395),(.565,.395),(.591,.445),(.66,.468),(.73,.48),
             (.765,.53),(.785,.65),(.83,.82),(.85,1),(.20,1),(.20,.87)],
    "oli": [(.09,.87),(.17,.65),(.19,.54),(.24,.48),(.30,.466),(.385,.41),
            (.40,.378),(.585,.378),(.605,.42),(.677,.47),(.75,.49),(.78,.57),
            (.81,.71),(.90,.88),(.91,1),(.08,1)]
}
# Front hair and visible face, up to chin. The cheek/ear boundary moves with
# the individual gaze pose; start/end/chin positions are authored separately.
# Each entry: left face/hair boundary x at y=.30, chin x, right edge x, outer
# hair x on the left and right at y=.13.
FACE = {
 "jati": {
   "left":(.351,.460,.597,.292,.656),
   "mid-left":(.377,.501,.624,.301,.674),
   "front":(.395,.519,.644,.311,.685),
   "mid-right":(.417,.555,.651,.310,.693),
   "right":(.457,.591,.671,.324,.699),
 },
 "oli": {
   "left":(.337,.469,.580,.297,.608),
   "mid-left":(.377,.481,.603,.300,.644),
   "front":(.391,.515,.627,.298,.660),
   "mid-right":(.414,.550,.637,.301,.666),
   "right":(.441,.578,.664,.335,.681),
 }
}
# Forearm polygons trace the elbow folds and separation from clothing.
# Their inner edges remain at the upper-arm attachment. The far outer
# portion can include transparent pixels but never adds visible pixels.
ARMS = {
 "jati": [
   [(.18,.79),(.305,.797),(.339,.833),(.377,.886),(.419,.886),(.460,.903),(.502,.965),(.518,1),(.14,1),(.14,.79)],
   [(.718,.807),(.83,.789),(.88,.81),(.88,1),(.558,1),(.577,.95),(.618,.903),(.650,.889),(.681,.889)]
 ],
 "oli": [
   [(.065,.80),(.231,.801),(.253,.841),(.284,.879),(.333,.884),(.371,.910),(.409,.965),(.425,1),(.06,1)],
   [(.748,.797),(.862,.788),(.93,.82),(.93,1),(.625,1),(.645,.957),(.678,.91),(.7,.884),(.748,.88)]
 ]
}
# Original extreme Oli poses were framed a little differently. Torso and
# arms use their own authored coordinates for these two views.
OLI_EXTREME = {
 "left": [
   [(.068,.795),(.221,.795),(.245,.838),(.277,.883),(.318,.886),(.36,.904),(.410,.968),(.425,1),(.06,1)],
   [(.747,.797),(.865,.788),(.92,.82),(.92,1),(.626,1),(.646,.953),(.676,.907),(.699,.884),(.747,.88)]
 ],
 "right": [
   [(.105,.80),(.258,.80),(.279,.847),(.327,.891),(.363,.886),(.403,.910),(.445,.973),(.459,1),(.095,1)],
   [(.779,.797),(.901,.788),(.96,.82),(.96,1),(.668,1),(.688,.956),(.721,.913),(.744,.886),(.78,.88)]
 ]
}

def polygon(draw, coords, label, size):
    w,h=size
    draw.polygon([(round(x*(w-1)),round(y*(h-1))) for x,y in coords],fill=COLORS[label])

def mask(who, view, spec):
    origin = Image.open(ASSETS/f"{who}-art-{view}-idle.png").convert("RGBA")
    size = origin.size if view == "front" else (SIZE,SIZE)
    width,height = size
    image=Image.new("RGB",size,COLORS[1])
    d=ImageDraw.Draw(image)
    torso=TORSO[who]
    if who=="oli" and view=="right":
        torso=[(x+.035 if y>.44 else x+.045,y) for x,y in torso]
    polygon(d,torso,2,size)
    left,chin,right,hl,hr=FACE[who][view]
    ychin=spec["landmarks"][6][1]
    # The front of the hair includes the crown and hairline. Keep lower locks
    # and ears behind the torso and put the face in front of the neck.
    polygon(d,[(hl-.025,0),(hr+.033,0),(hr+.018,.16),(right+.018,.235),
               (right,.305),(chin+.055,ychin-.024),(chin+.016,ychin+.008),
               (chin-.035,ychin+.008),(left,.322),(left-.023,.257),
               (hl-.005,.17)],3,size)
    for i,coords in enumerate(OLI_EXTREME.get(view,ARMS[who]) if who=="oli" else ARMS[who]):
        polygon(d,coords,4+i,size)
    # Refine the manually drawn regions with color only at the clothing
    # boundary. This does not alter the art; it keeps a red skirt or dark
    # trousers from moving with a hand where the two overlap.
    source = origin.resize(size, Image.Resampling.BILINEAR)
    mask_pixels, art_pixels = image.load(), source.load()
    # A two-pixel halo retains the darker nail/antialias fringe around the
    # fingertips when the hand mesh moves independently from the torso.
    # Restrict this to the distal portion, where there is no face or hair.
    skin_outline = Image.new("L", size)
    skin_outline.putdata([
        255 if a >= 24 and r > 90 and r > g + 22 and g > b + 8 else 0
        for r, g, b, a in source.getdata()
    ])
    skin_outline = skin_outline.filter(ImageFilter.MaxFilter(7 if view == "front" else 5)).load()
    for y in range(height):
        vy = y/(height-1)
        for x in range(width):
            vx = x/(width-1)
            r,g,b,a = art_pixels[x,y]
            if a < 24:
                continue
            label = mask_pixels[x,y]
            skin = r > 90 and r > g + 22 and g > b + 8
            # Genuine red clothing and black trousers never belong to a
            # moving hand, even in the expanded skin-colour fringe.
            if view == "front" and vy > .79:
                red_dress = who == "jati" and g < 77 and r > g*1.60 and b >= g and r > b+22 and a>=100
                dark_trousers = who == "oli" and vy > .90 and max(r,g,b)<65 and a>=220
                if red_dress or dark_trousers:
                    mask_pixels[x,y] = COLORS[2]
                    continue
            # The frontal body is held stationary during gaze changes.
            # At the actual elbow crease, classify the full exposed arm,
            # including the inner skin next to the shirt. Otherwise a
            # narrow green (torso) strip remains on the moving forearm.
            if view == "front" and vy > .79 and skin_outline[x,y]:
                if who == "jati":
                    mask_pixels[x,y] = COLORS[4 if vx < .536 else 5]
                    continue
                # Oli's beige shirt is close to skin in color. Only
                # expand the inner edge of the right elbow in its exposed
                # silhouette; the original left trace is already complete.
                if vy < .87 and vx > .70:
                    mask_pixels[x,y] = COLORS[5]
                    continue
            if who == "oli" and view == "front" and vy > .94 and ((.24 < vx < .435) or (.65 < vx < .835)) and max(r,g,b) >= 70:
                mask_pixels[x,y] = COLORS[4 if vx < .53 else 5]
                continue
            if vy > (.86 if who == "jati" else .90) and skin_outline[x,y]:
                # All fingertip pixels, including the fine edge, follow
                # their own hand instead of being stranded in the clothing.
                split = .536 if who == "jati" else (.56 if view == "right" else .53)
                mask_pixels[x,y] = COLORS[4 if vx < split else 5]
                continue
            if label in (COLORS[4],COLORS[5]):
                if who=="jati" and (g < 77 and r > g*1.60):
                    mask_pixels[x,y] = COLORS[2]
                elif who=="oli" and vy > .88 and not skin:
                    # At the frontal fingertips the nails and dark folds
                    # must remain part of the original hand even when they
                    # fall outside a skin-color threshold. Exclude only
                    # genuinely dark waistband pixels, not shaded skin.
                    if view != "front" or max(r,g,b) < 70:
                        mask_pixels[x,y] = COLORS[2]
            elif label==COLORS[1] and skin and vy > .387:
                # The neck, shoulder, and exposed arm must stay on the
                # torso, not leave thin skin ribbons on the rear hair.
                mask_pixels[x,y] = COLORS[2]
            elif label==COLORS[2] and vy < .79 and (vx < .36 or vx > .65):
                # Lower dark locks remain in the rear hair layer.
                if who=="jati" and r < 100 and abs(r-g) < 30 and abs(g-b)<26:
                    mask_pixels[x,y] = COLORS[1]
    return image

def torso_underpaint(who, mask_image):
    """Extend only the hidden garment behind the lower cut and hands.

    All existing visible non-arm pixels stay byte-identical. Use the nearest
    actual garment color in two dimensions, never copy a hand into the torso.
    The modest overlap is under the separate forearm layers, so no extra skin
    edges are fabricated. The lower edge remains occluded by the desk.
    """
    source=Image.open(ASSETS/f"{who}-art-front-idle.png").convert("RGBA")
    paint=source.copy()
    labels=mask_image.copy()
    w,h=source.size
    src=source.load(); dst=paint.load(); out=labels.load(); lab=mask_image.load()
    # Authored garment edges from the original frontal waist/silhouette.
    control = [(0.84,.39,.66),(.90,.32,.71),(.969,.255,.775),(.984,.255,.775)] if who=="jati" else [(0.88,.315,.655),(.91,.315,.665),(.966,.30,.680),(.990,.30,.680)]
    def limits(v):
        for (a,l0,r0),(b,l1,r1) in zip(control,control[1:]):
            if v<=b:
                t=max(0,min(1,(v-a)/(b-a)))
                return l0+(l1-l0)*t, r0+(r1-r0)*t
        return control[-1][1:]
    rgb=np.array(source)
    semantic=np.array(mask_image)
    R,G,B,A=[rgb[:,:,i].astype(np.int32) for i in range(4)]
    yy,xx=np.mgrid[:h,:w]; vy=yy/(h-1); vx=xx/(w-1)
    body=np.all(semantic==COLORS[2],axis=2)
    # Only genuine garment pixels can seed the underpaint. In particular
    # the red dress has blue at least as strong as green, unlike skin.
    if who=="jati":
        garment=(R>G*1.45)&(G<90)&(B>=G)
    else:
        garment=((vy>.91)&(np.maximum.reduce([R,G,B])<105)) | ((vy<=.91)&(vx>.33)&(vx<.65))
    known=body & garment & (A>245) & (vy>.78)
    assert np.any(known)
    # Complete the hidden band from the nearest actual garment colour in
    # TWO dimensions, then smooth only synthesized pixels. This avoids
    # horizontal stripes and skin-coloured streaks from copying a scanline.
    _, nearest=cv2.distanceTransformWithLabels((~known).astype(np.uint8),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
    palette=np.zeros((int(nearest.max())+1,3),dtype=np.uint8)
    palette[nearest[known]]=rgb[:,:,:3][known]
    fill=cv2.GaussianBlur(palette[nearest],(0,0),5.0)
    for y in range(round(control[0][0]*(h-1)),round(control[-1][0]*(h-1))+1):
        v=y/(h-1); l,r=limits(v); xa,xb=round(l*(w-1)),round(r*(w-1))
        for x in range(xa,xb+1):
            alpha=src[x,y][3]
            # Natural open spaces between the elbow and waist must stay
            # open. Extend transparent pixels only beyond the lower hem,
            # near its center, not sideways across an exposed silhouette.
            hidden=lab[x,y] in (COLORS[4],COLORS[5]) and alpha>=24
            below_hem=alpha<220 and v>(.966 if who=="jati" else .974) and (.32<x/(w-1)<.70 if who=="jati" else .34<x/(w-1)<.655)
            if not (hidden or below_hem): continue
            r,g,b=map(int,fill[y,x])
            dst[x,y]=(r,g,b,255)
            out[x,y]=COLORS[2]
    paint.save(ASSETS/f"{who}-art-front-underpaint.png",optimize=True)
    labels.save(ASSETS/f"{who}-art-front-underpaint-mask.png",optimize=True)

def arm_overlap(who, mask_image):
    """Narrow skin overlap at the fixed proximal cut, never over clothing.

    This is the render mask for the forearms only. Keep the original body
    labels untouched: the stationary upper arm sits behind the overlapping
    edge of its own forearm, so tiny rasterization gaps cannot show through.
    """
    source=np.array(Image.open(ASSETS/f"{who}-art-front-idle.png").convert("RGBA"))
    mask=np.array(mask_image); result=mask.copy(); h,w=source.shape[:2]
    R,G,B,A=[source[:,:,i].astype(np.int32) for i in range(4)]
    yy,xx=np.mgrid[:h,:w]; vy=yy/(h-1); vx=xx/(w-1)
    skin=(A>=24)&(R>90)&(R>G+20)&(G>B+8)
    proximal=(vy>.74)&(vy<.89)&np.all(mask==COLORS[2],axis=2)&skin
    kernel=cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(37,37))
    for side in range(2):
        arm=np.all(mask==COLORS[4+side],axis=2)
        near=cv2.dilate(arm.astype(np.uint8),kernel)>0
        outer=(vx<(.38 if who=="jati" else .33)) if side==0 else (vx>(.66 if who=="jati" else .70))
        result[near&proximal&outer]=COLORS[4+side]
    Image.fromarray(result,"RGB").save(ASSETS/f"{who}-art-front-arm-overlap.png",optimize=True)

def main():
    manifest=json.loads((ASSETS/"art.json").read_text())
    for who,views in manifest["hosts"].items():
        for view,spec in views.items():
            output=ASSETS/f"{who}-art-{view}-layers.png"
            result=mask(who,view,spec)
            result.save(output,optimize=True)
            if view=="front":
                torso_underpaint(who,result)
                arm_overlap(who,result)
if __name__=="__main__":
    main()

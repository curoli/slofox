#!/usr/bin/env python3
"""Trace dedicated head-only layers for the standing Shorts hosts.

The 20 PNG derivatives retain the existing approved gaze illustrations and
UV coordinates. All contours follow the original drawings, not the shape
of the standing body's fixed neck. The real face and front hair end at the
mandibular contour; the separate rear layer holds hair and ears only. Its
small hidden underlap is filled from nearby actual hair, never old skin.
Classic's sources and masks are untouched.
"""
from pathlib import Path
import runpy
import cv2
import numpy as np
from PIL import Image, ImageDraw

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/'assets/avatars/cartoon'
DST=ROOT/'assets/avatars/shorts'
KEYS=['left','mid-left','front','mid-right','right']
classic=runpy.run_path(str(ROOT/'scripts/trace-oli-seated.py'))

# Normalized (x, y) measurements along the actual underside of the
# mandible, tracked separately in each original source drawing.
JATI_JAW={
 'left': [(36.7,29.3),(37.0,31.0),(38.0,33.2),(40.0,35.6),(42.0,37.6),(43.6,39.0),(45.5,39.8),(47.0,39.9),(49.0,39.6),(51.0,38.9),(53.0,38.0),(55.0,36.8),(57.0,35.5),(58.4,33.9),(59.2,31.6),(59.4,29.7)],
 'mid-left': [(37.8,29.0),(38.4,31.3),(39.4,33.4),(41.1,35.5),(43.5,37.4),(46.0,39.0),(48.0,39.9),(50.0,39.9),(52.0,39.3),(54.0,38.4),(56.0,37.2),(58.0,36.0),(59.5,34.4),(60.7,32.4),(61.2,29.8)],
 'front': [(38.8,29.0),(39.4,31.2),(40.5,33.5),(42.1,35.5),(44.5,37.1),(47.0,38.5),(49.5,39.6),(52.0,39.9),(54.3,39.3),(56.4,38.3),(58.5,36.9),(60.5,35.2),(61.8,33.4),(62.4,31.1),(62.9,29.0)],
 'mid-right': [(41.5,29.5),(42.2,31.7),(43.4,34.0),(45.5,35.9),(48.0,37.4),(50.5,38.5),(53.0,39.5),(55.0,39.9),(57.0,39.4),(59.0,38.4),(61.0,36.8),(62.5,35.0),(63.6,33.0),(64.3,30.5),(64.6,29.3)],
 'right': [(45.0,29.8),(45.6,32.4),(46.8,34.4),(49.0,36.2),(51.5,37.5),(54.0,38.5),(56.5,39.2),(59.0,39.5),(61.0,38.9),(62.5,37.7),(64.0,35.9),(65.2,33.7),(66.0,31.5),(66.5,29.3)],
}
# y, left visible skin edge, right visible skin edge. These are traced at
# the real cheek/hair, then neck/hair interfaces. They bound the forbidden
# skin in the hair layer, including the stationary shoulder junction.
JATI_SIDES={
 'left':[(19,35.3,57.4),(23,36.1,58.4),(27,36.6,59.1),(29,36.7,59.4),(30,36.8,59.3),(32,37.8,58.8),(34,39.1,58.5),(36,41.1,58.4),(38,43.3,58.4),(40,46.2,58.5),(42,46.3,59.1),(44,44.1,60.9),(46,40.5,64.9)],
 'mid-left':[(19,37.0,59.3),(23,37.6,60.6),(27,37.8,61.2),(29,37.8,61.4),(30,38.1,61.1),(32,38.7,60.4),(34,40.0,59.1),(36,42.2,58.7),(38,44.9,58.7),(40,46.8,58.8),(42,46.9,59.5),(44,44.4,60.9),(46,40.6,64.9)],
 'front':[(19,38.0,60.7),(23,38.5,62.2),(27,38.9,62.8),(29,39.0,62.9),(30,39.1,62.7),(32,39.7,62.3),(34,41.1,61.1),(36,43.3,59.0),(38,46.1,58.9),(40,46.8,58.9),(42,46.9,59.4),(44,44.5,61.0),(46,40.6,65.0)],
 'mid-right':[(19,40.8,63.3),(23,41.1,64.3),(27,41.6,64.6),(29,41.8,64.6),(30,41.9,64.5),(32,42.4,64.0),(34,43.8,62.9),(36,46.1,61.1),(38,47.0,59.4),(40,47.0,59.0),(42,47.0,59.5),(44,44.7,61.1),(46,40.7,65.0)],
 'right':[(19,44.7,64.4),(23,45.1,65.7),(27,45.1,66.4),(29,45.1,66.6),(30,45.3,66.3),(32,45.7,65.9),(34,45.9,65.1),(36,46.8,63.6),(38,46.9,61.4),(40,46.9,59.0),(42,46.9,59.4),(44,44.8,61.0),(46,40.7,65.0)],
}
# Oli's upper face keeps the original measured registration. The legacy
# left endpoint was formerly kept as a combined texture, so its physical
# mandibular arc is measured here too.
OLI_JAW={k:[(x*100,y*100) for x,y in v] for k,v in classic['MEASURED_JAW'].items()}
OLI_JAW['left']=[(36.3,29.5),(37.0,32.0),(38.7,34.5),(40.0,36.3),(42.0,38.0),(43.8,39.1),(45.5,39.6),(47.2,39.6),(49.0,39.1),(51.0,38.4),(53.0,37.4),(55.1,35.9),(56.5,34.2),(57.5,32.1),(58.0,29.5)]
# Complete cheek/neck bands; below the jaw the central neck must be clear.
OLI_SIDES={
 'left':[(19,35.8,60.0),(23,36.1,61.4),(27,36.3,58.8),(29,36.3,58.0),(30,36.7,57.9),(32,37.9,57.8),(34,39.3,57.5),(36,40.3,57.1),(38,41.1,56.9),(40,41.8,56.5),(42,40.1,57.8),(44,37.9,60.0),(46,34.5,65.0)],
 'mid-left':[(19,38.2,63.0),(23,38.4,63.1),(27,38.6,60.0),(29,38.8,59.9),(30,39.0,59.8),(32,39.8,59.7),(34,41.1,59.5),(36,42.3,59.3),(38,43.1,58.4),(40,43.1,58.2),(42,41.8,59.7),(44,39.6,62.0),(46,36.0,66.0)],
 'front':[(19,39.2,63.6),(23,39.6,63.9),(27,39.8,62.0),(29,40.3,60.8),(30,40.5,60.7),(32,41.1,60.0),(34,42.3,59.8),(36,43.0,59.4),(38,43.8,58.8),(40,43.9,58.7),(42,42.1,60.2),(44,40.0,62.5),(46,36.0,66.0)],
 'mid-right':[(19,40.4,63.5),(23,41.5,63.4),(27,42.0,62.2),(29,42.1,62.1),(30,42.2,62.1),(32,42.8,61.7),(34,43.5,61.0),(36,43.8,60.6),(38,43.7,59.7),(40,43.2,59.2),(42,41.7,60.7),(44,39.5,62.8),(46,36.0,66.0)],
 'right':[(19,43.7,64.2),(23,44.6,64.1),(27,44.5,64.7),(29,44.7,64.7),(30,44.8,64.6),(32,44.9,64.3),(34,45.0,63.8),(36,45.2,62.7),(38,45.3,61.8),(40,45.5,61.3),(42,43.0,63.2),(44,40.3,65.4),(46,36.9,68.0)],
}

def smooth(x):
    x=np.clip(x,0,1); return x*x*(3-2*x)

def traced_jaw(points,w):
    pts=[(x/100,y/100) for x,y in points]
    xs=np.arange(w)/(w-1)
    t=np.linspace(pts[0][0],pts[-1][0],512)
    curve=classic['trace_curve'](t,pts)
    return np.interp(xs,t,curve)[None,:],pts[0][0],pts[-1][0]


def layers(host,key):
    source=Image.open(SRC/f'{host}-art-{key}-idle.png').convert('RGBA')
    raw=np.array(source);h,w=raw.shape[:2];x=np.arange(w)[None,:]/(w-1);y=np.arange(h)[:,None]/(h-1)
    full=raw[:,:,3].astype(np.float32)/255
    if host=='oli':
        # The existing full head silhouette is already clean. Use original
        # head alpha as the exterior hair support, not its old split mask.
        full_head=np.array(Image.open(SRC/f'oli-art-{key}-head.png').convert('RGBA'))[:,:,3]/255
        hair_support=full_head
    else:
        hair_support=full*(1-smooth((y-.397)/.065))
    jaw,jl,jr=traced_jaw((JATI_JAW if host=='jati' else OLI_JAW)[key],w)
    rows,left,right=np.array((JATI_SIDES if host=='jati' else OLI_SIDES)[key],dtype=float).T/100
    l=np.interp(y[:,0],rows,left)[:,None]
    r=np.interp(y[:,0],rows,right)[:,None]
    # The jaw arc itself determines the cut; the side guides stop skin
    # bleeding into the ear/hair region above the jaw endpoints.
    face=smooth((x-l)*w+0.5)*smooth((r-x)*w+0.5)*smooth((jaw-y)*h+0.5)
    # Do not clamp an entire cheek to the x of a jaw endpoint: the
    # cheek continues above the endpoint on a natural curved side.
    # Oli already has measured front coverage; preserve it wherever the
    # real mandibular contour permits, including the lateral cheek.
    if host=='oli':
        previous=np.array(Image.open(SRC/f'oli-art-{key}-face.png').convert('RGBA'))[:,:,3]/255
        face=np.maximum(face,previous*smooth((jaw-y)*h+0.5))
    # Forehead and the complete crown/front hair remain unmodified. At the
    # narrow shared hair seam both parts carry the same source colour.
    crown=1-smooth((y-.23)*h/2+0.5)
    face=np.maximum(face,crown)*full
    # The traced geometric contour can lie a few pixels into dark hair.
    # Within its narrow lower-face border retain genuine skin only;
    # grey/black hair belongs behind the face and must not move with the jaw.
    rr,gg,bb=np.moveaxis(raw[:,:,:3].astype(float),-1,0)
    if host=='jati':
        boundary=(y>.29)&((x<l+.026)|(x>r-.026)|(y>jaw-.020))
        skin=smooth((rr-105)/43)*smooth((rr-gg-13)/20)
        face=face*np.where(boundary,skin,1)

    # Actual hair is on either side of the observed skin boundary. A tiny
    # inward margin prevents reclassifying the dark chin shadow as hair.
    # Above the ear base retain the original ears as part of the rear.
    margin=2.0/w
    side=np.maximum(smooth((l-x-margin)*w+0.5),smooth((x-r-margin)*w+0.5))
    ear_end=.335 if host=='jati' else .308
    hair_allowed=np.maximum(1-smooth((y-(ear_end-.010))/.010),side)
    rr,gg,bb=np.moveaxis(raw[:,:,:3].astype(float),-1,0)
    warm=(rr>117)&(rr-gg>25)&(gg-bb>14)
    near_skin=(np.abs(x-l)<.024)|(np.abs(x-r)<.024)|((x>=l)&(x<=r))
    # After the ears, no warm skin in the narrow central seam may enter
    # the rear layer. Hair highlights away from that seam remain exact.
    forbidden=warm&near_skin&(y>ear_end)
    hair_allowed=np.where(forbidden,0,hair_allowed)
    base=hair_support*(1-np.clip(face,0,1))*hair_allowed*(1-crown)
    # True source-over underlap of real hair behind the face. The added
    # opaque coverage is never outside the original head silhouette or
    # visible below the jaw. No facial RGB is carried into this underlap.
    seed=(base>.96)&(~warm)
    if not seed.any(): raise RuntimeError(f'No hair seed: {host} {key}')
    _, ids=cv2.distanceTransformWithLabels((~seed).astype(np.uint8),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
    coords=np.zeros((ids.max()+1,2),dtype=np.int32)
    yy,xx=np.nonzero(seed);coords[ids[yy,xx]]=np.stack((yy,xx),axis=1)
    dilated=cv2.dilate(base.astype(np.float32),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(21,21)))
    added=np.minimum(dilated*((face>.99)|((face>.001)&(hair_allowed>.90))),full)
    if host=='jati':
        # Below the ear/cheek, the fixed standing rear-hair layer
        # supplies the underlay. Do not protrude an artificially dilated
        # sliver of moving hair at the extreme animated lower jaw.
        lower=smooth((y-.31)/.025)
        added*=1-lower
        # Exclude tiny isolated specks at the hair/skin contour while
        # preserving the actual outer hair mass.
        margin=5.0/w
        clear_band=(1-smooth((l-x-margin)*w+0.5))*(1-smooth((x-r-margin)*w+0.5))
        base*=1-lower*clear_band
    rear=np.maximum(base,added)
    rear_rgb=raw.copy()
    fill=(rear>base+.001)&(warm|(hair_allowed<.95))
    nearest=coords[ids[fill]];rear_rgb[fill,:3]=raw[nearest[:,0],nearest[:,1],:3]
    # All zero-coverage pixels have no RGB. This keeps the semantic source
    # unambiguous and avoids transparent matte colours in PNG sampling.
    front_rgb=raw.copy()
    # Keep the authored face interior exactly. At its freshly cut one-pixel
    # alpha edge, replace dark matte RGB with adjacent actual skin, so a
    # face over real dark back hair has no sharp speckled fringe.
    interior=cv2.erode(((face>=full*.995)&(full>.90)).astype(np.uint8),np.ones((3,3),np.uint8),iterations=1).astype(bool)
    _, flabel=cv2.distanceTransformWithLabels((~interior).astype(np.uint8),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
    coords=np.zeros((flabel.max()+1,2),dtype=np.int32)
    yy,xx=np.nonzero(interior);coords[flabel[yy,xx]]=np.stack((yy,xx),axis=1)
    fringe=(face>.001)&(face<full*.985)&(y>.25)
    near=coords[flabel[fringe]];front_rgb[fringe,:3]=raw[near[:,0],near[:,1],:3]
    core=(face>=full*.99)&(full>.9)
    assert np.array_equal(front_rgb[core,:3],raw[core,:3]), f"Changed original interior pixels: {host}, {key}"

    for arr,a,kind in [(front_rgb,face,'face'),(rear_rgb,rear,'rear')]:
        arr[:,:,3]=np.round(np.clip(a,0,1)*255).astype(np.uint8)
        arr[arr[:,:,3]==0,:3]=0
        Image.fromarray(arr).save(DST/f'{host}-art-{key}-shorts-{kind}.png',optimize=True)
    # Source-layer check: neither channel may contain a neck/torso in the
    # lowest central band. Rear underlap is allowed only behind face.
    assert np.max(face[y[:,0]>.43])==0
    assert np.max(rear[(face<.001)&(x>l+.003)&(x<r-.003)&(y>ear_end)])==0
    return Image.fromarray(front_rgb),Image.fromarray(rear_rgb),source

if __name__=='__main__':
    for host in ('jati','oli'):
        out=Image.new('RGB',(1500,1200),(40,90,100)); draw=ImageDraw.Draw(out)
        for i,key in enumerate(KEYS):
            face,rear,source=layers(host,key)
            both=rear.copy(); both.alpha_composite(face)
            for row,(kind,im) in enumerate([('source',source),('face',face),('rear',rear),('composed',both)]):
                w,h=im.size; im=im.crop((round(.12*w),round(.08*h),round(.85*w),round(.56*h))); im.thumbnail((300,275))
                bg=Image.new('RGBA',(300,275),(40,90,100,255));bg.alpha_composite(im,((300-im.width)//2,(275-im.height)//2));out.paste(bg.convert('RGB'),(i*300,row*300+25));draw.text((i*300+3,row*300+4),key+' '+kind,fill='white')
        out.save(Path('/var/tmp')/f'shorts-neck-{host}-new-source-layers.png')

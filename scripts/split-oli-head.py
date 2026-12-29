#!/usr/bin/env python3
"""Generate independent front face and overlapping rear hair assets."""
from pathlib import Path
import runpy
import numpy as np
from PIL import Image,ImageFilter,ImageDraw,ImageFont
import cv2
root=Path(__file__).resolve().parents[1]
src=root/'assets/avatars/cartoon'
ns=runpy.run_path(str(root/'scripts/trace-oli-seated.py'))
out=src
keys=['left','mid-left','front','mid-right','right']
# The guides are actual cheek/hair interfaces. Visible ears belong to the
# rear layer; the front stops at the ear attachment rather than the outer ear.
face_sides={
 'left': ns['FACE_SIDES']['left'],
 'mid-left': [(0.23,.384,.596),(.24,.385,.596),(.25,.385,.597),(.26,.385,.597),(.27,.386,.597),(.28,.387,.597),(.29,.388,.598),(.30,.389,.598),(.31,.392,.597),(.32,.395,.594),(.33,.398,.592),(.34,.403,.589),(.35,.409,.587),(.36,.418,.586)],
 'front': [(0.23,.396,.610),(.24,.397,.610),(.25,.397,.610),(.26,.398,.610),(.27,.400,.609),(.28,.400,.609),(.29,.403,.608),(.30,.403,.608),(.31,.405,.607),(.32,.407,.606),(.33,.410,.603),(.34,.414,.597),(.35,.420,.591),(.36,.429,.589)],
 'mid-right': ns['REFINED_FACE_SIDES']['mid-right'],
 'right': [(0.23,.446,.641),(.24,.446,.644),(.25,.446,.644),(.26,.447,.645),(.27,.448,.647),(.28,.449,.648),(.29,.449,.648),(.30,.449,.648),(.31,.448,.647),(.32,.448,.645),(.33,.449,.642),(.34,.449,.640),(.35,.450,.632),(.36,.452,.627),(.37,.452,.622),(.38,.453,.618)]
}
jaw=dict(ns['MEASURED_JAW'])
jaw['right']=[(.447,.316),(.448,.326),(.452,.338),(.461,.348),(.480,.363),(.493,.371),(.507,.377),(.520,.381),(.533,.387),(.546,.391),(.559,.395),(.572,.396),(.586,.393),(.599,.390),(.611,.385),(.618,.379),(.622,.370),(.627,.360),(.632,.350),(.640,.340),(.645,.320)]
# Match the supplied art's source edge; no black fringe from matte color.
def srgb_matte(im, mask):
 a=np.array(im,dtype=np.uint8)
 # Decontaminate only the antialias fringe; never change fully opaque
 # interior pixels. Nearest eroded interior pixel represents actual skin.
 region=mask>=.99
 inside=cv2.erode(region.astype(np.uint8),np.ones((3,3),np.uint8),iterations=1).astype(bool)
 _,label=cv2.distanceTransformWithLabels((~inside).astype(np.uint8),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
 ix=np.zeros((label.max()+1,2),dtype=np.int32)
 yy,xx=np.nonzero(inside);ix[label[yy,xx]] = np.stack((yy,xx),axis=1)
 fringe=(mask>0)&(mask<.995)&(np.arange(mask.shape[0])[:,None] > .230*mask.shape[0])
 indices=ix[label[fringe]]
 a[fringe,:3]=a[indices[:,0],indices[:,1],:3]
 a[:,:,3]=np.rint(mask*255).astype(np.uint8)
 return Image.fromarray(a)
# Rear overlap lies behind the face and body. Extend only into pixels
# covered by the foreground; never create a second neck or a new outline.
def extend_rear(rgb, base, face, full):
    rgb_values=np.array(rgb).astype(np.float32)/255
    red,green,blue=np.moveaxis(rgb_values[:,:,:3],-1,0)
    # Use only dark hair for the hidden overlap. In particular do not
    # stretch an ear or a fragment of skin into the concealed region.
    seed=(base>=.98)&((red<.38)|((red-green)<.085))
    if not seed.any():
        seed=base>=.98
    _,labels=cv2.distanceTransformWithLabels((~seed).astype(np.uint8),
        cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
    coords=np.zeros((labels.max()+1,2),dtype=np.int32)
    yy,xx=np.nonzero(seed);coords[labels[yy,xx]]=np.stack((yy,xx),axis=1)
    dilated=cv2.dilate(base.astype(np.float32),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(31,31)))
    # A true underlap must be opaque while the front is only partly
    # covered. Multiplying the overlap by front alpha would reopen a
    # transparent seam in both layers at the same place.
    rear=np.minimum(np.maximum(base,dilated*(face>0.0001)),full)
    a=np.array(rgb).copy()
    added=(rear>base+.001)&(face>.995)&(np.arange(face.shape[0])[:,None]>.245*face.shape[0])
    # Preserve the source color wherever the front is not fully opaque,
    # including the common hair-to-hair seam above the temples. Synthesize
    # dark hair only in the concealed interior of the underlap.
    # Existing visible hair keeps its original RGB, including the
    # antialiased exterior silhouette.
    nearest=coords[labels[added]]
    a[added,:3]=a[nearest[:,0],nearest[:,1],:3]
    a[:,:,3]=np.rint(rear*255).astype(np.uint8)
    return Image.fromarray(a)

for key in keys:
    orig=Image.open(src/f'oli-art-{key}-idle.png').convert('RGBA')
    head=Image.open(src/f'oli-art-{key}-head.png').convert('RGBA')
    w,h=orig.size
    full=np.array(head.getchannel('A')).astype(float)/255
    y=np.arange(h)[:,None]/(h-1);x=np.arange(w)[None,:]/(w-1)
    if key=='left':
        # The approved left fixed pose still uses its original renderer.
        # Produce split artwork only for a transition FROM that pose.
        g=np.array(Image.open(src/f'oli-art-{key}-head-layers.png'))[:,:,1].astype(float)/255
        alpha=full*g
        base=full*(1-g)
    else:
        rows,left,right=map(np.array,zip(*face_sides[key]))
        l=np.interp(y[:,0],rows,left)[:,None];r=np.interp(y[:,0],rows,right)[:,None]
        pts=jaw[key];jl,jr=pts[0][0],pts[-1][0];jy_l,jy_r=pts[0][1],pts[-1][1]
        xjaw=np.linspace(jl,jr,240)
        jy=ns['trace_curve'](xjaw,pts)
        lower=np.interp(x[0],xjaw,jy)[None,:]
        l=np.where(y>=jy_l,jl,l);r=np.where(y>=jy_r,jr,r)
        face=ns['smooth']((x-l)*w+.25)*ns['smooth']((r-x)*w+.25)*ns['smooth']((lower-y)*h+.25)
        face=np.maximum(face,1-ns['smooth']((y-.23)*h/2+.5))
        # A narrow feather on the freshly traced interior edge, not the
        # original exterior hair silhouette.
        face=np.asarray(Image.fromarray(np.rint(face*255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.15))).astype(float)/255
        alpha=face*np.array(orig.getchannel('A')).astype(float)/255
        # The rear is only either side of the face; below the jaw no
        # old chin or neck skin is left in the empty center.
        side=(x<l)|(x>r)|(y<=.23)
        base=full*(1-face)*side
    face=srgb_matte(orig,alpha)
    rear=extend_rear(head,base,alpha,np.maximum(full,alpha))
    face.save(src/f'oli-art-{key}-face.png',optimize=True)
    rear.save(src/f'oli-art-{key}-rear.png',optimize=True)

# Share the lateral face boundaries with continuous gaze registration.
# Values are sampled uniformly over the cheek area; no lip/eye landmark
# is changed. The accepted left endpoint remains on its original path.
guide_path=root/'src'/'studio'/'oli_face_sides.rs'
guide_rows=[]
for key in keys:
    rows,l,r=map(np.array,zip(*face_sides[key]))
    ys=np.linspace(.23,.36,27)
    guide_rows.append(list(zip(np.interp(ys,rows,l),np.interp(ys,rows,r))))
guide_path.write_text('// Generated by scripts/split-oli-head.py.\n#[allow(clippy::excessive_precision)]\nconst OLI_FACE_SIDES: [[[f32; 2]; 27]; 5] = [\n'+
    ''.join('    [\n'+''.join(f'        [{l:.7f}, {r:.7f}],\n' for l,r in guide)+'    ],\n' for guide in guide_rows)+'];\n')

#!/usr/bin/env python3
"""Separate the seated Oli artwork into a real torso/neck and authored head poses.

The five outlines follow the jaw and the lower hair edge in the original
illustrations. No shirt or neck pixels are used by the head renderer. Only
alpha changes in the head derivatives; all face and mouth UVs are unchanged.
"""
from pathlib import Path
from PIL import Image, ImageOps, ImageDraw, ImageFilter
import numpy as np

root = Path(__file__).resolve().parents[1] / 'assets' / 'avatars'
cartoon = root / 'cartoon'
# (normalized x, normalized bottom edge); trace the actual jaw, then follow
# the dark hair on either side. The source alpha supplies the outer contour.
OUTLINES = {
 # The lower jaw curves below are traced from each original at high zoom:
 # follow the actual underside of the chin (including its natural shadow),
 # not the brighter front of the chin or a generic smoothed face oval.
 'left': [(0,.25),(.24,.43),(.28,.447),(.31,.450),(.34,.438),(.37,.423),(.39,.402),
          (.40,.369),(.41,.382),(.42,.393),(.43,.400),(.44,.404),(.45,.406),(.46,.406),
          (.47,.404),(.48,.401),(.49,.397),(.50,.393),(.51,.387),(.52,.381),(.53,.373),
          (.54,.365),(.55,.355),(.56,.343),(.57,.329),(.578,.311),(.584,.316),
          (.585,.399),(.595,.414),(.62,.44),(.65,.46),(.68,.46),(.71,.445),(.75,.40),(1,.25)],
 'mid-left': [(0,.25),(.25,.42),(.28,.44),(.32,.45),(.35,.438),(.38,.424),(.40,.414),
              (.415,.369),(.425,.378),(.435,.388),(.445,.395),(.455,.400),(.465,.402),
              (.475,.403),(.485,.403),(.495,.401),(.505,.398),(.515,.393),(.525,.388),
              (.535,.381),(.545,.375),(.555,.367),(.565,.359),(.575,.350),(.585,.341),
              (.595,.329),(.604,.312),(.610,.316),(.611,.398),(.625,.42),(.65,.445),
              (.68,.465),(.71,.45),(.75,.40),(1,.25)],
 'front': [(0,.25),(.25,.42),(.29,.446),(.32,.455),(.35,.448),(.38,.432),(.40,.405),
           (.419,.373),(.432,.360),(.442,.369),(.452,.376),(.462,.383),(.472,.388),
           (.482,.393),(.492,.396),(.502,.398),(.512,.399),(.522,.399),(.532,.397),
           (.542,.394),(.552,.390),(.562,.384),(.572,.378),(.582,.370),(.592,.361),
           (.602,.350),(.611,.336),(.617,.319),(.623,.324),(.624,.409),(.630,.426),
           (.65,.447),(.68,.461),(.72,.445),(.75,.40),(1,.25)],
 'mid-right': [(0,.25),(.25,.42),(.28,.446),(.32,.455),(.35,.446),(.38,.427),(.40,.412),
               (.417,.388),(.426,.352),(.434,.337),(.438,.342),(.448,.353),(.458,.363),(.468,.372),(.478,.380),
               (.488,.387),(.498,.392),(.508,.397),(.518,.400),(.528,.403),(.538,.404),
               (.548,.403),(.558,.401),(.568,.397),(.578,.391),(.588,.382),(.598,.371),
               (.608,.357),(.618,.339),(.622,.327),(.630,.332),(.631,.408),(.660,.433),
               (.683,.452),(.71,.462),(.74,.427),(1,.25)],
 'right': [(0,.25),(.26,.425),(.3,.45),(.34,.458),(.38,.452),(.41,.429),(.435,.402),
           (.438,.380),(.443,.326),(.446,.315),(.451,.332),(.458,.342),(.468,.351),(.478,.360),(.488,.369),(.498,.376),
           (.508,.383),(.518,.389),(.528,.394),(.538,.398),(.548,.401),(.558,.402),
           (.568,.402),(.578,.401),(.588,.398),(.598,.393),(.608,.387),(.618,.378),
           (.628,.367),(.638,.353),(.646,.335),(.654,.336),(.655,.407),(.663,.43),
           (.68,.45),(.71,.459),(.75,.42),(1,.25)],
}

# The actual skin/hair boundaries down the sides of the neck. Each
# curve follows the source illustration, NOT the seated body's outline.
# Retain the complete continuous inner hair strand instead of cutting it
# at the x-coordinate of a jaw point or applying a darkness threshold.
# Hand-traced inner edge of the hair, from the left hair tips up to
# the jaw and from the other jaw joint down to the right hair tips.
# Unlike a bottom-y cutoff, this polygon follows the concave silhouette.
NECK_SIDES = {
 'left': ([(.35,.438),(.369,.424),(.382,.406),(.390,.389),(.400,.369)],
          [(.578,.311),(.577,.34),(.575,.38),(.577,.40),(.602,.42),(.630,.44),(.657,.458)]),
 'mid-left': ([(.35,.438),(.374,.427),(.390,.412),(.402,.395),(.415,.369)],
              [(.604,.312),(.600,.34),(.595,.38),(.592,.40),(.609,.42),(.635,.44),(.660,.465)]),
 'front': ([(.35,.448),(.366,.435),(.380,.425),(.395,.414),(.410,.400),(.426,.378),(.432,.360)],
           [(.617,.319),(.608,.34),(.598,.36),(.592,.38),(.589,.40),(.605,.42),(.630,.44),(.665,.46)]),
 'mid-right': ([(.35,.446),(.372,.431),(.388,.420),(.404,.40),(.420,.38),(.425,.358),(.434,.337)],
               [(.622,.327),(.618,.35),(.612,.37),(.605,.39),(.603,.40),(.618,.42),(.643,.44),(.670,.46)]),
 'right': ([(.35,.454),(.376,.443),(.395,.430),(.412,.420),(.425,.40),(.436,.38),(.438,.36),(.439,.34),(.446,.315)],
           [(.646,.335),(.633,.36),(.625,.38),(.619,.40),(.635,.42),(.655,.44),(.682,.46)]),
}
JAW_RANGE={'left':(.40,.578),'mid-left':(.415,.604),'front':(.432,.617),
           'mid-right':(.434,.622),'right':(.446,.646)}
# Continuous separation between face/ear and the hair to either side.
# Starting the split above the visible neck makes the layer seam invisible.
FACE_SIDES = {
 'left': [(0.23,.36,.615),(.26,.36,.618),(.28,.361,.609),(.30,.364,.582),(.32,.371,.580),(.34,.38,.578),(.36,.392,.576),(.38,.407,.575),(.40,.427,.574),(.42,.44,.574)],
 'mid-left': [(0.23,.384,.635),(.26,.385,.636),(.28,.388,.625),(.30,.392,.606),(.32,.397,.601),(.34,.404,.599),(.36,.416,.597),(.38,.432,.593),(.40,.448,.591),(.42,.46,.588)],
 'front': [(0.23,.395,.637),(.26,.397,.640),(.28,.399,.629),(.30,.402,.618),(.32,.409,.609),(.34,.418,.602),(.36,.431,.597),(.38,.447,.592),(.40,.47,.588),(.42,.48,.585)],
 'mid-right': [(0.23,.407,.638),(.26,.394,.639),(.28,.398,.636),(.30,.422,.634),(.32,.432,.630),(.34,.438,.625),(.36,.45,.618),(.38,.47,.611),(.40,.49,.604),(.42,.52,.601)],
 'right': [(0.23,.431,.657),(.26,.42,.657),(.28,.411,.656),(.30,.422,.654),(.32,.445,.65),(.34,.452,.644),(.36,.467,.635),(.38,.49,.625),(.40,.52,.617),(.42,.55,.611)],
}


# Edge landmarks measured at full source resolution (strongest local RGB
# gradient across the real skin/hair boundary, confirmed against the image).
# Replace the approximate jaw joints, not the approved left-facing pose.
# Measurements along the *underside* of the real chin, using the local
# light-to-shadow gradient in the original illustration. Reject isolated
# gradient maxima on the neck/hair and join the observed boundary smoothly.
# This replaces the earlier manually estimated lower arc for these poses.
MEASURED_JAW = {
    'mid-left': [(.418,.360),(.425,.369),(.435,.378),(.450,.390),(.461,.395),(.473,.396),(.484,.394),(.496,.392),(.507,.388),(.519,.382),(.531,.375),(.542,.366),(.554,.359),(.565,.351),(.577,.342),(.585,.334),(.592,.326),(.595,.320),(.597,.311)],
    'front': [(.429,.360),(.435,.367),(.449,.374),(.461,.382),(.472,.390),(.483,.396),(.495,.397),(.506,.397),(.518,.396),(.529,.392),(.541,.385),(.552,.378),(.564,.368),(.575,.358),(.587,.352),(.591,.350),(.597,.340),(.603,.330),(.606,.320),(.607,.311)],
    'mid-right': [(.431,.340),(.438,.348),(.451,.359),(.464,.368),(.476,.375),(.488,.382),(.501,.388),(.513,.393),(.526,.396),(.538,.395),(.551,.392),(.564,.386),(.576,.378),(.589,.369),(.601,.354),(.605,.350),(.612,.340),(.617,.330),(.621,.320)],
    'right': [(.447,.330),(.458,.342),(.467,.348),(.480,.363),(.493,.371),(.507,.377),(.520,.381),(.533,.387),(.546,.391),(.559,.395),(.572,.396),(.586,.392),(.599,.385),(.612,.382),(.618,.379),(.622,.370),(.627,.360),(.632,.350),(.640,.340),(.645,.320)],
}
# Measured edges are reused by the full cutout and the front coverage.
# Keep the separate hair behind the cheeks and neck.
REFINED_FACE_SIDES = {
    'mid-left': [(0.23,.384,.632),(.24,.385,.633),(.25,.385,.634),(.26,.385,.632),(.27,.386,.627),(.28,.387,.619),(.29,.388,.598),(.30,.389,.598),(.31,.392,.597),(.32,.395,.594),(.33,.398,.592),(.34,.403,.589),(.35,.409,.587),(.36,.418,.586)],
    'front': [(0.23,.396,.639),(.24,.397,.638),(.25,.397,.637),(.26,.398,.633),(.27,.400,.628),(.28,.400,.609),(.29,.403,.608),(.30,.403,.608),(.31,.405,.607),(.32,.407,.606),(.33,.410,.603),(.34,.414,.597),(.35,.420,.591),(.36,.429,.589)],
    'mid-right': [(0.23,.415,.634),(.24,.413,.633),(.25,.413,.632),(.26,.414,.630),(.27,.416,.628),(.28,.420,.622),(.29,.421,.622),(.30,.421,.623),(.31,.422,.622),(.32,.424,.621),(.33,.426,.617),(.34,.431,.612),(.35,.433,.605)],
    'right': [(0.23,.446,.641),(.24,.446,.644),(.25,.446,.644),(.26,.447,.645),(.27,.448,.647),(.28,.449,.648),(.29,.444,.648),(.30,.444,.648),(.31,.445,.647),(.32,.446,.645),(.33,.447,.642),(.34,.449,.640),(.35,.450,.632),(.36,.452,.627),(.37,.452,.622),(.38,.453,.618)],
}
# Hair is only on the hair side of the measured skin boundary. The inner
# edges join the same exact jaw endpoints, with small overlaps hidden by
# the fixed body instead of dangling source-neck pixels.
REFINED_NECK_SIDES = {
    'mid-left': ([(.35,.438),(.374,.427),(.390,.412),(.408,.40),(.413,.39),(.417,.38),(.418,.360)],
                 [(.597,.311),(.596,.33),(.592,.35),(.588,.38),(.588,.40),(.609,.42),(.635,.44),(.660,.465)]),
    'front': ([(.35,.448),(.366,.435),(.380,.425),(.395,.414),(.410,.400),(.426,.378),(.429,.360)],
              [(.607,.311),(.606,.33),(.595,.35),(.592,.38),(.589,.40),(.605,.42),(.630,.44),(.665,.46)]),
    'mid-right': ([(.35,.446),(.372,.431),(.388,.420),(.404,.40),(.420,.38),(.430,.36),(.431,.340)],
                  [(.621,.320),(.618,.35),(.612,.37),(.605,.39),(.603,.40),(.618,.42),(.643,.44),(.670,.46)]),
    'right': ([(.35,.454),(.376,.443),(.395,.430),(.412,.420),(.425,.40),(.436,.38),(.443,.36),(.447,.330)],
              [(.645,.320),(.643,.34),(.633,.36),(.625,.38),(.619,.40),(.635,.42),(.655,.44),(.682,.46)]),
}

def smooth(x):
    x=np.clip(x,0,1)
    return x*x*(3-2*x)

def trace_curve(xs, points):
    # Shape-preserving cubic interpolation: no new extrema between marked
    # outline points, with smooth tangents for the rounded chin.
    x,y=map(np.asarray,zip(*points))
    h=np.diff(x); sec=np.diff(y)/h
    slopes=np.zeros_like(y)
    slopes[0]=sec[0]; slopes[-1]=sec[-1]
    for j in range(1,len(x)-1):
        if sec[j-1]*sec[j]>0:
            w1=2*h[j]+h[j-1]; w2=h[j]+2*h[j-1]
            slopes[j]=(w1+w2)/(w1/sec[j-1]+w2/sec[j])
    j=np.clip(np.searchsorted(x,xs,side='right')-1,0,len(x)-2)
    t=np.clip((xs-x[j])/h[j],0,1)
    return ((2*t**3-3*t**2+1)*y[j]+(t**3-2*t**2+t)*h[j]*slopes[j]
            +(-2*t**3+3*t**2)*y[j+1]+(t**3-t**2)*h[j]*slopes[j+1])

def head(key, points):
    path=cartoon/f'oli-art-{key}-idle.png'; im=Image.open(path).convert('RGBA')
    data=np.array(im); h,w=data.shape[:2]; xx=np.arange(w)/(w-1)
    y=np.arange(h)[:,None]/(h-1)
    jl,jr=JAW_RANGE[key]
    left_side,right_side=NECK_SIDES[key]
    if key in MEASURED_JAW:
        points=MEASURED_JAW[key]
        jl,jr=points[0][0],points[-1][0]
        left_side,right_side=REFINED_NECK_SIDES[key]
    # One continuous concave polygon. Use the original external alpha,
    # with a one-pixel antialias fringe along the traced interior edge.
    xjaw=np.linspace(jl,jr,240)
    # The underside of the actual chin lies just above the cast
    # shadow on the old neck. Do not retain that shadow as a movable
    # strip attached to the face.
    t=(xjaw-jl)/(jr-jl)
    trim=.0015 if key=='left' else 0.0
    jaw_points=list(zip(xjaw,trace_curve(xjaw,points)-trim*np.sin(np.pi*t)))
    p=[(0,0),(0,.25),(.24,.43),(.28,.447),(.32,.454)]
    # Interpolate the hair's inner edges by height: a piecewise straight
    # cut at a neck-side corner creates a conspicuous triangular notch.
    def hair_path(points, ascending):
        pts = [(v,x) for x,v in (points if ascending else points[::-1])]
        v = np.linspace(pts[0][0],pts[-1][0],128)
        q = list(zip(trace_curve(v,pts),v))
        return q if ascending else q[::-1]
    p+=hair_path(left_side,False)[:-1]+jaw_points+hair_path(right_side,True)[1:]
    p+=[(.71,.46),(.75,.40),(1,.25),(1,0)]
    mask=Image.new('L',(w*2,h*2)); d=ImageDraw.Draw(mask)
    d.polygon([(round(x*(w*2-1)),round(v*(h*2-1))) for x,v in p],fill=255)
    # A natural silhouette has subpixel coverage, not a hard staircase.
    # Feather only the new interior cut; the original outer alpha is intact.
    opacity=np.asarray(mask.filter(ImageFilter.GaussianBlur(2.5)).resize((w,h),Image.Resampling.LANCZOS)).astype(float)/255
    data[:,:,3]=np.rint(data[:,:,3]*opacity).astype(np.uint8)
    Image.fromarray(data).save(cartoon/f'oli-art-{key}-head.png',optimize=True)
    # Entire lower side hair is behind the neck; no abrupt horizontal
    # threshold or color test at the cheek. The boundary follows the
    # actual skin/ear interface and lies above the neck at its upper end.
    rows,left,right=map(np.array,zip(*REFINED_FACE_SIDES.get(key,FACE_SIDES[key])))
    l=np.interp(y[:,0],rows,left)[:,None]
    r=np.interp(y[:,0],rows,right)[:,None]
    # The jaw is the *same* authored contour in the coverage mask and
    # the cutout. Do not cut through the face with a second approximate
    # skin guide, or assign leftover old-neck pixels to the face.
    jy=np.array(jaw_points)[:,1]
    lower_edge=np.interp(xx,xjaw,jy)[None,:]
    left_joint,right_joint=jy[0],jy[-1]
    left_limit=np.where(y>=left_joint,l*0+jl-.002,l)
    right_limit=np.where(y>=right_joint,r*0+jr+.002,r)
    face=(xx[None,:]>=left_limit)&(xx[None,:]<=right_limit)
    face &= y<=lower_edge+.006
    face |= y<=.23
    labels=np.zeros((h,w,3),dtype=np.uint8)
    labels[:,:,0]=255
    labels[:,:,1]=np.asarray(Image.fromarray(np.where(face,255,0).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.25)))
    # The blue channel in these two poses stores the authored jaw y in
    # linear texture units, encoded as sRGB. Zero outside the central jaw.
    # This permits a single analytic silhouette at a subpixel in-between
    # position instead of two partially transparent source outlines.
    if key in ('front','mid-right'):
        guide=np.where((xx>=jl+.015)&(xx<=jr-.015),lower_edge[0],0.0)
        srgb=np.where(guide<=.0031308,12.92*guide,1.055*np.power(guide,1/2.4)-.055)
        labels[:,:,2]=np.rint(srgb*255).astype(np.uint8)[None,:]
    Image.fromarray(labels).save(cartoon/f'oli-art-{key}-head-layers.png',optimize=True)
    # Runtime uses these exact silhouette samples to register the chin in
    # the problematic front-to-mid-right interval.
    return list(zip(np.linspace(jl,jr,33),np.interp(np.linspace(jl,jr,33),xjaw,jy)))


def body():
    im=ImageOps.mirror(Image.open(root/'demo'/'oli-seated.png').convert('RGBA'))
    original=np.array(im); out=original.copy();h,w=out.shape[:2]
    # The upper edge follows the actual shoulder and collar. No old head
    # or upper neck appears above the collar except the extended neck below.
    points=[(0,440),(280,400),(320,368),(340,361),(360,350),(380,339),(400,319),(421,307),(428,300),(542,300),(549,292),(558,303),(575,325),(600,341),(625,345),(650,348),(680,355),(720,366),(780,399),(1023,450)]
    x=np.arange(w); y=np.arange(h)[:,None]; edge=np.interp(x,*zip(*points)); mask=smooth((y-edge[None,:])/3+.5)
    out[:,:,3]=np.rint(original[:,:,3]*mask).astype(np.uint8)
    # One uninterrupted neck, with its top cap WELL BEHIND the face.
    # The upper end is hidden by the head in all gaze views, rather than
    # trying to terminate exactly at each moving chin outline.
    rows=np.array([185,195,210,230,250,270,290,310,325])
    lefts=np.array([432,432,432,431,430,428,428,428,428])
    rights=np.array([552,552,552,552,553,554,552,550,546])
    for row in range(185,326):
        left,right=np.interp(row,rows,lefts),np.interp(row,rows,rights)
        a=(smooth((x-left)/2)*smooth((right-x)/2)*
           smooth((row-185)/6)*(1-smooth((row-296)/29)))
        sy=300+int(np.clip((row-230)/95,0,1)*18)
        u=np.clip((x-left)/max(1,right-left),0,1)
        sx=433+u*(539-433)
        lo=np.floor(sx).astype(int); hi=np.minimum(lo+1,w-1)
        frac=(sx-lo)[:,None]
        src=original[sy,lo,:3]*(1-frac)+original[sy,hi,:3]*frac
        # The neck is naturally shaded beneath the jaw. All of its light
        # and dark gradients come from the original seated neck, not from
        # the moving head or a collar image.
        src*=.90+.10*smooth((row-235)/60)
        olda=out[row,:,3]/255; oa=a+olda*(1-a)
        rgb=(src*a[:,None]+out[row,:,:3]*olda[:,None]*(1-a[:,None]))/np.maximum(oa[:,None],1e-8)
        out[row,:,:3]=np.rint(rgb).clip(0,255).astype(np.uint8)
        out[row,:,3]=np.rint(oa*255).astype(np.uint8)
    Image.fromarray(out).save(root/'demo'/'oli-seated-body.png',optimize=True)

    # True rear hair from the seated illustration, underneath the moving
    # head and the neck. Trace the hair / skin and hair / shirt boundaries
    # so the fill cannot introduce duplicate skin or a second collar.
    m=Image.new('L',(w,h)); d=ImageDraw.Draw(m)
    d.polygon([(365,240),(409,240),(420,260),(425,282),(421,300),(405,315),
               (397,336),(378,344),(359,338),(342,318),(328,286)],fill=255)
    d.polygon([(579,240),(624,240),(646,256),(657,298),(649,326),
               (630,338),(605,338),(583,327),(578,315),(570,305),(550,282),(570,260)],fill=255)
    m=np.asarray(m.filter(ImageFilter.GaussianBlur(2))).astype(float)/255
    rear=original.copy(); rear[:,:,3]=np.rint(original[:,:,3]*m).astype(np.uint8)
    # The rear hair is a single continuous dark underpainting, also
    # extending into the hidden area behind the neck. Use original hair
    # texture with softened contrast there, so no studio background
    # appears in the space between the moving face and the fixed neck.
    texture=np.asarray(Image.fromarray(original[:,:,:3]).filter(ImageFilter.GaussianBlur(2))).astype(float)
    for row in range(210,344):
        v=smooth((row-210)/20)*(1-smooth((row-319)/25))
        sy=int(np.clip(row,245,310))
        for l,r,sl,sr in [(381,475,383,405),(518,624,581,610)]:
            alpha=smooth((x-l)/12)*smooth((r-x)/12)*v
            sx=sl+np.clip((x-l)/(r-l),0,1)*(sr-sl)
            lo=np.floor(sx).astype(int); hi=np.minimum(lo+1,w-1)
            frac=(sx-lo)[:,None]
            src=(texture[sy,lo]*(1-frac)+texture[sy,hi]*frac)*.75
            # The original exterior hair wins; the softly shaded
            # extension is only visible inside, behind the neck.
            olda=rear[row,:,3]/255
            oa=olda+alpha*(1-olda)
            rgb=(rear[row,:,:3]*olda[:,None]+src*alpha[:,None]*(1-olda[:,None]))/np.maximum(oa[:,None],1e-8)
            rear[row,:,:3]=np.rint(rgb).clip(0,255).astype(np.uint8)
            rear[row,:,3]=np.rint(oa*255).astype(np.uint8)
    Image.fromarray(rear).save(root/'demo'/'oli-seated-rear-hair.png',optimize=True)


if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--body',action='store_true',help='Also regenerate the fixed seated body and rear hair.')
    args=parser.parse_args()
    guides=[head(key,points) for key,points in OUTLINES.items()]
    path=root.parents[1]/'src'/'studio'/'oli_jaw_guides.rs'
    path.write_text('// Generated by scripts/trace-oli-seated.py.\n#[allow(clippy::excessive_precision)]\nconst OLI_JAW_GUIDES: [[[f32; 2]; 33]; 5] = [\n'+
        ''.join('    [\n'+''.join(f'        [{x:.7f}, {y:.7f}],\n' for x,y in guide)+'    ],\n' for guide in guides)+'];\n')
    if args.body:
        body()

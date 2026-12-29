#!/usr/bin/env python3
"""Prepare registered, static standing body + independent inward arm art.

The original generated PNG stays unchanged. A narrow, parallel-sided neck
extension belongs only to the body, while the animated face stays in the
original five gaze textures. The inner arm is cut along a traced shoulder
and garment boundary, with complementary source-over alpha at the seam.
"""
from pathlib import Path
import numpy as np
import cv2
from PIL import Image, ImageDraw, ImageFilter

ROOT = Path(__file__).resolve().parents[1] / 'assets' / 'avatars' / 'shorts'

# Coordinates measured on 1024 x 1536 original standing artwork. Oli's body
# is mirrored to face the other host but none of his animated head art is.
SETTINGS = {
    'jati': dict(mirror=False, top=165, join=280, neck=(474,546), sample=(280,291),
                 hair=(425,585), arm=[(607,315),(625,314),(650,320),(685,338),(755,430),(775,925),(666,925),(666,910),(666,900),(667,880),(667,860),(665,840),(665,820),(663,800),(664,780),(667,760),(664,740),(660,720),(653,700),(646,680),(638,660),(630,640),(624,620),(617,600),(611,580),(608,560),(606,540),(606,520),(608,510),(618,490),(629,470),(633,450),(634,430),(635,410),(630,390),(614,370),(607,350),(602,330)]),
    'oli': dict(mirror=True, top=150, join=246, neck=(461,548), sample=(246,254),
                hair=(440,600), arm=[(365,306),(349,308),(320,324),(275,357),(220,445),(230,935),(348,935),(348,900),(342,880),(349,860),(347,840),(345,820),(346,800),(343,780),(339,760),(340,740),(344,720),(350,700),(358,680),(368,660),(374,640),(378,620),(376,600),(380,580),(381,560),(384,540),(386,520),(385,510),(382,490),(381,470),(375,450),(371,430),(363,410),(356,390),(354,370),(354,350),(357,330),(365,315)]),
}

def smooth(x):
    x=np.clip(x,0,1)
    return x*x*(3-2*x)

def grade_jati(rgb):
    v=rgb.astype(np.float32)/255
    r,g,b=np.moveaxis(v,-1,0)
    warm=smooth((r-g-.045)/.07)*smooth((g-b-.025)/.06)*smooth((g/np.maximum(r,.001)-.43)/.13)*smooth((r-.30)/.25)
    return np.round(rgb*(1-warm[...,None]*(1-np.array([.72,.79,.82])))).astype(np.uint8)

# Real stationary hair boundaries observed on the two standing sources.
# The polygons contain hair only; a narrow dark-colour check excludes
# incidental garment/skin antialias at the shoulder boundary.
HAIR_POLYGONS={
 'jati': [[(270,175),(485,175),(477,260),(469,280),(456,291),(422,300),(388,307),(367,315),(352,330),(347,350),(343,380),(341,420),(337,460),(333,491),(326,512),(280,512)],
          [(395,414),(420,422),(431,452),(439,475),(445,497),(441,531),(404,543),(398,502)],
          [(545,175),(690,175),(690,356),(664,356),(657,337),(637,321),(606,307),(574,296),(552,282)]],
 'oli': [[(350,150),(467,150),(463,224),(458,237),(446,249),(435,263),(422,277),(350,277)],
         [(548,150),(665,150),(665,289),(614,289),(589,271),(565,249),(551,237)]],
}
# Complete fixed rear hairstyle under the live face and fixed neck. This
# is intentionally narrower than the external head silhouette; it fills
# only the inside of the hair mass that an opaque neck/head normally hides.
UNDERPAINT={
 'jati': [(439,155),(558,155),(592,190),(620,248),(624,285),(583,310),(437,310),(389,284),(396,224),(414,180)],
 'oli': [(430,143),(577,143),(600,174),(618,224),(614,265),(568,291),(451,291),(398,269),(394,222),(412,175)],
}

def prepare(name, config):
    source=Image.open(ROOT/f'{name}-standing.png').convert('RGBA')
    assert source.size==(1024,1536)
    if config['mirror']:
        source=source.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    result=np.array(source)
    if name=='jati':
        result[:,:,:3]=grade_jati(result[:,:,:3])
    r,g,b=np.moveaxis(result[:,:,:3].astype(float),-1,0)
    yy,xx=np.mgrid[:1536,:1024]
    top,join=config['top'],config['join']
    left,right=config['neck']; hair_l,hair_r=config['hair']
    # The source body begins at the real standing neck below the original
    # jaw. Never keep original facial skin above that row. The fixed neck
    # extends high behind every live head pose, not to an individual jaw.
    source_rgb=result[:,:,:3].copy()
    source_alpha=result[:,:,3].astype(float)/255
    # Do not clip the true collar on Oli: its outer points can begin a
    # few pixels above the fixed central neck seam.
    result[yy<join,3]=0
    if name=='oli':
        # The actual shirt tips begin above the central neck splice.
        # Trace the authored garment rather than thresholding bright
        # pixels, which produces a jagged cream spike in the hair.
        collar_art=Image.new('L',source.size,0)
        draw=ImageDraw.Draw(collar_art)
        draw.polygon([(456,240),(461,237),(462,247),(449,247)],fill=255)
        draw.polygon([(554,225),(558,226),(565,230),(570,236),(574,246),
                      (578,251),(548,251),(549,238),(552,231)],fill=255)
        collar=np.asarray(collar_art.filter(ImageFilter.GaussianBlur(.7)),dtype=float)/255
        keep=(yy<join)&(collar>.001)
        result[keep,3]=np.round(source_alpha[keep]*collar[keep]*255).astype(np.uint8)
    # Author one neck using genuine neutral-gaze Classic neck texture.
    # This retains the real matching shading under the animated chin.
    # The lower visible portion blends into the true standing neck and
    # untouched collar; there is no flattened sample or second neck layer.
    natural=263 if name=='jati' else 235
    edges=np.array([(263,478,543),(270,477,544),(280,474,546)] if name=='jati' else [(235,460,550),(240,460,549),(246,461,548)],dtype=float)
    classic=np.array(Image.open(ROOT.parent/'cartoon'/f'{name}-art-front-idle.png').convert('RGB'))
    if name=='jati': classic=grade_jati(classic)
    ch,cw=classic.shape[:2]
    # Measured actual skin-only boundaries in the authentic front view.
    # Stay below the original chin and inside the shirt/hair margins.
    cedges=np.array([(40.3,47.5,58.4),(42,47.3,58.4),(44.0,46.6,59.0)]
                    if name=='jati' else
                    [(40.4,44.7,57.8),(42,45.4,57.6),(44.0,47.2,57.5)])
    width=right-left+9
    xcoords=np.arange(left-4,right+5,dtype=float)
    ys=np.arange(top,join,dtype=float)
    # The real source shadow begins immediately below the live jaw.
    t=np.clip((ys-(top+13))/(join-top-13),0,1)
    cy=cedges[0,0]+(cedges[-1,0]-cedges[0,0])*t
    cl=np.interp(cy,cedges[:,0],cedges[:,1]);cr=np.interp(cy,cedges[:,0],cedges[:,2])
    lo=np.interp(ys,edges[:,0],edges[:,1]);hi=np.interp(ys,edges[:,0],edges[:,2])
    u=np.clip((xcoords[None,:]-lo[:,None])/(hi-lo)[:,None],0,1)
    mapx=(cl[:,None]+(cr-cl)[:,None]*u)*cw/100
    mapy=np.broadcast_to(cy[:,None]*ch/100,mapx.shape)
    texture=cv2.remap(classic,mapx.astype(np.float32),mapy.astype(np.float32),cv2.INTER_LINEAR).astype(float)
    # Smooth RGB correction matches the real standing source at the seam.
    # Use broad low-frequency colour only, retaining the source neck's
    # two-dimensional anatomical detail and shadows.
    target=source_rgb[join,left-4:right+5,:].astype(float)
    delta=target-texture[-1]
    core=(xcoords>=left+4)&(xcoords<=right-4)
    for k in range(3):
        delta[:,k]=np.interp(xcoords,xcoords[core],delta[core,k])
    delta=cv2.GaussianBlur(delta[None,:,:],(0,0),6)[0]
    texture+=smooth((ys-top)/(join-top))[:,None,None]*delta[None,:,:]
    for yi,y in enumerate(range(top,join)):
        for xi,x in enumerate(range(left-4,right+5)):
            a=smooth((x-lo[yi]+2)/4)*smooth((hi[yi]+2-x)/4)*smooth((y-top)/5)
            if a>0.001:
                value=texture[yi,xi,:]
                if y>=natural:
                    blend=smooth((y-natural)/max(join-natural,1))
                    value=value*(1-blend)+source_rgb[y,x,:]*blend
                result[y,x,:3]=np.round(np.clip(value,0,255)).astype(np.uint8)
                result[y,x,3]=max(result[y,x,3],round(a*255))
    # Put all genuine long/lower rear hair behind the body's neck/torso.
    # The original pixels below the neck are preserved, only ownership
    # of the dark hair is moved. No cheek/neck/arm/garment pixels transfer.
    hair_region=Image.new('L',source.size,0)
    for poly in HAIR_POLYGONS[name]: ImageDraw.Draw(hair_region).polygon(poly,fill=255)
    rr,gg,bb=np.moveaxis(source_rgb.astype(float),-1,0)
    hair_colour=(rr<200)&(gg<190)&((rr-gg)<43)&((gg-bb)<40)
    arm_preview=Image.new('L',source.size,0)
    ImageDraw.Draw(arm_preview).polygon(config['arm'],fill=255)
    arm_preview=np.asarray(arm_preview.filter(ImageFilter.GaussianBlur(1.0)),dtype=float)/255
    if name=='jati':
        arm_preview=np.where(yy<520,arm_preview*((rr>82)&(gg/np.maximum(rr,1)>.45)),arm_preview)
    real_hair=(np.asarray(hair_region)>0)&hair_colour&(arm_preview<.001)
    real_hair_alpha=source_alpha*real_hair
    visible=real_hair_alpha*(yy>=join)
    lower_hair=real_hair_alpha*smooth((yy-(join-55))/30)
    total=result[:,:,3].astype(float)/255
    result[:,:,3]=np.round(np.divide(total-visible,np.maximum(1-visible,1e-8)).clip(0,1)*255).astype(np.uint8)
    # The inner rear mass is real hair texture drawn through the hidden
    # area behind the face and the fixed neck. It can never make a second
    # neck shape because all concealed pixels use actual hair RGB.
    region=Image.new('L',source.size,0)
    ImageDraw.Draw(region).polygon(UNDERPAINT[name],fill=255)
    inner=np.asarray(region.filter(ImageFilter.GaussianBlur(1.0)),dtype=float)/255
    inner*=source_alpha
    # Use continuous, texture-rich genuine side-hair patches, not a
    # nearest-pixel Voronoi fill. The central crossing is behind the
    # neck/face, and actual visible hair keeps its original pixels.
    if name=='jati':
        left_patch=(345,215,410,285); right_patch=(590,205,631,275)
    else:
        left_patch=(395,175,436,230); right_patch=(580,175,621,240)
    x0=int(np.min(xx[inner>0.001]));x1=int(np.max(xx[inner>0.001]))+1
    y0=int(np.min(yy[inner>0.001]));y1=int(np.max(yy[inner>0.001]))+1
    target=(x1-x0,y1-y0)
    def texture(bb):
        x,y,X,Y=bb
        patch=source_rgb[y:Y,x:X,:]
        # The sampled source contains real strands, including highlights;
        # the resize is limited to the hidden part of the rear hair mass.
        return cv2.resize(patch,target,interpolation=cv2.INTER_CUBIC)
    lt,rt=texture(left_patch),texture(right_patch)
    weight=smooth((np.arange(x0,x1)-(left+right)/2+12)/24)[None,:,None]
    fill_rgb=np.round(lt*(1-weight)+rt*weight).astype(np.uint8)
    rear=source_rgb.copy()
    patch=rear[y0:y1,x0:x1,:]
    fill=(inner[y0:y1,x0:x1]>0.001)&(~real_hair[y0:y1,x0:x1])
    patch[fill]=fill_rgb[fill]
    # Genuine rear hair continues behind the body at the shoulder seam.
    # Expand only a few pixels under the opaque torso/arm, preserving the
    # original outside silhouette; added RGB is borrowed from real hair.
    overlap=cv2.dilate(visible.astype(np.float32),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(9,9)))
    overlap=np.minimum(overlap*(source_alpha>.9),source_alpha)
    grow=(overlap>visible+.001)&(~real_hair)
    seeds=real_hair&(source_alpha>.90)
    _, ids=cv2.distanceTransformWithLabels((~seeds).astype(np.uint8),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
    coords=np.zeros((ids.max()+1,2),dtype=np.int32)
    sy,sx=np.nonzero(seeds);coords[ids[sy,sx]]=np.stack((sy,sx),axis=1)
    nearest=coords[ids[grow]];rear[grow]=source_rgb[nearest[:,0],nearest[:,1]]
    a=np.maximum(np.maximum(inner,lower_hair),overlap)
    rear=np.dstack((rear,np.round(a*255).astype(np.uint8)))
    rear[rear[:,:,3]==0,:3]=0
    Image.fromarray(rear).save(ROOT/f'{name}-standing-rear-hair.png')
    mask=Image.new('L',source.size,0)
    ImageDraw.Draw(mask).polygon(config['arm'],fill=255)
    m=np.asarray(mask.filter(ImageFilter.GaussianBlur(1.0)),dtype=float)/255
    # Exclude tiny hair, dress and trouser fragments outside the traced
    # anatomical boundary, especially where the hand and garment approach.
    r,g,b=np.moveaxis(result[:,:,:3].astype(float),-1,0)
    # Below the shoulder boundary the traced path is in background, so
    # the complete arm including its antialiased edge belongs to one layer.
    if name=='jati':
        skin=(r>82)&(g/np.maximum(r,1)>.45)
        m=np.where(yy<520,m*skin,m)

    total=result[:,:,3].astype(float)/255
    arm_a=total*m
    body_a=np.divide(total-arm_a,np.maximum(1-arm_a,1e-8))
    body=np.copy(result); arm=np.copy(result)
    body[:,:,3]=np.round(np.clip(body_a,0,1)*255).astype(np.uint8)
    arm[:,:,3]=np.round(np.clip(arm_a,0,1)*255).astype(np.uint8)
    for mode,img in [('body',body),('arm',arm)]:
        img[img[:,:,3]==0,:3]=0
        Image.fromarray(img).save(ROOT/f'{name}-standing-{mode}.png')
    # Visual source-layer audit on the same contrasting backdrop.
    inspected=Image.new('RGBA',(1024*4,1536),(45,95,100,255))
    inspected.alpha_composite(Image.fromarray(body),(0,0))
    inspected.alpha_composite(Image.fromarray(arm),(1024,0))
    inspected.alpha_composite(Image.fromarray(rear),(2048,0))
    inspected.alpha_composite(Image.fromarray(rear),(3072,0))
    inspected.alpha_composite(Image.fromarray(body),(3072,0))
    inspected.alpha_composite(Image.fromarray(arm),(3072,0))
    inspected.resize((2048,768)).convert('RGB').save(Path('/var/tmp')/f'shorts-{name}-layer-audit.png')

if __name__=='__main__':
    for name, config in SETTINGS.items():
        prepare(name,config)

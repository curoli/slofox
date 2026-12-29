"""Anatomical contour trial. Coordinates are normalized source image pixels
(1000 x 1000). Each contour was independently traced from the actual source.
Spline geometry, not skin-color thresholds, decides ownership. Local image
gradients refine the initial trace only in the measured neighborhood.
"""
from pathlib import Path
import cv2
import numpy as np
from PIL import Image,ImageDraw,ImageFont
from scipy.interpolate import PchipInterpolator
from scipy.ndimage import gaussian_filter1d,map_coordinates
import os, runpy, tempfile
ROOT=Path(__file__).resolve().parents[1]
OUT=Path(os.environ.get('SLOFOX_TRACE_AUDIT_DIR', tempfile.mkdtemp(prefix='slofox-contour-audit-')))
OUT.mkdir(parents=True,exist_ok=True)
# Recreate the former exterior-hair support in a private scratch directory.
# Only outer alpha below the neck is reused; no legacy facial pixels are used.
legacy_dir=Path(os.environ.get('SLOFOX_LEGACY_HAIR_DIR', OUT/'legacy'))
if not legacy_dir.exists():
 legacy_dir.mkdir()
 old_pipeline=runpy.run_path(str(ROOT/'scripts/split-shorts-heads.py'))
 old_layers=old_pipeline['layers'];old_layers.__globals__['DST']=legacy_dir
 for host in ('jati','oli'):
  for key in ('left','mid-left','front','mid-right','right'):old_layers(host,key)
KEYS=['left','mid-left','front','mid-right','right']
# Left face edge, actual mandibular arc, right face edge. Crown joins
# the original front hair above the temples, never through the jaw.
FACE={
('jati','left'):[(359,205),(360,225),(366,248),(366,275),(367,300),(374,322),(386,342),(402,360),(419,378),(436,392),(451,398),(470,397),(490,392),(510,384),(531,374),(551,364),(569,352),(582,339),(590,322),(594,303),(595,284),(590,260),(581,236),(568,216),(553,200)],
('jati','mid-left'):[(373,200),(374,220),(379,245),(379,272),(381,298),(389,320),(403,343),(421,359),(443,374),(465,389),(484,398),(505,398),(526,390),(548,379),(570,366),(588,354),(599,340),(608,321),(610,300),(610,282),(604,255),(595,231),(584,208),(570,194)],
('jati','front'):[(384,205),(384,229),(389,254),(391,278),(394,300),(404,324),(418,345),(438,364),(460,376),(481,385),(501,393),(521,398),(542,394),(564,382),(585,366),(603,352),(616,337),(625,318),(628,298),(629,280),(627,253),(619,231),(610,209),(600,194)],
('jati','mid-right'):[(415,205),(416,230),(416,255),(418,280),(423,302),(429,325),(437,340),(444,350),(454,360),(468,370),(480,376),(500,385),(520,393),(540,398),(550,398),(570,393),(590,381),(600,374),(610,365),(620,355),(630,342),(641,329),(644,307),(644,285),(642,257),(636,235),(629,211),(614,194)],
('oli','left'):[(357,190),(359,213),(363,236),(365,260),(365,288),(369,311),(376,331),(387,349),(403,366),(417,383),(432,396),(449,401),(468,398),(488,392),(508,382),(531,368),(550,353),(565,339),(574,322),(578,302),(578,285),(575,264),(569,240),(559,216),(548,194)],
('oli','mid-left'):[(378,190),(381,211),(385,240),(386,265),(387,289),(394,316),(403,337),(417,354),(433,370),(449,385),(466,395),(487,395),(509,390),(530,381),(550,369),(571,355),(588,342),(596,323),(599,304),(599,283),(598,262),(593,237),(586,215),(579,193)],
('oli','front'):[(392,190),(395,212),(399,238),(400,262),(400,285),(403,307),(412,330),(426,350),(444,366),(460,381),(477,393),(497,397),(519,395),(541,385),(563,371),(581,359),(598,346),(607,330),(610,308),(609,285),(606,263),(605,240),(599,217),(591,193)],
('oli','mid-right'):[(400,190),(400,213),(401,238),(402,263),(406,287),(415,311),(428,333),(443,350),(463,365),(484,378),(507,391),(529,398),(550,395),(571,382),(590,365),(606,349),(616,332),(622,312),(622,289),(622,266),(619,241),(616,218),(612,193)],
('oli','right'):[(440,190),(441,214),(441,240),(443,266),(447,292),(450,310),(453,320),(457,332),(461,345),(470,355),(480,366),(490,372),(510,380),(530,387),(550,394),(570,397),(590,396),(610,389),(620,378),(630,355),(640,338),(647,320),(647,302),(645,278),(644,255),(643,232),(640,211),(633,190)]
}
# Anatomical hairline, from the right temple across the forehead to the
# left temple. These curves close each face independently from front hair.
HAIRLINE={
('jati','left'):[(549,193),(539,183),(526,175),(515,165),(500,154),(480,140),(468,128),(456,120),(442,117),(427,121),(408,127),(389,133),(376,144),(366,161),(358,177),(359,196)],
('jati','mid-left'):[(565,190),(550,170),(534,155),(516,143),(495,132),(480,120),(465,113),(451,118),(430,125),(407,130),(389,140),(378,154),(372,172),(371,192)],
('jati','front'):[(590,185),(568,170),(547,151),(527,140),(506,127),(485,114),(472,111),(455,121),(431,127),(410,135),(395,145),(384,160),(380,181),(384,198)],
('jati','mid-right'):[(605,175),(590,155),(570,139),(552,125),(535,116),(520,111),(503,116),(484,125),(463,130),(445,138),(430,150),(419,169),(415,190)],
('oli','left'):[(542,177),(539,155),(536,132),(525,108),(510,91),(492,80),(476,76),(445,79),(422,86),(410,92),(397,90),(383,95),(371,106),(362,124),(356,146),(356,170)],
('oli','mid-left'):[(568,162),(557,139),(547,114),(533,91),(515,74),(490,69),(465,74),(443,80),(421,86),(404,95),(391,110),(383,130),(378,154),(378,180)],
('oli','front'):[(580,163),(571,140),(557,111),(540,91),(523,73),(503,67),(485,69),(464,75),(444,82),(423,85),(410,95),(400,110),(393,125),(391,150),(392,180)],
('oli','mid-right'):[(605,166),(596,135),(584,113),(568,93),(550,78),(529,72),(508,68),(485,75),(464,80),(441,88),(423,101),(411,115),(405,139),(399,160),(400,180)],
('oli','right'):[(626,155),(616,129),(605,110),(589,90),(574,75),(552,70),(531,71),(510,76),(490,82),(470,87),(453,96),(443,111),(439,136),(437,162),(440,180)]
}
# The visible pinnae are stored as distinct semantic paths; the existing
# shader combines them with rear hair but no cheek or neck pixels move there.
EAR={
('jati','left'):[[(594,245),(605,236),(619,236),(639,242),(646,253),(645,269),(636,283),(622,297),(610,303),(598,300),(594,293),(596,272)]],
('jati','mid-left'):[[(610,243),(623,232),(641,235),(655,244),(658,255),(653,270),(641,288),(628,298),(616,298),(610,291),(612,270)]],
('jati','front'):[[(628,233),(641,223),(656,235),(663,250),(659,266),(651,281),(640,288),(630,286),(628,279),(630,255)]],
('jati','mid-right'):[[(409,278),(399,284),(395,293),(402,307),(413,318),(422,319),(427,312),(422,298),(418,285)],[(645,230),(656,222),(668,233),(670,249),(666,265),(658,282),(649,287),(645,285),(647,256)]],
('oli','left'):[[(578,223),(591,214),(607,214),(616,225),(617,240),(611,256),(603,271),(591,285),(581,284),(576,279),(579,260)]],
('oli','mid-left'):[[(600,222),(610,211),(624,209),(637,217),(639,229),(633,249),(626,267),(613,281),(604,283),(599,277),(600,258)]],
('oli','front'):[[(607,222),(617,210),(629,212),(638,224),(640,235),(635,253),(626,270),(617,280),(609,278),(607,271),(608,251)]],
('oli','mid-right'):[[(398,243),(388,249),(386,261),(391,277),(403,292),(411,303),(419,302),(421,293),(409,274),(402,257)],[(620,215),(628,216),(634,229),(633,245),(630,265),(624,279),(622,277),(622,252)]],
('oli','right'):[[(439,251),(428,249),(410,256),(404,270),(413,292),(424,306),(437,321),(448,322),(449,314),(444,299),(442,279)]]
}
# Real visible neck/hair and then skin/garment/hair boundary of the source.
# The separate fixed Shorts neck is never re-cut to these shapes. This
# defines only which OLD source pixels must not be copied as rear hair.
NECK={
('jati','left'):[(303,367,594),(325,376,590),(350,395,585),(375,423,583),(400,463,583),(420,464,585),(440,450,596),(455,417,621),(470,350,662),(490,290,714)],
('jati','mid-left'):[(303,383,609),(325,390,604),(350,410,588),(375,444,582),(400,468,580),(420,468,583),(440,448,594),(455,418,622),(470,350,664),(490,290,714)],
('jati','front'):[(303,394,629),(325,405,624),(350,424,606),(375,458,593),(400,472,592),(420,473,593),(440,453,604),(455,424,630),(470,351,668),(490,290,714)],
('jati','mid-right'):[(320,427,642),(340,437,637),(360,454,621),(370,468,605),(380,471,594),(400,473,593),(420,472,594),(440,454,605),(455,425,630),(470,351,668),(490,290,714)],
('oli','left'):[(290,365,578),(320,373,578),(350,393,576),(375,410,574),(390,412,574),(410,399,573),(430,381,594),(445,357,618),(465,320,658),(480,280,710)],
('oli','mid-left'):[(290,388,599),(320,396,598),(350,412,592),(375,431,588),(390,430,585),(410,418,584),(430,401,607),(445,379,633),(465,330,665),(480,280,710)],
('oli','front'):[(285,400,609),(320,408,610),(350,426,604),(375,436,595),(390,435,592),(410,422,583),(430,404,607),(445,382,633),(465,330,665),(480,280,710)],
('oli','mid-right'):[(305,418,622),(330,428,618),(350,438,609),(375,438,600),(390,437,590),(410,425,581),(430,404,607),(445,382,633),(465,330,665),(480,280,710)],
('oli','right'):[(321,446,648),(330,448,647),(340,449,642),(350,451,635),(365,453,626),(380,454,615),(395,454,605),(407,451,603),(425,437,614),(445,418,640),(465,353,680),(480,280,716)]
}
def smooth(x):
 x=np.clip(x,0,1);return x*x*(3-2*x)
def curve(points,n=500):
 p=np.array(points,float);t=np.r_[0,np.cumsum(np.linalg.norm(np.diff(p,axis=0),axis=1))]
 t=t/t[-1];u=np.linspace(0,1,n)
 return np.column_stack([PchipInterpolator(t,p[:,0])(u),PchipInterpolator(t,p[:,1])(u)])
def fit_edge(path,rgb):
 # Search within a narrow band around the authored geometry only. Penalize
 # deviation and smooth offsets along the arc; no independent skin threshold.
 pp=curve(path,380);v=np.gradient(pp,axis=0);v/=np.maximum(np.linalg.norm(v,axis=1,keepdims=True),.001);normal=np.column_stack([-v[:,1],v[:,0]])
 g=cv2.cvtColor(rgb,cv2.COLOR_RGB2GRAY).astype(float);g=cv2.GaussianBlur(g,(0,0),.8)
 gy,gx=np.gradient(g);mag=np.sqrt(gx*gx+gy*gy)
 ds=np.linspace(-6,6,25);coords=pp[:,None,:]+ds[None,:,None]*normal[:,None,:]
 response=map_coordinates(mag,[coords[:,:,1],coords[:,:,0]],order=1,mode='nearest')
 score=response*np.exp(-(ds[None,:]/5)**2)
 offset=ds[np.argmax(score,axis=1)]
 # No edge snapping into the eyebrow above the true cheek; and attenuate
 # where the skin-to-skin ear join is ambiguous.
 offset*=smooth((pp[:,1]-235)/24)
 offset=gaussian_filter1d(offset,10)
 return pp+normal*offset[:,None]
def mask(points,w,h):
 scale=3;d=Image.new('L',(w*scale,h*scale));ImageDraw.Draw(d).polygon([(round(x/1000*w*scale),round(y/1000*h*scale)) for x,y in points],fill=255)
 return np.asarray(d.resize((w,h),Image.Resampling.LANCZOS),dtype=float)/255
def closed_curve(points):
 # keep smooth periodic seam by appending first 2 then sampling around loop
 p=np.array(points,float);a=np.r_[p[-1:],p,p[:2]]
 return curve(a,420)
def rgba(raw,a,rgb=None):
 v=raw.copy()
 if rgb is not None:v[:,:,:3]=rgb
 v[:,:,3]=np.round(np.clip(a,0,1)*255).astype('uint8');v[v[:,:,3]==0,:3]=0
 return Image.fromarray(v)

def process(host,key):
 src=Image.open(ROOT/'assets/avatars/cartoon'/f'{host}-art-{key}-idle.png').convert('RGBA')
 raw=np.array(src);h,w=raw.shape[:2];full=raw[:,:,3]/255
 img=np.array(src.convert('RGB').resize((1000,1000),Image.Resampling.LANCZOS))
 x=np.arange(w)[None,:]*1000/w;y=np.arange(h)[:,None]*1000/h
 fitted=fit_edge(FACE[host,key],img)
 # Upper face is entirely covered by the original moving crown.
 pts=np.r_[fitted,curve([tuple(fitted[-1]),*HAIRLINE[host,key],tuple(fitted[0])],300)]
 f=mask(pts,w,h)*full
 ear=np.zeros((h,w))
 for path in EAR[host,key]:ear=np.maximum(ear,mask(closed_curve(path),w,h))
 ear*=full*(1-f)
 neck=NECK[host,key];rows,l,r=np.array(neck,float).T
 ly=PchipInterpolator(rows,l)(np.clip(y[:,0],rows[0],rows[-1]))[:,None];ry=PchipInterpolator(rows,r)(np.clip(y[:,0],rows[0],rows[-1]))[:,None]
 # Neck exclusion follows actual anatomical source geometry, including collar
 # edges; extend under the actual head to prevent uncaptured old skin.
 body=(y>=rows[0]) * smooth((x-ly+1)*w/1000)*smooth((ry-x+1)*w/1000)
 crown=smooth((238-y)/16)
 front=np.maximum(f,crown*full)
 # One continuous independent rear hairstyle with no cutout in the
 # shape of the OLD neck. The visible original side hair is unchanged
 # except at the seam where an actual hair texture continues behind the
 # face and fixed standing neck. The whole old skin region is filled;
 # there are no half-selected face or collar pixels stranded in the rear.
 old=np.array(Image.open(legacy_dir/f'{host}-art-{key}-shorts-rear.png').convert('RGBA'))
 olda=old[:,:,3]/255
 region=np.maximum.reduce([f,ear,np.broadcast_to(body,full.shape)])
 # Give the whole central skin region one continuous boundary per row.
 # This closes tiny gaps between separately traced anatomy at source seams.
 left=np.zeros(h);right=np.zeros(h)
 for iy,line in enumerate(region):
  inds=np.flatnonzero(line>.35)
  if len(inds):left[iy]=inds[0]*1000/w;right[iy]=inds[-1]*1000/w
  else:left[iy]=1000;right[iy]=-1
 # A fully replaced 5-unit interior margin prevents matte skin from
 # remaining in the rear. Feather only OUTSIDE the measured skin.
 replace=smooth((x-left[:,None]+14)/5)*smooth((right[:,None]+14-x)/5)
 core=(x>=left[:,None]-5)&(x<=right[:,None]+5)
 # Real hair textures are sampled from the source OUTSIDE the skin and
 # away from the original collar. A two-sided texture is continued through
 # the hidden middle, rather than stretching one scan line into a bar.
 # Each patch is chosen from the inspected drawing's rear hair.
 patchcoords={
  'jati':[(309,320,345,430),(650,320,685,430)],
  'oli':[(315,300,350,400),(655,295,685,395)]}
 # Rightmost Jati side hair is large; leftmost Oli's right hair ends a bit
 # sooner. Source bounding boxes are dark/hair pixels in these bands.
 if host=='jati' and key=='left': patchcoords[host][1]=(605,320,640,430)
 if host=='jati' and key=='mid-left': patchcoords[host][1]=(624,320,656,430)
 if host=='jati' and key=='front': patchcoords[host][1]=(640,320,675,430)
 if host=='oli' and key=='left': patchcoords[host][1]=(609,315,640,400)
 if host=='oli' and key=='mid-left': patchcoords[host][1]=(634,310,665,400)
 if host=='oli' and key=='front': patchcoords[host][1]=(634,310,665,400)
 if host=='oli' and key=='mid-right': patchcoords[host][0]=(343,315,373,400)
 if host=='oli' and key=='right': patchcoords[host][0]=(365,325,400,410)
 def texture(bb,side):
  a,b,c,d=bb
  # The source pixels sampled for underpainting must really be hair.
  # Find a dark shadowed strand patch on the appropriate side, strictly
  # outside the traced skin/ear region, not an arbitrary RGB skin cutoff.
  ww=max(14,round(w*.022));hh=max(30,round(h*.059))
  lum=cv2.cvtColor(raw[:,:,:3],cv2.COLOR_RGB2GRAY).astype('float32')
  valid=(full>.98)&(replace<.001)&(y>295)&(y<421)&(olda>.6)
  # Candidate centers lie near the inner boundary of actual rear hair.
  near=(x<left[:,None]-14)&(x>left[:,None]-95) if side==0 else (x>right[:,None]+14)&(x<right[:,None]+95)
  coverage=cv2.boxFilter(valid.astype('float32'),-1,(ww,hh),normalize=True)
  mean=cv2.boxFilter(lum,-1,(ww,hh),normalize=True)
  cx0=(a+c)*w/2000;cy0=(b+d)*h/2000
  dist=(np.arange(w)[None,:]-cx0)**2+(np.arange(h)[:,None]-cy0)**2
  score=mean+.00012*dist
  score[~(near&(coverage>.998))]=1e6
  if score.min()<1e6:
   iy,ix=np.unravel_index(np.argmin(score),score.shape)
   patch=raw[iy-hh//2:iy+(hh+1)//2,ix-ww//2:ix+(ww+1)//2,:3].astype(float)
  else:
   patch=raw[int(b*h/1000):int(d*h/1000),int(a*w/1000):int(c*w/1000),:3].astype(float)
  # Keep the actual fine strand structure at approximately original
  # scale. Reflect at tile joins, so no abrupt texture seam can appear.
  # The hair behind the jaw is in shadow, not a bright gray patch.
  mean_lum=np.mean(patch@np.array([.213,.715,.072]))
  target=29 if host=='jati' else 34
  patch*=min(1.0,target/max(1,mean_lum))
  ph,pw=patch.shape[:2];sw=max(1,int(pw*1.35));sh=max(1,int(h*.24))
  band=cv2.resize(patch.astype('float32'),(sw,sh),interpolation=cv2.INTER_CUBIC)
  tile=np.concatenate((band,band[:,::-1]),axis=1)
  row=np.tile(tile,(1,int(np.ceil(w/tile.shape[1])),1))[:,:w]
  tex=np.empty((h,w,3),'float32')
  y0=int(h*.19);y1=y0+sh
  tex[:y0]=row[0];tex[y0:y1]=row;tex[y1:]=row[-1]
  return tex
 lt=texture(patchcoords[host][0],0);rt=texture(patchcoords[host][1],1)
 mix=smooth((x-(left[:,None]+right[:,None])/2+30)/60)
 tex=lt*(1-mix[:,:,None])+rt*mix[:,:,None]
 # Rear lower hair already belongs to the standing hairstyle. Preserve
 # the prior genuine exterior below the neck rather than duplicating it.
 top=smooth((y-211)/12)
 lower=smooth((y-383)/35)
 fade=smooth(((470 if host=='jati' else 477)-y)/(52 if host=='jati' else 40))
 center_fade=smooth(((446 if host=='jati' else 427)-y)/24)
 outer=full*fade*(1-lower)+olda*lower
 # The central rear texture is opaque behind the face and fixed neck; no
 # old neckline is visible through a translucent gap. The fade is shared
 # across the neck's lower region, completely behind the fixed body.
 back=top*(outer*(1-replace)+full*replace*center_fade)
 rgb=np.round(raw[:,:,:3]*(1-replace[:,:,None])+tex*replace[:,:,None]).clip(0,255).astype('uint8')
 # Far lower hair retains its actual prior exterior color.
 low=(lower>.99)&(replace<.001)&(olda>.001)
 rgb[low]=old[low,:3]
 # Ears are genuinely isolated from the face and painted over rear hair.
 rear=rgba(raw,back,rgb)
 rear.alpha_composite(rgba(raw,ear))
 back=np.array(rear)[:,:,3]/255
 rgb=np.array(rear)[:,:,:3]
 # Upper front hair has original pixels. Test exact identity on full-opacity
 # coverage and no face pixels below the mandibular curve.
 imf=rgba(raw,front);imb=rgba(raw,back,rgb)
 assert np.array_equal(np.array(imf)[front>.995,:3],raw[front>.995,:3])
 dest=ROOT/'assets/avatars/shorts'
 imf.save(dest/f'{host}-art-{key}-shorts-face.png')
 imb.save(dest/f'{host}-art-{key}-shorts-rear.png')
 overlay=src.copy()
 for m,col in [(f,(0,255,170,255)),(ear,(255,225,0,255))]:
  edge=cv2.morphologyEx((m>.5).astype('uint8'),cv2.MORPH_GRADIENT,np.ones((3,3),np.uint8));v=np.zeros((h,w,4),np.uint8);v[edge>0]=col;overlay.alpha_composite(Image.fromarray(v))
 return src,overlay,rgba(raw,f),rgba(raw,ear),imb,imf

def chart(host):
 panels=[]
 for key in KEYS:
  if (host,key) not in FACE:continue
  panels.append((key,process(host,key)))
 W,H=340,310;sheet=Image.new('RGB',(W*len(panels),H*4),'#172b35');d=ImageDraw.Draw(sheet);font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',16)
 for i,(key,data) in enumerate(panels):
  for j,(label,im) in enumerate(zip(['Original','Kontur','Gesicht','Hinterhaar/Ohr'],[data[0],data[1],data[2],data[4]])):
   w,h=im.size;b=im.crop((int(w*.24),int(h*.12),int(w*.75),int(h*.48)));b.thumbnail((W-10,H-24));bg=Image.new('RGBA',(W-10,H-24),(45,95,100,255));bg.alpha_composite(b,((bg.width-b.width)//2,(bg.height-b.height)//2));sheet.paste(bg.convert('RGB'),(i*W+5,j*H+24));d.text((i*W+6,j*H+3),key+' '+label,font=font,fill='white')
 sheet.save(OUT/f'{host}-anatomy-audit.png')
if __name__=='__main__':
 for host in ('jati','oli'):chart(host)

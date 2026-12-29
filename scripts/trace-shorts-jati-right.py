from pathlib import Path
import numpy as np
from PIL import Image,ImageDraw,ImageFont
import cv2
import os,tempfile
root=Path(__file__).resolve().parents[1]
out=Path(os.environ.get('SLOFOX_TRACE_AUDIT_DIR',tempfile.mkdtemp(prefix='slofox-jati-right-audit-')))
out.mkdir(parents=True,exist_ok=True)
src=Image.open(root/'assets/avatars/cartoon/jati-art-right-idle.png').convert('RGBA')
raw=np.array(src); h,w=raw.shape[:2]; full=raw[:,:,3]/255
# Cubic Bezier paths, authored in source pixel coordinates, traced from a
# 2x coordinate-grid inspection. No brightness cut or pointwise skin threshold.
face=[(549,359),
 (544,325,549,293,558,261),
 (565,231,574,212,590,197),
 (607,180,630,172,651,170),
 (674,167,693,159,704,151),
 (725,152,746,171,759,194),
 (773,216,781,239,784,260),
 (787,280,788,299,794,320),
 (798,335,803,347,803,365),
 (804,385,800,405,794,421),
 (789,441,777,465,766,480),
 (757,495,751,507,740,510),
 (728,515,716,517,700,514),
 (677,511,650,499,620,488),
 (598,478,579,464,565,442),
 (560,434,557,428,553,421),
 (549,405,544,393,543,381),
 (542,371,546,364,549,359)]
ear=[(541,359),
 (525,350,510,349,501,356),
 (491,365,486,375,484,385),
 (487,400,503,414,519,425),
 (532,435,545,439,552,428),
 (556,421,552,408,547,394),
 (544,381,544,369,541,359)]
# Neck/shoulders from the original, not an artificial cut through the jaw.
# The path below the shoulders is out of the inspection region; its purpose
# is to keep the separate rear head hair genuinely free of all neck skin.
body=[(548,422),
 (553,440,558,461,561,480),
 (564,502,567,530,564,550),
 (560,568,553,572,539,580),
 (518,592,487,600,464,597),
 (412,590,384,600,360,625),
 (323,673,311,770,295,876),
 (278,970,248,1056,251,1095),
 (255,1170,310,1200,365,1220),
 (460,1298,850,1320,1007,1298),
 (1008,1160,1008,1050,968,947),
 (944,878,937,779,927,688),
 (916,641,863,622,816,615),
 (778,611,742,594,728,577),
 (714,561,712,539,712,514),
 (712,478,711,423,704,407),
 (663,388,596,388,552,422)]
def bez_mask(path):
 # 4x supersampling, each segment sampled in arc order
 pts=[path[0]]
 for cx,cy,dx,dy,x,y in path[1:]:
  a=np.array(pts[-1]);b=np.array((cx,cy));c=np.array((dx,dy));d=np.array((x,y))
  for t in np.linspace(0,1,100)[1:]: pts.append(tuple((1-t)**3*a+3*(1-t)**2*t*b+3*(1-t)*t*t*c+t**3*d))
 m=Image.new('L',(w*4,h*4),0);ImageDraw.Draw(m).polygon([(round(x*4),round(y*4)) for x,y in pts],fill=255)
 return np.array(m.resize((w,h),Image.Resampling.LANCZOS))/255
F=bez_mask(face); E=bez_mask(ear)*(1-F); B=bez_mask(body)
# Correct source-visible alpha: face is above ear, both above neck/body and hair.
# A strand-neutral hidden overlap uses nearby HAIR texture, not skin.
yy,xx=np.mgrid[:h,:w]
F*=full
E*=full
B*=full
H=full*(1-np.maximum(bez_mask(body),np.maximum(bez_mask(face),bez_mask(ear))))
def rgba(a,rgb=None):
 v=raw.copy()
 if rgb is not None:v[:,:,:3]=rgb
 v[:,:,3]=np.round(np.clip(a,0,1)*255).astype('uint8');v[v[:,:,3]==0,:3]=0
 return Image.fromarray(v)
# Runtime rear head: its visible hair+ear fades only where the existing
# fixed standing hair already continues. No color classifier touches jaw.
fade=np.clip((.472-yy/(h-1))/.052,0,1);fade=fade*fade*(3-2*fade)
# Underlap near the face is filled with actual hair pixels from nearest
# opaque source hair. Restrict it to a narrow strip under the opaque face,
# not the visible neck.
seed=(H>.995)&(yy<620)&(cv2.dilate(np.maximum(F,E).astype("float32"),np.ones((13,13),np.uint8))<.01)&(cv2.dilate(B.astype("float32"),np.ones((9,9),np.uint8))<.01)
_,ids=cv2.distanceTransformWithLabels((~seed).astype('uint8'),cv2.DIST_L2,5,labelType=cv2.DIST_LABEL_PIXEL)
coords=np.zeros((ids.max()+1,2),dtype=np.int32);sy,sx=np.nonzero(seed);coords[ids[sy,sx]]=np.stack((sy,sx),axis=1)
dil=cv2.dilate(H.astype('float32'),cv2.getStructuringElement(cv2.MORPH_ELLIPSE,(9,9)))
# Underlap at hairline only, not at neck.
under=np.minimum(dil*(F>.025),full)
hair=np.maximum(H,under);rgb=raw[:,:,:3].copy()
border=(cv2.dilate(np.maximum(F,E).astype("float32"),np.ones((7,7),np.uint8))>.25)&(hair>.001)&(E<.02)
fill=(under>H+.015)|border;near=coords[ids[fill]];rgb[fill]=raw[near[:,0],near[:,1],:3]
# Retain the genuine front crown and the sweeping upper lock as a
# single foreground with the face. The overlap on the hair itself uses
# the identical source color, not synthesized edge RGB.
crown=np.clip((310-yy)/19,0,1);crown=crown*crown*(3-2*crown)
front=np.maximum(F,crown*full)
# Keep source-visible hair and the genuine ear; only fill the little
# hidden underlap where the face is fully opaque. Near the source
# hairline, avoid a second painted contour.
rear_base=H*fade
# Ear alpha source preserved; no fake padding around ear.
head_support=np.maximum(rear_base,E)
# At the same-color upper hair join, use the uncut original hair so a
# partially transparent source-over edge never makes the background visible.
upper=(yy<320)&(B<.01)&(F<.02)
head_support=np.maximum(head_support,full*upper)
rear_rgb=raw[:,:,:3].copy()
# The moving rear hair is a continuous object BEHIND the fixed
# standing neck. Do not retain a cutout in the shape of the old neck.
# Extend real side hair strands into this hidden area, with the
# left/right continuations meeting behind the opaque neck.
from scipy.interpolate import PchipInterpolator
ys=[416,430,440,450,460,470,480,490,500,510,520,530,540,550,560,570,580,590,610]
ls=[548,549,554,557,560,562,563,565,566,567,567,567,566,565,562,555,540,515,480]
rs=[710,710,710,711,711,711,712,712,712,712,713,713,714,715,717,721,730,745,785]
L=PchipInterpolator(ys,ls);R=PchipInterpolator(ys,rs)
for row in range(437,578):
 l=float(L(row));r=float(R(row))
 for col in range(max(0,int(l)-5),min(w,int(r)+6)):
  weight=np.clip(min((col-l+5)/5,(r+5-col)/5),0,1)
  weight=weight*weight*(3-2*weight)
  # Leave the actual earlobe untouched and taper the added texture
  # before shoulder/collar pixels begin.
  vertical=np.clip(min((row-437)/7,(578-row)/15),0,1);weight*=vertical*vertical*(3-2*vertical)
  left_x=int(l-7-min(max(0,col-l)*.12,12))
  right_x=int(r+7+min(max(0,r-col)*.12,12))
  t=np.clip((col-(l+r)/2+12)/24,0,1);t=t*t*(3-2*t)
  # Original left side of the actual neck gives genuinely dark hair,
  # even at the chin; don't sample from the cheek on the right above it.
  if row<515: t=0
  fresh=raw[row,left_x,:3]*(1-t)+raw[row,right_x,:3]*t
  rear_rgb[row,col]=np.round(rear_rgb[row,col]*(1-weight)+fresh*weight)
  head_support[row,col]=max(head_support[row,col],fade[row,0]*weight*full[row,col])

under=np.minimum(cv2.dilate(head_support.astype("float32"),np.ones((7,7),np.uint8))*(F>.997),full)
fill=(under>head_support+.01)&(F>.997)
near=coords[ids[fill]];rear_rgb[fill]=raw[near[:,0],near[:,1],:3]
head_support=np.maximum(head_support,under)
# The rear owns no visible face. Only its hidden matching-color
# upper hair underlap and genuine ear are included.
rear=rgba(head_support,rear_rgb)
face_img=rgba(F)
rgba(front).save(out/'jati-art-right-shorts-face.png');rear.save(out/'jati-art-right-shorts-rear.png')
rgba(E).save(out/'ear.png');rgba(H).save(out/'hair-visible.png')
# For source reference, use the actual source neck; this is a static
# reconstruction, not an assertion that the standing-neck registration matches.
# At antialiased shared seams apply complementary alpha so the source
# can be reconstructed without holes. Hidden colors from actual hair only.
base=rgba(full)
# Source-only check: skin contours indicated in a precise overlay.
contour=src.copy()
over=Image.new('RGBA',src.size,(0,0,0,0))
for m,col in [(F,(0,255,170,255)),(E,(255,220,0,255)),(B,(90,180,255,255))]:
 edge=cv2.morphologyEx((m>.5).astype('uint8'),cv2.MORPH_GRADIENT,np.ones((3,3),np.uint8))
 colim=np.zeros((h,w,4),np.uint8);colim[edge>0]=col;over.alpha_composite(Image.fromarray(colim))
contour.alpha_composite(over);contour.save(out/'trace-overlay.png')
# Compare independent foreground and ear; actual old mask versus new.
old=Image.open(root/'assets/avatars/shorts/jati-art-right-shorts-face.png').convert('RGBA')
oldrear=Image.open(root/'assets/avatars/shorts/jati-art-right-shorts-rear.png').convert('RGBA')
# Larger than original around jaw; compose both on contrast background.
font=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',23)
small=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',17)
box=(420,145,865,590)
panels=[('Original',src),('Bézier-Konturen',contour),('Bisher: Gesicht',old),('Neu: Gesicht',face_img),('Neu: Ohr',rgba(E)),('Neu: bewegliches Hinterhaar + Ohr',rear)]
canvas=Image.new('RGB',(3*475,2*505),'#10212c');d=ImageDraw.Draw(canvas)
for i,(label,im) in enumerate(panels):
 x=i%3*475+15;y=i//3*505+10
 d.text((x,y),label,font=small,fill='white')
 bg=Image.new('RGBA',(445,445),(48,102,109,255));bg.alpha_composite(im.crop(box));canvas.paste(bg.convert('RGB'),(x,y+32))
canvas.save(out/'Konturtest-Jati-Ebenen.png')
import shutil
for name in ('jati-art-right-shorts-face.png','jati-art-right-shorts-rear.png'):
 shutil.copyfile(out/name,root/'assets/avatars/shorts'/name)
print('face pixels unchanged:',np.array_equal(np.array(face_img)[F>.995,:3],raw[F>.995,:3]))
print('new contour pixels',int((F>.5).sum()),'ear pixels',int((E>.5).sum()))

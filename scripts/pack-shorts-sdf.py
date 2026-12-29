from pathlib import Path
import cv2,numpy as np
from PIL import Image
root=Path(__file__).resolve().parents[1]/'assets/avatars/shorts'
for p in sorted(root.glob('*-shorts-face.png')):
 a=np.array(Image.open(p).convert('RGBA').getchannel('A').resize((1000,1000),Image.Resampling.BILINEAR))
 # Positive inside, negative outside, 0.5 is the exact half-alpha edge.
 # Alpha channel is intentionally linear even if imported as sRGB.
 inside=(a>=128).astype('uint8')
 d=cv2.distanceTransform(inside,cv2.DIST_L2,5)-cv2.distanceTransform(1-inside,cv2.DIST_L2,5)
 # Pixel center offset: binary D=1 means half a texel from contour.
 d-=np.sign(d)*.5
 enc=np.round(np.clip(.5+d/64,0,1)*255).astype('uint8')
 buf=np.zeros((1000,1000,4),np.uint8);buf[:,:,3]=enc
 Image.fromarray(buf).save(str(p).replace('-face.png','-sdf.png'),optimize=True)

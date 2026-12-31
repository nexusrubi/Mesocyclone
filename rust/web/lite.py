# sheets.bin at half size for browsers: same layout, smaller JPEGs
import struct,io,sys
from PIL import Image
d=open(sys.argv[1],'rb').read(); n=struct.unpack('<I',d[:4])[0]; at=4; out=[d[:4]]
for _ in range(n):
    k,a,b=struct.unpack('<III',d[at:at+12]); at+=12; parts=[]
    for l in (a,b):
        x=d[at:at+l]; at+=l
        if l:
            im=Image.open(io.BytesIO(x)); im=im.resize((512,512),Image.LANCZOS); o=io.BytesIO(); im.save(o,'JPEG',quality=82); x=o.getvalue()
        parts.append(x)
    out+= [struct.pack('<III',k,len(parts[0]),len(parts[1]))]+parts
open(sys.argv[2],'wb').write(b''.join(out)); print(n,len(d)>>20,'->',sum(map(len,out))>>20,'MB')

"""Original PSD fixtures; explicit records exercise groups, ZIP prediction and pixel masks."""
from pathlib import Path
import struct,zlib
u16=lambda n:struct.pack('>H',n)
u32=lambda n:struct.pack('>I',n)
i32=lambda n:struct.pack('>i',n)
def section(b):return u32(len(b))+b
def extra(key,b):return b'8BIM'+key+section(b)+(b'\0' if len(b)%2 else b'')
def record(name,bounds=(0,0,0,0),rgba=None,folder=0,blend=b'norm',mask=None,flags=0,compression=3):
 top,left,h,w=bounds;channels=[]
 if rgba is not None:
  for ch in range(4):
   data=bytes(rgba[ch::4])
   if compression==3:
    data=b''.join(bytes([row[0]]+[(row[x]-row[x-1])%256 for x in range(1,len(row))]) for row in [data[i:i+w] for i in range(0,len(data),w)])
   payload=u16(compression)+(zlib.compress(data) if compression in (2,3) else data)
   channels.append((ch if ch<3 else -1,payload))
 m=b''
 if mask:
  mt,ml,mh,mw,values,mflags=mask
  m=i32(mt)+i32(ml)+i32(mt+mh)+i32(ml+mw)+bytes([0,mflags])+b'\0\0'
  channels.append((-2,u16(2)+zlib.compress(values)))
 label=name.encode('ascii',errors='replace')[:255];pascal=bytes([len(label)])+label;pascal+=bytes((-len(pascal))%4)
 e=section(m)+section(b'')+pascal+extra(b'luni',u32(len(name))+name.encode('utf-16-be'))
 if folder:e+=extra(b'lsct',u32(folder)+b'8BIM'+blend)
 head=i32(top)+i32(left)+i32(top+h)+i32(left+w)+u16(len(channels))
 head+=b''.join(struct.pack('>hI',i,len(b)) for i,b in channels)
 head+=b'8BIM'+blend+bytes([255,0,flags,0])+section(e)
 return head,b''.join(b for _,b in channels)
def make(maskflags=0):
 values=bytes([255]*30+[128]*30)*40
 records=[record('Studio / props',folder=1),
  record('Amber badge',(25,55,40,60),bytes([242,150,52,255])*2400,mask=(25,55,40,60,values,maskflags)),
  record('Ink details',folder=2,blend=b'pass'),
  record('Ink line',(80,25,4,100),bytes([35,59,65,255])*400,compression=2),
  record('</Ink details>',folder=3),
  record('Teal card',(35,20,65,80),bytes([62,142,138,255])*5200,compression=0),
  record('</Studio>',folder=3)]
 layer=u16(len(records))+b''.join(h for h,_ in records)+b''.join(b for _,b in records)
 if len(layer)%2:layer+=b'\0'
 mask=section(layer)+section(b'')
 header=b'8BPS'+u16(1)+b'\0'*6+u16(3)+u32(120)+u32(160)+u16(8)+u16(3)
 return header+section(b'')+section(b'')+section(mask)+u16(0)+bytes(160*120*3)
if __name__=='__main__':
 root=Path(__file__).parent
 for name,flags in [('grouped-mask-zip',0),('grouped-mask-inverse',4),('grouped-mask-disabled',2)]:
  (root/f'{name}.psd').write_bytes(make(flags))

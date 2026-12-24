"""Make one low-poly glass splinter with a luminous perimeter and dark facets."""
from pathlib import Path
import math
import json
import struct
import zlib

def bake():
    pos, normals, uv, indices = [], [], [], []
    verts=[(-.52,0,-.24),(0,-.37,.17),(.52,0,.23),(0,.34,-.1),(.24,-.08,1),(-.2,.03,-.92)]
    for i in range(8):
        a,b,c=[verts[k] for k in ((i,(i+1)%4,4) if i<4 else ((i+1)%4,i%4,5))]
        ab=[y-x for x,y in zip(a,b)]
        ac=[y-x for x,y in zip(a,c)]
        n=[ab[j-2]*ac[j-1]-ab[j-1]*ac[j-2] for j in range(3)]
        normal=[x/math.hypot(*n) for x in n]
        center=[sum(v)/3 for v in zip(a,b,c)]
        outer=[a,b,c]
        inner=[[.87*x+.13*y for x,y in zip(p,center)] for p in outer]
        for k in range(3):
            j=(k+1)%3
            indices.extend(len(pos)+h for h in (0,1,2,0,2,3))
            pos.extend([outer[k],outer[j],inner[j],inner[k]])
            normals.extend([normal]*4)
            uv.extend([(.875,.5)]*4)
        indices.extend([len(pos),len(pos)+1,len(pos)+2])
        pos.extend(inner)
        normals.extend([normal]*3)
        uv.extend([((i%3+.5)/4,.5)]*3)
    blob, views, acc = bytearray(), [], []
    for rows, size, kind in ((pos,3,"VEC3"),(normals,3,"VEC3"),(uv,2,"VEC2"),(indices,1,"SCALAR")):
        integer = size == 1
        raw = struct.pack(f"<{len(rows)}I",*rows) if integer else b"".join(
            struct.pack(f"<{size}f",*v) for v in rows)
        views.append(dict(buffer=0,byteLength=len(raw),byteOffset=len(blob),target=34963 if integer else 34962))
        blob.extend(raw)
        acc.append(dict(bufferView=len(acc),componentType=5125 if integer else 5126,count=len(rows),type=kind))
    acc[0].update(min=list(map(min,zip(*pos))),max=list(map(max,zip(*pos))))
    prim = dict(attributes=dict(POSITION=0,NORMAL=1,TEXCOORD_0=2),indices=3,material=0)
    metal = dict(baseColorFactor=[1,1,1,1],metallicFactor=.52,roughnessFactor=.32)
    doc = dict(asset=dict(version="2.0"),scene=0,scenes=[dict(nodes=[0])],nodes=[dict(mesh=0)],
               meshes=[dict(name="Splinter",primitives=[prim])],accessors=acc,bufferViews=views,
               buffers=[dict(byteLength=len(blob))],materials=[dict(pbrMetallicRoughness=metal)])
    def chunk(key,data):
        return struct.pack(">I",len(data))+key+data+struct.pack(">I",zlib.crc32(key+data))
    pixels=bytes([0,10,2,23,45,7,87,104,28,173,201,91,255])
    png=bytes.fromhex("89504e470d0a1a0a")+chunk(b'IHDR',struct.pack(">IIBBBBB",4,1,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(pixels))+chunk(b'IEND',b'')
    views.append(dict(buffer=0,byteOffset=len(blob),byteLength=len(png)))
    blob.extend(png+bytes(-len(png)%4))
    doc["buffers"][0]["byteLength"]=len(blob)
    doc.update(images=[dict(bufferView=4,mimeType="image/png")],textures=[dict(source=0)])
    metal["baseColorTexture"]=dict(index=0)
    header = json.dumps(doc,separators=(",",":")).encode()
    header += b" "*(-len(header)%4)
    data = (struct.pack("<4sIII4s",b"glTF",2,28+len(header)+len(blob),len(header),b"JSON")
            + header + struct.pack("<I4s",len(blob),b"BIN"+bytes(1)) + blob)

    return data

if __name__ == "__main__":
    (Path(__file__).resolve().parents[2]/"assets/models/null_animals/shard.glb").write_bytes(bake())

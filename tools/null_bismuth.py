"""Bake six stepped hopper faces. U is growth phase, V is exposed edge weight."""
import hashlib
import json
from pathlib import Path
import struct
import uuid

ROOT = Path(__file__).resolve().parents[1] / "assets"
MODEL = "models/null/Bismuth.glb"
SHADER = "materials/null-bismuth.material.json"
MIST = "6fc8e29f-6896-5c7d-a58f-d5f5bc938440"


def uid(key):
    return str(uuid.uuid5(uuid.NAMESPACE_URL, "shader-magician/null/" + key))


def bake():
    pos, normals, uv, indices = [], [], [], []
    # Each hollow face descends in five terraces. Keep the corners sharp
    # and share the outer edges with the four adjoining faces.
    # Smaller corner growths expose only their three outward faces.
    groups = [((0.,0.,0.),1.,5), ((.39,.29,.37),.57,3), ((-.38,-.34,-.32),.47,3)]
    for order,(center,scale,steps) in enumerate(groups):
        width = .40 / steps
        depth = .35 / steps
        for axis in range(3):
            for sign in ([-1, 1] if order == 0 else [1 if center[(2+axis)%3] > 0 else -1]):
                def xyz(x, y, z):
                    point = (x, y*sign, z*sign)
                    return point[-axis:] + point[:-axis]

                def corners(width, height):
                    return [tuple(c+scale*d for c,d in zip(center,xyz(width*x, width*y, height))) for x, y in
                            [(-1,-1), (1,-1), (1,1), (-1,1)]]

                for step in range(steps):
                    r = .5 - width*step
                    h = .5 - depth*step
                    rim = corners(r, h)
                    shelf = corners(r-width, h)
                    wall = corners(r-width, h-depth)
                    for k in range(4):
                        n = (k+1) % 4
                        phase = order*.25 + step*.119 + axis*.18 + sign*.077 + k*.035
                        for a,b,normal,high,low in [
                            (rim,shelf,xyz(0,0,1),1.,.42),
                            (shelf,wall,[xyz(0,1,0),xyz(-1,0,0),xyz(0,-1,0),xyz(1,0,0)][k],.21,.01)
                        ]:
                            idx = len(pos)
                            pos.extend([a[k], a[n], b[n], b[k]])
                            normals.extend([normal]*4)
                            uv.extend([(phase,high),(phase+.035,high),(phase+.035,low),(phase,low)])
                            indices.extend(idx+i for i in (0,1,2,0,2,3))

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
               meshes=[dict(name="Bismuth",primitives=[prim])],accessors=acc,bufferViews=views,
               buffers=[dict(byteLength=len(blob))],materials=[dict(pbrMetallicRoughness=metal)])
    header = json.dumps(doc,separators=(",",":")).encode()
    header += b" "*(-len(header)%4)
    data = (struct.pack("<4sIII4s",b"glTF",2,28+len(header)+len(blob),len(header),b"JSON")
            + header + struct.pack("<I4s",len(blob),b"BIN"+bytes(1)) + blob)
    digest = hashlib.sha256(b"engine-mesh-geometry-v1"+struct.pack("<QQ",1,len(pos)))
    for p,t,n in zip(pos,uv,normals):
        digest.update(struct.pack("<8f",*p,*t,*n))
    digest.update(struct.pack("<Q",len(indices))+raw)
    return data,digest.hexdigest()


if __name__ == "__main__":
    # Keep the original prototype reproducible without reinstalling its armor.
    if bake()[0] != (ROOT/MODEL).read_bytes():
        raise SystemExit("Archived Bismuth model differs from its procedural source")

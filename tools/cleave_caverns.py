"""Split the existing Hollow Geode into independently posing mineral layers.

Run python -B tools/cleave_caverns.py --install after the Blender bake.
The existing metre pivots, mesh names and scene IDs stay intact. The source
terrain and encounter positions are controlled by cavern_course.py.
"""
import ast
from hashlib import sha256
import json
from math import sin, cos, pi, ceil
from pathlib import Path
import struct
import sys

from art_pass import Mesh

ROOT = Path("assets/models/caverns")
STAGE = Path("target/grain-chase")
STAGE.mkdir(exist_ok=True, parents=True)
INSTALL = "--install" in sys.argv
ROUTE = {}
for statement in ast.parse(Path("tools/cavern_course.py").read_text()).body:
    if isinstance(statement, ast.Assign) and statement.targets[0].id in ("WALLS", "SPANS", "DROP"):
        ROUTE[statement.targets[0].id] = ast.literal_eval(statement.value)
records = {}


class Geode(Mesh):
    def __init__(self, name):
        self.path = ROOT / (name + ".glb")
        data = self.path.read_bytes()
        n = struct.unpack_from("<I", data, 12)[0]
        self.doc = json.loads(data[20:20+n])
        assert not self.doc.get("images")
        self.tris = []
        self.materials = {}
        self.layout = []

    def finish(self):
        raw, count, geometry, triangles = self.encode()
        dest = self.path if INSTALL else STAGE / self.path.name
        if not dest.exists() or raw != dest.read_bytes():
            dest.write_bytes(raw)
        records[self.path.name] = dict(geometry_sha256=geometry, primitives=count,
                                       bytes=len(raw), fingerprint=sha256(raw).hexdigest())
        assert triangles < 18000
        return count


def mineral(m, start, width, violet, y, z, side):
    """One keyed half of a fault or a matching tile of the floor."""
    colors = ([(.079,.028,.22), (.215,.048,.48), (.44,.115,.69),
               (.69,.36,.95), (.98,.78,1.)] if violet else
              [(.013,.059,.19), (.018,.188,.44), (.029,.41,.67),
               (.19,.72,.93), (.61,.97,1.)])
    prefix = str(len(m.materials))
    ink, shade, body, glint, edge = [
        m.mat(prefix + label, rgb, emission)
        for label, rgb, emission in zip((" heart"," shadow"," quartz"," bevel"," line"),
                                        colors, (.06,.08,.17,.24,.62))]
    # Coordinates measure depth from the cleavage plane. Both wall halves
    # share the cut, including a raised lip where the crystal cleaves.
    def point(u, v, w):
        seam = (.29*(u-.5) + .11*sin(u*2*pi)) if side else 0.
        return (start+u*width, y+seam+(v if side>0 else -v), z+w)
    height = 1.94 if side else .94
    def layer(u, v, w):
        return point(u, v*height, w)
    # A cut stratum over several columns of unequal thickness, with a
    # dark counterface behind. Shoulder ends are chipped, never saw teeth.
    front = [(0.,.01),(.17,.115),(.50,.056),(.82,.134),(1.,.018)]
    ledge = []
    for i,(u,d) in enumerate(front):
        s = sin((start+u*width)*4.11)
        tip = (1. if side<0 else .89+.11*s) if side else .78+.21*s
        ledge.append([layer(u,.009,-1.94 if side else -2.7),
                      layer(u,.009,-.055),
                      layer(u,.055,d),
                      layer(u,.18+.034*s,d+.028),
                      layer(u,.45+.11*s,d-.035),
                      layer(u,.69+.12*s,d-.11),
                      layer(.07+.86*u,tip,-.22),
                      layer(.07+.86*u,tip,-1.72)])
    for i,(a,b) in enumerate(zip(ledge,ledge[1:])):
        for j,mat in enumerate([body,edge,glint,body,shade,ink,shade,ink]):
            k=(j+1)%8
            order=[a[j],b[j],b[k],a[k]]
            if side<=0:
                order.reverse()
            m.face(mat, *order[:3])
            m.face((shade if j==3 and i%2 else body if j==4 and i%2 else mat),
                   order[0],order[2],order[3])
    for cap in (ledge[0],ledge[-1]):
        for j,a in enumerate(cap):
            m.face(shade if j%2 else ink, a, cap[(j+1)%8], layer((a[0]-start)/width,.35,-.73))
    # Mineral inclusions nestled in the dark lower layer. Flat at the
    # growing end, six-sided in cross section with a tilted crown.
    for i in range(5):
        u = .12+i*.18
        seed = 27.*u+1.32*start
        root = .68+.13*sin(seed)
        run = .21+.12*cos(seed*3.)
        drift = .09*sin(seed)
        for j in range(6):
            def vertex(k,h):
                a = (k+.15)*pi/3.
                return layer(u+drift*h+(.082-.023*h)*cos(a),root-h*run,-.046+.09*sin(a))
            m.face(body if j%3 else shade, vertex(j,0),vertex(j+1,0),vertex(j+1,1),vertex(j,1))
            m.face(glint if j%2 else body,vertex(j,1),vertex(j+1,1),layer(u+drift,root-run-.105,.046))
    def line(a,b):
        m.tube(edge,layer(*a,.204),layer(*b,.204),.031,.031,5)
    # Two parallel cuts or an enclosed diamond. Preserve the same sign on
    # the upper and lower wall, useful even without colour or particles.
    if violet:
        q=[(.5,.175), (.717,.36), (.5,.545), (.283,.36), (.5,.175)]
        for a,b in zip(q,q[1:]):
            line(a,b)
        m.gem(glint, layer(.5,.36,.191), (.061,.082,.041))
    else:
        for u in (.32,.49):
            line((u,.456),(u+.19,.213))
    assert len(m.materials)==int(prefix)+5


def cleave():
    chunks = {i:Geode("prism"+str(i)) for i in range(23) if i!=8}
    drop = Geode("drop")
    def plates(m,x,a,b,v,h,z,i,wall):
        count=1 if wall else ceil((b-a)/1.72)
        width=(b-a)/count
        for n in range(count):
            for side in ((-1,1) if wall else (0,)):
                mineral(m,a+width*n-x,width,v,h,z,side)
        m.layout.append((i, count))
    for i,(x,v) in enumerate(ROUTE['WALLS']):
        # Chunk 8 was merged out of the scene. x=95 belongs to 7.
        chunk = x//12
        plates(chunks[chunk],chunk*12+6,x,x+(1.11 if v else 1.2),v,1.91,-.63,i,True)
    for i,(a,b,v) in enumerate(ROUTE['SPANS']):
        for k in range(a//12,(b-1)//12+1):
            start,end=max(a,k*12),min(b,k*12+12)
            if end-start<1: continue
            plates(chunks[k],k*12+6,start,end,v,0.,1.29,i+15,False)
    end=ROUTE["DROP"]
    plates(drop,end+4,end,end+8,False,-.2,-1.05,31,False)
    plates(drop,end+4,end-2,end+12,True,-4.,1.29,32,False)
    for m in [*chunks.values(),drop]:
        assert m.layout, m.path
        assert m.finish()==sum(10 if i<15 else n*5 for i,n in m.layout)
        print(m.path.stem,m.layout)


def read(b):
    n=struct.unpack_from("<I",b,12)[0]
    d=json.loads(b[20:20+n])

    def row(i,fmt):
        a=d["accessors"][i]
        v=d["bufferViews"][a["bufferView"]]
        offset=28+n+v.get("byteOffset",0)
        return [struct.unpack_from(fmt,b,offset+k*struct.calcsize(fmt)) for k in range(a["count"])]

    for p in d["meshes"][0]["primitives"]:
        points=row(p["attributes"]["POSITION"],"<3f")
        ix=[a for a, in row(p["indices"],"<I")]
        yield d["materials"][p["material"]], [[points[j] for j in ix[i:i+3]] for i in range(0,len(ix),3)]


def connected(tris):
    sets={}
    for triangle in tris:
        piece=set(triangle)
        for v in triangle:
            piece.update(sets.get(v,set()))
        for v in piece:
            sets[v]=piece
    out={}
    for triangle in tris:
        out.setdefault(id(sets[triangle[0]]),[]).append(triangle)
    return list(out.values())


def articulate(key):
    # Repartition complete authored shells. No cut faces or new silhouettes.
    m=Geode(key)
    original=m.path.read_bytes()
    for mat,tris in read(original):
        name=mat["name"]
        if name[0].isdigit():
            # Already split. Reuse the identical material and shell order.
            m.materials[name]=mat
            for t in tris: m.face(name,*t)
            continue
        for i,batch in enumerate(connected(tris)):
            group=0
            if key=="giant":
                if name=="CC.Obsidian":
                    if 87<=i<=133: group=1
                    if 135<=i<=181: group=2
                    if i==134: group=3
                if name=="CC.Chitin" and 78<=i<=85:
                    group=1 if i<82 else 2
            elif name=="CC.Chitin" and 5<=i<=18:
                group=1 if i<12 else 2
            elif name=="CC.Obsidian" and 56<=i:
                group=1 if i<59 else 2
            slot=str(group)+name
            m.materials[slot]=dict(mat,name=slot)
            for t in batch: m.face(slot,*t)
    m.tris.sort(key=lambda tri:tri[0][0])
    # Five body materials, two shell materials, left and right cuffs.
    print(key,list(dict.fromkeys(t[0] for t in m.tris)))
    assert m.finish()==(12 if key=="giant" else 11)


if __name__=="__main__":
    cleave()
    articulate("giant")
    articulate("climber")
    (STAGE/"geode.json").write_text(json.dumps(records,indent=2))

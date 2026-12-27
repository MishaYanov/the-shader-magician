"""Rework small, flat-shaded game models without changing their scene bindings.

Run from game root with python -B tools/art_pass.py to stage, then --install.
The original GLBs stay in authoring/art-pass/originals for repeatable rebakes.
"""
import argparse
from collections import defaultdict
from functools import cache
from hashlib import sha256
import json
from math import cos, sin, tau, hypot, isfinite
from pathlib import Path
import struct

from null_cloud import imported_normal

ASSETS = Path('assets')
SOURCE = Path('authoring/art-pass/originals')
STAGE = Path('target/enchanted/bake')


@cache
def source_hashes():
    return json.loads((SOURCE.parent/'sources.json').read_bytes())


def cross(a,b):
    return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])


def sub(a,b):
    return tuple(x-y for x,y in zip(a,b))


def unit(v):
    d=hypot(*v)
    return tuple(x/d for x in v)


def circle(p,n,r,count):
    n=unit(n)
    u=unit(cross(n,(0,1,0) if abs(n[1]) < .9 else (0,0,1)))
    v=cross(n,u)
    return [tuple(p[j]+r*(cos(tau*i/count)*u[j]+sin(tau*i/count)*v[j]) for j in range(3))
            for i in range(count)]


class Mesh:
    def __init__(self,filename):
        self.name=filename
        self.path=Path('models')/(filename+'.glb')
        source=SOURCE/self.path
        data=(source if source.exists() else ASSETS/self.path).read_bytes()
        # Never build a second layer of trim on a previously installed model.
        if sha256(data).hexdigest() != source_hashes()[self.path.as_posix()]:
            raise ValueError(f'Restore the original model to {source} before rebaking')
        size=struct.unpack_from('<I',data,12)[0]
        g=json.loads(data[20:20+size])
        assert len(g['meshes'])==1 and len(g['nodes'])==1 and not g.get('images') and not g.get('skins'),filename
        self.doc=g
        self.tris=[]
        self.materials={}
        def read(index):
            a=g['accessors'][index]
            v=g['bufferViews'][a['bufferView']]
            fmt='<'+{5121:'B',5123:'H',5125:'I',5126:'3f'}[a['componentType']]
            start=28+size+v.get('byteOffset',0)+a.get('byteOffset',0)
            step=v.get('byteStride',struct.calcsize(fmt))
            return [struct.unpack_from(fmt,data,start+i*step) for i in range(a['count'])]
        for prim in g['meshes'][0]['primitives']:
            assert prim.get('mode',4)==4
            m=g['materials'][prim['material']]
            name=m.get('name',str(prim['material']))
            if name in self.materials and self.materials[name]!=m:
                name+=' '+str(prim['material'])
            self.materials[name]=m
            points=read(prim['attributes']['POSITION'])
            indices=[a for a, in read(prim['indices'])]
            for j in range(0,len(indices),3):
                self.tris.append((name, *(points[i] for i in indices[j:j+3])))
        dims=list(zip(*(v for _,*t in self.tris for v in t)))
        self.lo=tuple(map(min,dims))
        self.hi=tuple(map(max,dims))
        self.original=len(self.tris)

    def mat(self,name,color,glow=0.):
        self.materials[name]=dict(name=name,doubleSided=True,
            pbrMetallicRoughness=dict(baseColorFactor=[*color,1.],roughnessFactor=.64,metallicFactor=0.),
            emissiveFactor=[min(1.,v*glow) for v in color])
        return name

    def face(self,mat,*points):
        for j in range(1,len(points)-1):
            self.tris.append((mat,tuple(points[0]),tuple(points[j]),tuple(points[j+1])))

    def tube(self,mat,start,end,radius,tip_radius,sides=8):
        axis=sub(end,start)
        if hypot(*axis)<1e-8:
            return
        a=circle(start,axis,radius,sides)
        b=circle(end,axis,tip_radius,sides)
        for i in range(sides):
            self.face(mat,a[i-1],a[i],b[i],b[i-1])
        self.face(mat,*reversed(a))
        self.face(mat,*b)

    def gem(self,mat,center,radii,sides=7):
        x,y,z=center
        rx,ry,rz=radii
        pts=[(x+rx*cos(tau*i/sides),y,z+rz*sin(tau*i/sides)) for i in range(sides)]
        for i in range(sides):
            self.face(mat,pts[i],pts[i-1],(x,y+ry,z))
            self.face(mat,pts[i-1],pts[i],(x,y-ry,z))

    def ring(self,mat,center,normal,radius,width,sides=32):
        a=circle(center,normal,radius,sides)
        b=circle(center,normal,radius-width,sides)
        for i in range(sides):
            self.face(mat,a[i-1],a[i],b[i],b[i-1])

    def encode(self):
        # These meshes use flat material colors. Bake normals from the final facets.
        groups=defaultdict(list)
        for m,a,b,c in self.tris:
            n=cross(sub(b,a),sub(c,a))
            if hypot(*n)<1e-12:
                continue
            groups[m].extend((*v,*unit(n)) for v in [a,b,c])
        g=self.doc
        g['accessors']=[]
        g['bufferViews']=[]
        g['materials']=[]
        prims=g['meshes'][0]['primitives']=[]
        buf=bytearray()
        def acc(rows,kind):
            start=len(buf)
            fmt={'VEC3':'<3f','VEC2':'<2f','SCALAR':'<I'}[kind]
            for row in rows:
                assert all(isfinite(x) for x in row)
                buf.extend(struct.pack(fmt,*row))
            i=len(g['accessors'])
            a=dict(bufferView=i,componentType=5125 if kind=='SCALAR' else 5126,count=len(rows),type=kind)
            if kind=='VEC3':
                a.update(min=list(map(min,zip(*rows))),max=list(map(max,zip(*rows))))
            g['bufferViews'].append(dict(buffer=0,byteOffset=start,byteLength=len(buf)-start,target=34963 if kind=='SCALAR' else 34962))
            g['accessors'].append(a)
            return i
        geom=sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(groups)))
        for m,vertices in groups.items():
            uniq={}
            ix=[uniq.setdefault(v,len(uniq)) for v in vertices]
            geom.update(struct.pack('<Q',len(uniq)))
            for v in uniq:
                geom.update(struct.pack('<8f',*v[:3],0.,0.,*imported_normal(v[3:])))
            geom.update(struct.pack('<Q',len(ix))+struct.pack(f'<{len(ix)}I',*ix))
            attrs=dict(POSITION=acc([v[:3] for v in uniq],'VEC3'),
                       NORMAL=acc([v[3:] for v in uniq],'VEC3'),
                       TEXCOORD_0=acc([(0.,0.)]*len(uniq),'VEC2'))
            prims.append(dict(material=len(prims),attributes=attrs,indices=acc([(v,) for v in ix],'SCALAR')))
            g['materials'].append(self.materials[m])
        g['buffers']=[dict(byteLength=len(buf))]
        h=json.dumps(g,separators=(',',':'),allow_nan=False).encode()
        h+=b' '*(-len(h)%4)
        raw=struct.pack('<4sIII4s',b'glTF',2,28+len(h)+len(buf),len(h),b'JSON')+h+struct.pack('<I4s',len(buf),b'BIN\0')+buf
        return raw,len(prims),geom.hexdigest(),sum(map(len,groups.values()))//3

def main():
    import art_talismans, art_woodcraft, art_reliquary, art_embercraft
    parser=argparse.ArgumentParser()
    parser.add_argument('--install',action='store_true')
    args=parser.parse_args()
    catalog=ASSETS/'asset-catalog.json'
    original=catalog.read_text(encoding='utf8')
    records={r['path']:r for r in json.loads(original)['assets']}
    meshes={}
    def art(name):
        if name not in meshes:
            meshes[name]=Mesh(name)
        return meshes[name]
    for module in (art_talismans, art_woodcraft, art_reliquary, art_embercraft):
        module.build(art)
    def block(r):
        return json.dumps(r,indent=2,ensure_ascii=False).replace('\n','\n    ')
    text=original
    changes=[]
    for name,m in meshes.items():
        raw,count,geometry,triangles=m.encode()
        target=ASSETS/m.path
        staged=STAGE/m.path
        staged.parent.mkdir(exist_ok=True,parents=True)
        staged.write_bytes(raw)
        r=records[m.path.as_posix()]
        assert sha256(target.read_bytes()).hexdigest()==r['fingerprint'],name
        fingerprint=sha256(raw).hexdigest()
        print(f'{name}: {m.original} -> {triangles} triangles ({count} materials)')
        if r['fingerprint']==fingerprint:
            continue
        changes.append(m.path)
        before=block(r)
        r.update(fingerprint=fingerprint,bytes=len(raw),revision=r['revision']+1)
        r['meshes'][0]['primitives']=count
        r['meshes'][0]['identity']['geometry_sha256']=geometry
        assert before in text,name
        text=text.replace(before,block(r))
    print(len(changes),'changed of',len(meshes))
    if args.install and changes:
        assert catalog.read_text(encoding='utf8')==original
        for path in changes:
            source=SOURCE/path
            source.parent.mkdir(exist_ok=True,parents=True)
            if not source.exists():
                source.write_bytes((ASSETS/path).read_bytes())
            (ASSETS/path).write_bytes((STAGE/path).read_bytes())
        catalog.write_text(text,encoding='utf8',newline='\n')


if __name__=='__main__':
    main()

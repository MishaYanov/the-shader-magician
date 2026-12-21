"""Convert the original winding trail once, preserving original props and puzzle sizes.
Supply a reference directory containing the original TrailFit.glb, forest_map.rs
and colorless-valley.json. Follow with bake_forest.py and merge catalog.json.
"""
from pathlib import Path
from math import hypot
import sys, json, struct, ast
from hashlib import sha256
from null_cloud import imported_normal

src=Path(sys.argv[1])
scene=json.loads((src/'colorless-valley.json').read_bytes())
es=scene['entities']
road=ast.literal_eval((src/'forest_map.rs').read_text().split('= &')[1].split(';')[0])
assert len(road)==170, "Expected the original half-metre trail samples"

def interpolate(v,pairs):
    for (u,a),(w,b) in zip(pairs,pairs[1:]):
        if v<=w:return a+(v-u)*(b-a)/(w-u)
    return b+v-w

def bend(z):
    # Keep flat landings and the sanctuary rigid at their original widths.
    return interpolate(z,[(17,17),(50.5,34.5),(53.5,37.5),(80.5,50.5),(83,53),(101.5,63.5)])
def center(z):
    k=min(169,max(0,(z-17)*2))
    i=min(168,int(k))
    return [a+(b-a)*(k-i) for a,b in zip(road[i],road[i+1])]
def warp(x,y,z):
    cx,cy,w=center(z)
    return (x-cx*5/11,y+interpolate(cy,[(2.2,0),(11,-4),(20,-8),(29.995,-12)]),bend(z))
print('road meters',*[sum(hypot(x-a,z-b) for (x,_,z),(a,_,b) in zip(points,points[1:])) for points in [[fn(x,y,17+i*.5) for i,(x,y,w) in enumerate(road)] for fn in (lambda *p:p,warp)]])
for e in es:
    if e.get('parent'):continue
    tr=e['transform']
    n=e['name']
    x,y,z=tr['position']
    if n in ('Time 1','Sanctuary 1','Terrace','Wake at sanctuary','Magician eye'):
        tr['position']=[x,y-12,z-38]
    elif n=='Beam':tr['position']=[5,-4,-16]
    elif n=='Crossing' or n.startswith('Amber pool') and z>50:tr['position']=[x-5,y-8,z-30]
    elif n.startswith('Wood') and z>=17:
        a,h,w=center(z)
        # Pull tall trunks and boulders away from the inside of tighter bends.
        if n.startswith(('WoodSMTree','WoodSMPine','WoodSMBoul','WoodSMFALL','WoodSMRock')):
            side=1 if x>a else -1
            x=a+side*max(abs(x-a),w+(.85 if 'Tree' in n or 'Pine' in n else 1.25))
        tr['position']=warp(x,y,z)
# Preserve grass shoulders and eliminate the painted stripes across packed earth.
raw=(src/'TrailFit.glb').read_bytes()
end=20+struct.unpack_from('<I',raw,12)[0]
doc=json.loads(raw[20:end]);buf=bytearray(raw[end+8:])
prims=doc['meshes'][0]['primitives']
digest=sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(prims)))
def data(i):
    a=doc['accessors'][i];v=doc['bufferViews'][a['bufferView']]
    f='<'+{5126:'f',5125:'I',5123:'H',5121:'B'}[a['componentType']]
    n={'VEC3':3,'VEC2':2,'SCALAR':1}[a['type']]
    fmt='<'+f[-1]*n
    return fmt,v.get('byteOffset',0)+a.get('byteOffset',0),a['count']
def read(i):
    f,o,n=data(i)
    return list(struct.iter_unpack(f,buf[o:o+n*struct.calcsize(f)]))
def write(i,values):
    f,o,n=data(i)
    for j,p in enumerate(values):struct.pack_into(f,buf,o+j*struct.calcsize(f),*p)
    a=doc['accessors'][i]
    if 'min' in a:a.update(min=list(map(min,zip(*values))),max=list(map(max,zip(*values))))
for part in prims:
    attrs=part['attributes']
    pi=attrs['POSITION'];ui=attrs['TEXCOORD_0']
    pts=[warp(*p) for p in read(pi)]
    write(pi,pts);pts=read(pi)
    dirt=part['material']>=4
    repeat=1.85 if dirt else 2.35
    write(ui,[(x/repeat,z/repeat) for x,y,z in pts])
    mat=doc['materials'][part['material']]['pbrMetallicRoughness']
    if dirt:mat['baseColorFactor']=[.42,.30,.18,1.]
    digest.update(struct.pack('<Q',len(pts)))
    for p,t,n in zip(pts,read(ui),read(attrs['NORMAL'])):
        digest.update(struct.pack('<8f',*p,*t,*imported_normal(n)))
    ix=read(part['indices'])
    digest.update(struct.pack('<Q',len(ix))+struct.pack('<%dI'%len(ix),*(i for i, in ix)))
h=json.dumps(doc,separators=(',',':')).encode()
h+=b' '*(-len(h)%4)
raw=struct.pack('<4sIII4s',b'glTF',2,28+len(h)+len(buf),len(h),b'JSON')+h+struct.pack('<I4s',len(buf),b'BIN\0')+buf
path='models/forestwalk/TrailFit.glb'
rec=next(a for a in json.loads(Path('assets/asset-catalog.json').read_bytes())['assets'] if a['path']==path)
rec.update(bytes=len(raw),revision=rec['revision']+1,fingerprint=sha256(raw).hexdigest())
rec['meshes'][0]['identity']['geometry_sha256']=digest.hexdigest()
(src/'catalog.json').write_text(json.dumps([rec]))
Path('assets',path).write_bytes(raw)
Path('assets/scenes/colorless-valley.json').write_text(json.dumps(scene,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')

"""Run from the game root in Blender with the approved Hollow Mountains.blend open.
Generate the script map, meshes and scene. Stage project-level records for merge.
"""
import bpy
import sys
from pathlib import Path
from collections import defaultdict
from mathutils import Vector
sys.path.insert(0,str(Path.cwd()/'tools'))
from hashlib import sha256
from math import cos, sin, tau, dist, atan2, hypot
from copy import deepcopy
from uuid import uuid5, UUID
import random, struct, re, json
from null_cloud import imported_normal, MIST

root=Path('assets')
stage=Path('target/mountains/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/hollow-mountains').mkdir(exist_ok=True)
sc=json.loads((root/'scenes/colorless-valley.json').read_bytes())
catalog={a['path']:a for a in json.loads((root/'asset-catalog.json').read_bytes())['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
sc['organization']['folders']=sc['organization']['folders'][:7]
assets=[]
objects=[]
rng=random.Random(54)
ns=UUID('35b6c41b-38cb-4889-90e8-6da264305faa')

def uid(name):
    return str(uuid5(ns,name))

def add(e,folder='world'):
    entities.append(e)
    if 'parent' not in e:
        groups[e['key']]=folder
    return e

for key,e in old.items():
    if key in (camera,'walker','stride','stride-plane','interact-prompt') or e.get('parent')==camera:
        add(e,'player')
for i in range(4):
    e=add(old[f'chroma-glint-{i}'],'player')
    e['transform']['position']=[0,-120,0]
for key in (camera,'walker'):
    old[key]['transform']['position']=[0.,1.695,56.2]
cam=old[camera]
cam['name']='Sculptor Cave entrance'
cam['transform']['rotation'][0]=-.085
cam['components'][0]['data']['settings']['rig']['settings']['initial_pitch']=-.085
sky=add(old[sc['environment']['active_sky']])
sky['name']='Glacial haze'
sky['components'][0]['data']['settings'].update(zenith=[.07,.17,.35],horizon=[.25,.43,.68])
sc['environment'].update(ambient_linear=[.37,.42,.46],fog=dict(color_linear=[.18,.34,.59],base_height=5.,density=.062,height_falloff=.056,start_distance=6.5))
sc['lights'][0].update(color=[1,.88,.69],intensity=1.7)

def obj(key,model,p,scale=1,yaw=0,folder='world',parent=None,interactive=False):
    e=dict(key=key,name=key.replace('-',' ').title(),transform=dict(position=list(p),rotation=[0,yaw,0],scale=[scale]*3),components=[])
    if model:
        a=catalog['models/'+model+'.glb']
        mesh=dict(kind='mesh_renderer',model_path=a['path'],asset_id=a['id'],mesh_index=0,mesh_id=a['meshes'][0]['identity']['id'])
        e['components'].append(dict(id='mesh',enabled=True,schema_version=1,data=mesh))
    if parent:e['parent']=parent
    if interactive:objects.append(key)
    return add(e,folder)

def box(e,half,offset=(0,0,0),layer=1):
    interaction=dict(sensor=layer!=1,layers=layer,mask={1:4294966943,2048:1024,8192:4096,32768:16384,16384:32768}[layer])
    shape=dict(kind='box',half_extents=half,offset=offset,interaction=interaction)
    e['components'].append(dict(id='collider',schema_version=1,enabled=True,data=dict(kind='collider',collider=shape)))

# Small flat-shaded meshes. Make each face explicit to retain hard edges.
def glb(name,faces):
    buf=bytearray()
    views,accessors,prims,mats=[],[],[],[]
    colors=list(dict.fromkeys(c for c,_ in faces))
    digest=sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(colors)))
    def acc(rows,n,index=False):
        data=b''.join(struct.pack('<'+('I' if index else 'f')*n,*r) for r in rows)
        views.append(dict(buffer=0,byteOffset=len(buf),byteLength=len(data),target=34963 if index else 34962))
        buf.extend(data)
        a=dict(bufferView=len(views)-1,componentType=5125 if index else 5126,count=len(rows),type='SCALAR' if index else 'VEC'+str(n))
        if n==3:a.update(min=list(map(min,zip(*rows))),max=list(map(max,zip(*rows))))
        accessors.append(a)
        return len(accessors)-1
    for i,c in enumerate(colors):
        mats.append(dict(name=name+str(i),doubleSided=True,pbrMetallicRoughness=dict(baseColorFactor=[*c,1],roughnessFactor=.91,metallicFactor=0),emissiveFactor=[x*.56 for x in c] if c in (gold,teal) else [0,0,0]))
        pts,norm,ix=[],[],[]
        for color,face in faces:
            if color!=c: continue
            a,b,d=face[:3]
            x,y,z=[v-u for u,v in zip(a,b)]
            u,v,w=[v-u for u,v in zip(a,d)]
            t=(y*w-z*v,z*u-x*w,x*v-y*u)
            if hypot(*t)<1e-8:continue
            k=len(pts)
            for j in range(1,len(face)-1):ix.extend([k,k+j,k+j+1])
            pts.extend(face)
            norm.extend([tuple(v/hypot(*t) for v in t)]*len(face))
        uv=[(0.,0.)]*len(pts)
        attrs=dict(POSITION=acc(pts,3),NORMAL=acc(norm,3),TEXCOORD_0=acc(uv,2))
        prims.append(dict(material=i,attributes=attrs,indices=acc([(v,) for v in ix],1,True)))
        digest.update(struct.pack('<Q',len(pts)))
        for p,n in zip(pts,norm):digest.update(struct.pack('<8f',*p,0.,0.,*imported_normal(n)))
        digest.update(struct.pack('<Q',len(ix))+struct.pack(f'<{len(ix)}I',*ix))
    doc=dict(asset=dict(version='2.0'),scene=0,scenes=[dict(nodes=[0])],nodes=[dict(mesh=0)],meshes=[dict(name=name,primitives=prims)],accessors=accessors,bufferViews=views,buffers=[dict(byteLength=len(buf))],materials=mats)
    h=json.dumps(doc,separators=(',',':')).encode()
    h+=b' '*(-len(h)%4)
    data=struct.pack('<4sIII4s',b'glTF',2,28+len(h)+len(buf),len(h),b'JSON')+h+struct.pack('<I4s',len(buf),b'BIN\0')+buf
    path='models/hollow-mountains/'+name+'.glb'
    (root/path).write_bytes(data)
    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(colors),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'hollow-mountains/'+name

def block(c,x,y,z,w,h,d):
    a=[(x+i*w,y-h,z+j*d) for i,j in [(-1,-1),(1,-1),(1,1),(-1,1)]]
    b=[(i,y+h,j) for i,_,j in a]
    return [(c,a),(c,b[::-1])]+[(c,[a[i-1],b[i-1],b[i],a[i]]) for i in range(4)]

def ring(x,z,y,r,n=12):
    return [(x+r*cos(tau*i/n),y,z-r*sin(tau*i/n)) for i in range(n)]

def pillar(c,x,z,y,h,r,s,n=12):
    a,b=ring(x,z,y,r,n),ring(x,z,y+h,s,n)
    return [(c,b)]+[(c,[a[i-1],a[i],b[i],b[i-1]]) for i in range(n)]

gold=(1,.71,.14)
teal=(.13,.97,.8)
wood=(.19,.076,.033)
dark=(.065,.027,.018)
sand=(.56,.38,.18)

import bmesh
bpy.context.scene.frame_set(1)
def game(v):
    return (v.x,v.z,-v.y)

for name in ('Path.001','Path.003'):
    o=bpy.data.objects[name]
    (stage/name).write_text(''.join(' '.join(str(round(x,3))for x in o.matrix_world@v.co)+'\n' for v in o.data.vertices))


banks=[(-15.53,.13,4.60,23.8),(-9.53,9.03,6.93,10.),(-20.78,21.08,12.07,-23.2)]
columns=[]
starts=[-1,-1,-1,-1,0,0,1,-1,0,0,0,0,0,1]
floors=[]
resets=[]
for (x,x2,h,z),(origin,pitch,count) in zip(banks,[(-11.8,4.1,3),(-5.95,3.8,4),(-16.35,5.5,7)]):
    for side in (x,x2):
        floors.append([side,z,1.72,3.15,h,0.,0.])
        resets.append([side,h,z+2.48])
    for i in range(count):columns.append([origin+pitch*i,z,pitch/2,2.12 if count!=7 else 2.43,h])
for file in ['Path.001','Path.003']:
    coords=[list(map(float,r.split())) for r in (stage/file).read_text().splitlines()]
    rows=[]
    for i in range(0,len(coords),4):
        p,q=coords[i:i+2]
        x,b,h=[(v+w)/2 for v,w in zip(p,q)]
        rows.append((x,-b,h,dist(p,q)/2))
    for (x,z,h,w),(u,v,k,l) in zip(rows,rows[1:]):
        cx,cz=(x+u)/2,(z+v)/2
        if any(a+1.52<cx<b-1.52 and abs(cz-c)<2.5 for a,b,_,c in banks): continue
        if cz < -25.48 and cx>25:continue
        length=hypot(u-x,v-z)
        floors.append([cx,cz,(w+l)*.48,length/2+.15,(k+h)/2,atan2(u-x,v-z),(k-h)/length])
floors.extend([[4.3,43.6,5.25,2.45,2.04,0.,0.],[-37.,-1.9,3.65,2.8,10.23,0.,0.],[-19.,-10.8,4.2,3.9,11.13,0.,0.]])
for i in range(5):floors.append([28.4,-25.74-.46*i,2.1,.265,13.175+.19*i,0.,0.])
floors.extend([[28.4,-25.14,2.4,.42,12.88,0.,0.],[28.4,-24.47,2.68,.36,12.58,0.,0.],[26.,-24.33,.85,.56,12.33,0.,0.],[28.4,-31.5,2.32,3.72,14.,0.,0.]])
def fmt(row):
    return str([round(float(n),5)for n in row])
rs='// Generated by tools/build_hollow_mountains.py\n'
for name,row in [('TERRA',[5.6,2.04,42.9]),('GOAT',[-37.25,10.26,-.7]),('EAR',[8,2.04,44]),('GATE',[28.4,14,-32.38])]:
    rs+=f'pub const {name}: [f32;3] = {fmt(row)};\n'
for name,ty,rows in [('POTIONS','[[f32;3];3]',[[-17,7.61,10],[-26,3.8,34],[-29.3,8.38,7.6]]),('RESET','[[f32;3];6]',resets),('COLUMNS','&[[f32;5]]',columns),('FLOORS','&[[f32;7]]',floors)]:
    rs+=f'pub const {name}: {ty} = '+('&' if ty.startswith('&') else '')+'[\n'+''.join('    '+fmt(row)+',\n' for row in rows)+'];\n'
(root.parent/'gameplay/areas/hollow-mountains/mountain_map.rs').write_text(rs)

# Bake repeating rock sources once, then group transformed triangles by district.
cache={}
def geometry(o):
    mesh=o.data
    n=len(mesh.polygons)
    key=(o.name.split('.')[0],n,tuple(mesh.vertices[0].co),tuple(mesh.vertices[-1].co))
    if n<130 or o.name.startswith(('Path','Escarpment')):key=o.name
    if key not in cache:
        if n>=130 and not o.name.startswith(('Path','Escarpment')):
            modifier=o.modifiers.new('Runtime budget','DECIMATE')
            limit=30 if o.name.startswith('slab') else 100 if o.name.startswith(('vertical','tree','cliff')) else 220
            modifier.ratio=min(1.,limit/n)
            data=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        else:data=mesh
        data.calc_loop_triangles()
        verts=[v.co.copy() for v in data.vertices]
        cache[key]=[(tri.material_index,[verts[i]for i in tri.vertices])for tri in data.loop_triangles]
    return cache[key]

# Test the actual decimated Blender geometry against the travel lanes on both routes.
from mathutils.bvhtree import BVHTree
def corridor():
    verts=[]
    faces=[]
    for x,z,w,d,y,a,s in floors:
        h=len(verts)
        for t in (.16,2.12):
            for u,v in ((-1,-1),(1,-1),(1,1),(-1,1)):
                p,q=u*min(w,1.38),v*d
                verts.append((x+p*cos(a)+q*sin(a),-z+p*sin(a)-q*cos(a),y+t+s*q))
        for face in ((0,1,2,3),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)):
            faces.append([h+i for i in face])
    return BVHTree.FromPolygons(verts,faces)
walk=corridor()
def overlaps(o,m):
    tris=geometry(o)
    mesh=BVHTree.FromPolygons([m@v for _,tri in tris for v in tri],[(i,i+1,i+2)for i in range(0,len(tris)*3,3)],all_triangles=True)
    return bool(walk.overlap(mesh))

# Keep each brass cap and crystal with its lamp. Preserve the summit framing.
lamps=[game(o.matrix_world.translation) for o in bpy.data.objects
       if o.name.startswith('post') and o.matrix_world.translation.y<26]

def clear_lane(o,m,group):
    x,y,z=game(m.translation)
    name=o.name.split('.')[0]
    if name=='barrel':
        return False
    if name in ('post','Block','gem') and any(hypot(x-a,z-b)<.04 for a,_,b in lamps):
        return False
    if group=='09' and name=='Banner':
        z=game(m@o.data.vertices[0].co)[2]
    if group=='09' and name in ('4','Banner') and min(abs(z-row) for row in (-11,25.3,11.4))<.3:
        return False
    # First gantry crosses the switchback. The remaining seven frame the mine.
    if group=='06' and (o.name in ('beam','beam.001','beam.002','beam.003','beam.004','4.144','8.012','gem.024')
                        or name=='4' and '4.152'<=o.name<='4.274'):
        return False
    # The two quarry crane platforms cut through the approaches.
    if group=='07' and ('Block.307'<=o.name<='Block.320' or '4.345'<=o.name<='4.352'):
        return False
    if name in ('tree','slab','cliff','vertical') and overlaps(o,m):
        if name in ('tree','slab') or group=='06' or o.name=='cliff.069':
            return False
        # Keep the rocky edge under the ribbon, with no wall breaking its surface.
        for _ in range(12):
            m.translation.z-=.25
            if not overlaps(o,m):
                return True
        return False
    return True

chunks=defaultdict(list)
centers={}
heart=(5.6,5.77,40.73)
goat=(-37.25,10.26,-.7)
gate=(28.4,14.,-32.38)
for coll in bpy.data.collections:
    group=coll.name.split()[0]
    if group in ('00','08','10'):continue
    for index,o in enumerate(coll.objects):
        if o.type!='MESH' or o.hide_render:continue
        m=o.matrix_world.copy()
        x,y,z=game(m.translation)
        region=f'Ridge{group.replace(".","")}_{int(x//18)+10}_{int(z//18)+10}'
        center=(x//18*18+9,0,z//18*18+9)
        if o.parent and group.startswith('03.'):
            i={'03.1':0,'03.2':3,'03.3':7}[group]+ord(o.parent.name[-1])-65
            a,b,_,_,h=columns[i]
            region=f'Column{i}'
            center=(a,h+starts[i]*1.4,b)
        elif o.name.startswith('Summit doors'):region,center='Doors',gate
        elif o.name in ('gem.032','gem.033'):region,center='Heart',heart
        elif group=='05' and index>=21:
            if index>=26:continue
            region,center='Goat',goat
        elif group=='09' and o.name.startswith('Banner'):
            region,center='Relief',(0.,0.,0.)
        if region.startswith(('Ridge','Relief')) and not clear_lane(o,m,group):
            continue
        centers[region]=center
        materials=[]
        for slot in o.material_slots:
            mat=slot.material
            if not mat:materials.append(wood)
            elif mat.name=='Terra':materials.append(gold)
            else:materials.append(tuple(mat.diffuse_color[:3]))
        for mi,tri in geometry(o):
            face=[game(m@v) for v in tri]
            if o.name.startswith(('Path','Escarpment')):
                cx=sum(v[0]for v in face)/3
                cz=sum(v[2]for v in face)/3
                if any(a+1.55<cx<b-1.55 and abs(cz-c)<2.65 for a,b,_,c in banks):continue
            c=materials[mi] if mi<len(materials) else dark
            chunks[region].append((c,[tuple(v-u for v,u in zip(p,center))for p in face]))

print('Triangles',sum(len(v)for v in chunks.values()),'chunks',len(chunks),flush=True)
for name,faces in chunks.items():
    model=glb(name,faces)
    if name.startswith('Ridge'):
        obj(name.lower(),model,centers[name],folder='rocks')
    elif name.startswith('Column'):
        i=int(name[6:])
        a,b,w,d,h=columns[i]
        ce=obj('mountain-column-'+str(i),model,centers[name],interactive=True)
        box(ce,[w-.04,1,d-.04],[0,-1,0])
        box(obj('mountain-target-'+str(i),None,[a,h,b],interactive=True),[1.45,.11,2],layer=32768)
        box(obj('mountain-top-'+str(i),None,[0,0,0],parent=ce['key'],interactive=True),[w-.18,.065,d-.13],layer=32768)
        glow=[]
        for s in [-1,1]:
            glow+=block(teal,0,.09,s*(d-.08),w-.06,.07,.06)
            glow+=block(teal,s*(w-.1),.09,0,.06,.07,d-.06)
        obj('mountain-ghost-'+str(i),glb('Ghost'+str(i),glow),[a,-90.,b],interactive=True)
    elif name=='Goat':
        box(obj('mountain-goat',model,goat,folder='monsters',interactive=True),[.54,.89,.84],[0,.89,0],8192)
        corpse=obj('mountain-fallen',model,[-37.25,-90.,-.7],folder='monsters',interactive=True)
        corpse['transform']['rotation'][2]=tau/4
    else:
        obj({'Heart':'mountain-terra','Doors':'mountain-gate','Relief':'mountain-detail'}[name],model,centers[name],interactive=True)
if 'Relief' not in chunks:
    obj('mountain-detail',glb('Relief',block(gold,0,0,0,2.84,.097,.08)),[28.4,20.,-31.7],interactive=True)
obj('mountain-ear',glb('Fragment',pillar(gold,0,0,0,.38,.16,.07,7)),[8.,2.14,44.],interactive=True)
cloud=deepcopy(old[MIST])
cloud.update(key='mountain-cloud',name='Goat corruption',parent='mountain-goat')
cloud['transform'].update(position=[0,.83,0],scale=[1.04]*3)
add(cloud)
objects.append('mountain-cloud')
obj('mountain-blood','forgotten-forest/Pool',[0,-120,0],interactive=True)
for key,model in [('mountain-hp','HealthPotion'),('mountain-mana','ManaPotion')]:
    obj(key,'tutorial/'+model,[0,-120,0],interactive=True)
probe=obj('mountain-aim',None,[0,0,-22],parent=camera,interactive=True)
box(probe,[.03,.03,21.99],layer=16384)
probe['components'][0]['data']['collider'].update(kind='oriented_box')
from suspended_gravel import populate
populate(sc, catalog, columns)
for path,data in [(stage/'catalog.json',assets),(stage/'objects.json',objects),(root/'scenes/hollow-mountains.json',sc)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print(len(entities),'objects,',len(assets),'models',objects)

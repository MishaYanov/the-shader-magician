"""Bake the approved Chapel - Ground.blend in a separate Blender background session.
Run from the game root. Merge target/chapel/scene/assets.json and objects.json at staging. Run prepare_movement_audio.py after baking.
"""
import bpy, json, sys, struct, math
from pathlib import Path
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from copy import deepcopy
from uuid import UUID, uuid5
from hashlib import sha256
from collections import defaultdict
sys.path.insert(0,str(Path.cwd()/'tools'))
from null_cloud import imported_normal

root=Path('assets')
stage=Path('target/chapel/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/chapel').mkdir(exist_ok=True)
scene=bpy.context.scene
scene.frame_set(1)
bl=bpy.data.objects
cols=bpy.data.collections
def xyz(v):return [round(v.x,4),round(v.z,4),round(-v.y,4)]
def center(o):
    return xyz(o.matrix_world @ (sum(map(Vector,o.bound_box),Vector())/8))
letters='ABCDEFGHIJKLMNOS'
rods=[center(bl['Crystal '+c]) for c in letters[:-1]]+[[0.,16.25,-54.74]]
priest=center(bl['Lumina'])
spawn=[.9,0.,12.]
terrain=[BVHTree.FromObject(bl[k],bpy.context.evaluated_depsgraph_get()) for k in ['High meadow','Pilgrimage path']]
def elevation(x,y):
    hits=[tree.ray_cast((x,y,40),(0,0,-1))[0] for tree in terrain]
    return round(1000*max(p.z for p in hits if p is not None))
spawn[1]=elevation(.9,-12)/1000
grid=[[elevation(x,y) for x in range(-21,22)] for y in range(-16,56)]
print('map',priest,spawn,rods,grid[-4][21])
(root.parent/'gameplay/areas/chapel-of-light/chapel_map.rs').write_text(f"""// Generated from the chapel terrain and crystal meshes by tools/build_chapel.py.
pub const SPAWN:[f32;3]={spawn};
pub const PRIEST:[f32;3]={priest};
pub const CHISEL:[f32;3]=[1.56,14.84,-54.54];
pub const RODS:[[f32;3];16]={rods};
pub const SUN:&str="directional-light";
#[rustfmt::skip]
const HEIGHTS:[[i16;43];72]=[
"""+''.join(str(row)+',\n' for row in grid)+"""];
pub fn ground(x:f32,z:f32)->f32 {
    let d=-z;
    if d>=54.18 && x.abs()<5.4 {return 14.75;}
    if d>=51.99 && x.abs()<2.9 {
        return 14.15 + (((d-51.99)/0.43).floor().min(4.))*0.15;
    }
    let a=(x+21.).clamp(0.,41.999);
    let b=(d+16.).clamp(0.,70.999);
    let i=a as usize;
    let j=b as usize;
    let row=|n:usize| HEIGHTS[n][i] as f32+(a-i as f32)*(HEIGHTS[n][i+1]-HEIGHTS[n][i]) as f32;
    (row(j)+(b-j as f32)*(row(j+1)-row(j)))*0.001
}
pub fn walkable(x:f32,z:f32,solved:bool)->bool {
    let d=-z;
    if !(-14.5..=67.).contains(&d) || x.abs()>19.5 {return false;}
    if d>51.7 && x.abs()>2.28 {return false;}
    if d>54.52 && (!solved || x.abs()>if d<55.65 {0.54} else {1.32}) {return false;}
    if (x+2.2).powi(2)+(z-2.95).powi(2)<1.04 {return false;}
    !RODS[..15].iter().any(|r| (x-r[0]).powi(2)+(z-r[2]).powi(2)<0.50)
}
""",encoding='utf8')
sc=json.loads((root/'scenes/colorless-valley.json').read_bytes())
catalog={a['path']:a for a in json.loads((root/'asset-catalog.json').read_bytes())['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
sc['organization']['folders']=sc['organization']['folders'][:7]
assets=[]
objects=[]

ns=UUID('86f09d8d-792b-4314-b152-23f6f044e679')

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
    old[key]['transform']['position']=[spawn[0],spawn[1]+1.68,spawn[2]]
cam=old[camera]
cam['name']='The Offering'
cam['transform']['rotation'][0]=.12
cam['components'][0]['data']['settings']['rig']['settings']['initial_pitch']=.12
sky=add(old[sc['environment']['active_sky']])
sky['name']='Twilight'
sky['components'][0]['data']['settings'].update(zenith=[.023,.042,.16],horizon=[.42,.29,.32])
sc['environment'].update(ambient_linear=[.14,.16,.26],fog=dict(color_linear=[.22,.24,.43],base_height=5.,density=.018,height_falloff=.056,start_distance=6.5))
sc['lights'][0].update(color=[1,.88,.69],intensity=.35)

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


# Bake single-mesh GLBs preserving UVs, textures and the game's geometry digest.
def albedo(mat):
    if not mat.node_tree:return
    for node in mat.node_tree.nodes:
        if node.type=='TEX_IMAGE' and node.image and not any(s in node.image.name.lower() for s in ('normal','occlusion','roughness')):
            return node.image

tiles={}
def texture(img):
    if img not in tiles:
        copy=img.copy()
        limit=1024 if 'StoneWall' in img.name else 512
        if max(copy.size)>limit:
            ratio=limit/max(copy.size)
            copy.scale(*(max(1,int(a*ratio)) for a in copy.size))
        dest=stage/(str(len(tiles))+'.png')
        copy.file_format='PNG'
        copy.filepath_raw=str(dest.resolve())
        copy.save()
        tiles[img]=dest.read_bytes()
        bpy.data.images.remove(copy)
    return tiles[img]

def glb(name,parts,pivot=(0,0,0),local=False):
    faces=defaultdict(list)
    for o in parts:
        if o.type!='MESH':continue
        mesh=o.data
        mat=o.matrix_world.copy()
        if name.startswith('ray-'):
            mat=o.matrix_basis.copy()
        if local: mat.identity()
        normal=mat.to_3x3().inverted().transposed()
        points=[mat @ v.co for v in mesh.vertices]
        tex=mesh.uv_layers.active
        for t in mesh.loop_triangles:
            m=mesh.materials[t.material_index]
            for vi,li in zip(t.vertices,t.loops):
                p=points[vi]
                n=(normal @ mesh.corner_normals[li].vector).normalized()
                u,v=tex.data[li].uv if tex else (0.,0.)
                if m.name.startswith("Moor"):u,v=p.x/3,p.y/3
                if m.name=="Pilgrim stone":u,v=p.x/2.6,p.y/2.6
                faces[m].append((p.x-pivot[0],p.z-pivot[1],-p.y-pivot[2],n.x,n.z,-n.y,u,1-v))
    buf=bytearray()
    views,accessors,prims,mats=[],[],[],[]
    images={}
    digest=sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(faces)))
    def acc(rows,n,index=False):
        data=b''.join(struct.pack('<'+('I' if index else 'f')*n,*r) for r in rows)
        views.append(dict(buffer=0,byteOffset=len(buf),byteLength=len(data),target=34963 if index else 34962))
        buf.extend(data)
        a=dict(bufferView=len(views)-1,componentType=5125 if index else 5126,count=len(rows),type='SCALAR' if index else 'VEC'+str(n))
        if n==3:a.update(min=list(map(min,zip(*rows))),max=list(map(max,zip(*rows))))
        accessors.append(a)
        return len(accessors)-1

    for i,(mat,tris) in enumerate(faces.items()):
        c=list(mat.diffuse_color[:3])
        img=albedo(mat)
        glow=mat.name in ('Radiance','Prayer | Amber rays','Prayer | Lumina core')
        if img:c=[1.,1.,1.]
        if mat.name.startswith('Moor'): c=[.78,.87,.94]
        pbr=dict(baseColorFactor=c+[1],roughnessFactor=.87,metallicFactor=0.)
        if img:pbr['baseColorTexture']=dict(index=images.setdefault(img,len(images)))
        model=dict(name=mat.name,doubleSided=True,pbrMetallicRoughness=pbr)
        if glow:model['emissiveFactor']=c
        if mat.name=='Filigree':model['emissiveFactor']=[.04,.11,.14]
        if mat.name=='Unlit quartz':model['emissiveFactor']=[.07,.21,.25]
        if mat.name in ('MI_PINE_FOLIAGE','MI_TreeMedium_Leaves_02'):model.update(alphaMode='MASK',alphaCutoff=.43)
        mats.append(model)
        unique={}
        ix=[unique.setdefault(v,len(unique)) for v in tris]
        pts=[v[:3] for v in unique]
        norm=[v[3:6] for v in unique]
        uv=[v[6:] for v in unique]
        attrs=dict(POSITION=acc(pts,3),NORMAL=acc(norm,3),TEXCOORD_0=acc(uv,2))
        prims.append(dict(material=i,attributes=attrs,indices=acc([(v,) for v in ix],1,True)))
        digest.update(struct.pack('<Q',len(pts)))
        for p,n,t in zip(pts,norm,uv):digest.update(struct.pack('<8f',*p,*t,*imported_normal(n)))
        digest.update(struct.pack('<Q',len(ix))+struct.pack(f'<{len(ix)}I',*ix))
    doc=dict(asset=dict(version='2.0'),scene=0,scenes=[dict(nodes=[0])],nodes=[dict(mesh=0)],meshes=[dict(name=name,primitives=prims)],accessors=accessors,bufferViews=views,buffers=[dict(byteLength=len(buf))],materials=mats)

    if images:
        doc.update(images=[],textures=[])
        for img,j in images.items():
            data=texture(img)
            views.append(dict(buffer=0,byteOffset=len(buf),byteLength=len(data)))
            buf.extend(data)
            buf.extend(bytes(-len(buf)%4))
            doc['images'].append(dict(mimeType='image/png',bufferView=len(views)-1))
            doc['textures'].append(dict(source=j))
        doc['buffers'][0]['byteLength']=len(buf)
    h=json.dumps(doc,separators=(',',':')).encode()
    h+=b' '*(-len(h)%4)
    data=struct.pack('<4sIII4s',b'glTF',2,28+len(h)+len(buf),len(h),b'JSON')+h+struct.pack('<I4s',len(buf),b'BIN\0')+buf
    path='models/chapel/'+name+'.glb'
    (root/path).write_bytes(data)

    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(faces),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'chapel/'+name

origin=[0.,0.,0.]
hidden=[0.,-100.,0.]
def bake(key,parts,p=origin,active=False,start=None,folder='world'):
    return obj('chapel-'+key,glb(key,parts,p),start or p,folder=folder,interactive=active)
def collection(name):
    return list(cols[name].objects)
for name,group in [('meadow','Terrain'),('ridge','Horizon'),('gulls','Limbo | Suspended birds'),('inlays','Inlaid links')]:
    bake(name,collection(group))
bake('sanctuary',collection('Chapel | Fantasy Cemetery')+collection('Chapel | Masonry'),folder='buildings')
for i,side in enumerate(('left','right')):
    bake('door-'+side,[collection('Doors')[i]],rods[-1],True,folder='buildings')
bake('seal',collection('Seal | Closed'),rods[-1],True)
bake('chisel',collection('Threshold | Memory'),[1.56,14.84,-54.54],True)
statue=collection('Priest | Lumina')
offering=[o for o in statue if o.name.startswith(('Light ray','Light point','Lumina'))]
bake('priest',[o for o in statue if o not in offering])
bake('offering',offering,priest,True)
for i,p in enumerate(rods):
    if i<15:bake('rod-'+str(i),collection('Light rods | '+letters[i]),p)
    sensor=obj('chapel-target-'+str(i),None,p,interactive=True)
    box(sensor,[.62,.62,.62],layer=32768)
    shape=sensor['components'][0]['data']['collider']
    shape.pop('half_extents')
    shape.update(kind='sphere',radius=.62)
probe=obj('chapel-aim',None,[0,0,-11],parent=camera,interactive=True)
box(probe,[.06,.06,11],layer=16384)
probe['components'][0]['data']['collider'].update(kind='oriented_box')
for link in collection('Available transfers'):
    i,j=sorted(letters.index(c) for c in link.name[5:7])
    bake(f'link-{i}-{j}',[link],[0.,-.018,0.],True,hidden)
bake('light',[bl['Awakened']],center(bl['Awakened']),True,hidden)
for i in range(6):
    ray=bl['Ray '+str(i+1)]
    a=(i-2.5)*math.pi/5.6
    ray.animation_data_clear()
    ray.rotation_mode="XYZ"
    ray.rotation_euler=(0,a,0)
    ray.scale=(1.45,1.45,1.12)
    ray.location=(.61*math.sin(a),0,.61*math.cos(a))
bpy.context.view_layer.update()
for i in range(6):
    bake('ray-'+str(i),[bl['Ray '+str(i+1)]],origin,True,hidden)
sun=sc['lights'].pop()
daylight=obj('directional-light',None,origin,interactive=True)
daylight['transform']['rotation']=[-1.03,.5,0.]
daylight['components'].append(dict(id='light',enabled=True,schema_version=1,data=dict(kind='light',settings={k:sun[k] for k in ('kind','color','intensity','range')})))
for key,pos in [('chroma-light',priest),('lumina-light',[0,0,-.5])]:
    if key in old and old[key].get('parent')==camera:
        objects.append(key)
        continue
    light=deepcopy(old['chroma-light'])
    light.update(key=key,name=key)
    light['transform']['position']=pos
    if key=='lumina-light':
        light['parent']=camera
        light['components'][0].update(enabled=False)
    add(light)
    objects.append(key)
models={}
for label,folder in [('Woodland','trees'),('Crags','rocks'),('Scattered stones','rocks')]:
    for i,o in enumerate(collection(label)):
        if o.data not in models:models[o.data]=glb(o.data.name,[o],local=True)
        e=obj('chapel-'+label.lower().replace(' ','-')+'-'+str(i),models[o.data],xyz(o.location),folder=folder)
        e['transform'].update(rotation=[o.rotation_euler.x,o.rotation_euler.z,0.],scale=[o.scale.x,o.scale.z,o.scale.y])
for path,data in [(stage/'assets.json',assets),(stage/'objects.json',objects),(root/'scenes/chapel-of-light.json',sc)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print(len(entities),'objects,',len(assets),'models',len(objects),'dynamic')

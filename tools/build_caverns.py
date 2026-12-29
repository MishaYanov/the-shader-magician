"""Bake the approved Hollow Geode side view using Blender in background from the game root."""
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
stage=Path('target/geode-play/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/caverns').mkdir(exist_ok=True)
scene=bpy.context.scene
scene.frame_set(1)
bl=bpy.data.objects
cols=bpy.data.collections
def xyz(v):return [round(v.x,4),round(v.z,4),round(-v.y,4)]
def center(o):
    return xyz(o.matrix_world @ (sum(map(Vector,o.bound_box),Vector())/8))

assert scene.name=='05 | The Hollow Geode'
cols['CC · After Velora | Steps arch and tunnel'].hide_viewport=False
bpy.context.view_layer.update()
sc=json.loads((root/'scenes/colorless-valley.json').read_bytes())
catalog={a['path']:a for a in json.loads((root/'asset-catalog.json').read_bytes())['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
sc['organization']['folders']=sc['organization']['folders'][:7]
assets=[]
objects=[]

ns=UUID('8e27ffaf-80b2-4246-9b8e-a5e20d66adcf')

def uid(name):
    return str(uuid5(ns,name))

def add(e,folder='world'):
    entities.append(e)
    if 'parent' not in e:
        groups[e['key']]=folder
    return e


sc['bindings']={}
cam=add(old[camera],'player')
cam['name']='Geode tracking camera'
cam['transform'].update(position=[2.,3.1,23.],rotation=[-.083,0,0])
cam['components'][0]['data']['settings']=dict(lens=dict(near=.1,far=112.,vertical_fov=.59,projection=dict(mode='orthographic',vertical_height=11.65)),rig=dict(mode='fixed'))
add(old['walker'],'player')['transform']['position']=[1,0,0]
sky=add(old[sc['environment']['active_sky']])
sky['components'][0]['data']['settings'].update(zenith=[.015,.038,.09],horizon=[.025,.165,.285])
sc['environment'].update(ambient_linear=[.29,.36,.56],fog=dict(color_linear=[.02,.155,.255],base_height=8.,density=.024,height_falloff=.016,start_distance=27.))
sc['lights'][0].update(color=[.62,.83,1],intensity=1.15)
def obj(key,model,p,scale=1,yaw=0,folder='world',parent=None,interactive=False):
    e=dict(key=key,name=key.replace('-',' ').title(),transform=dict(position=list(p),rotation=[0,yaw,0],scale=[scale]*3),components=[])
    if model:
        a=catalog['models/'+model+'.glb']
        mesh=dict(kind='mesh_renderer',model_path=a['path'],asset_id=a['id'],mesh_index=0,mesh_id=a['meshes'][0]['identity']['id'])
        e['components'].append(dict(id='mesh',enabled=True,schema_version=1,data=mesh))
    if parent:e['parent']=parent
    if interactive:objects.append(key)
    return add(e,folder)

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

        if local: mat.identity()
        normal=mat.to_3x3().inverted().transposed()
        points=[mat @ v.co for v in mesh.vertices]
        tex=mesh.uv_layers.active
        normals=mesh.corner_normals
        for t in mesh.loop_triangles:
            m=o.material_slots[t.material_index].material
            for vi,li in zip(t.vertices,t.loops):
                p=points[vi]
                n=(normal @ normals[li].vector).normalized()
                u,v=tex.data[li].uv if tex else (0.,0.)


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
        if mat.name=='CC.Sun':c=[1.,.39,.035]
        img=albedo(mat)
        glow=mat.name.startswith('CC.')
        if img:c=[1.,1.,1.]

        pbr=dict(baseColorFactor=c+[1],roughnessFactor=.87,metallicFactor=0.)
        if img:pbr['baseColorTexture']=dict(index=images.setdefault(img,len(images)))
        model=dict(name=mat.name,doubleSided=True,pbrMetallicRoughness=pbr)
        if glow:
            k=mat.node_tree.nodes.get('Principled BSDF').inputs['Emission Strength'].default_value
            if mat.name=='CC.Sun':k=1.1
            model['emissiveFactor']=[min(1,x*k) for x in c]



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
    path='models/caverns/'+name+'.glb'
    (root/path).write_bytes(data)

    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(faces),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'caverns/'+name


def gather(prefix):
    return [o for o in next(c for c in scene.collection.children if c.name.startswith('CC · '+prefix)).objects if o.type=='MESH' and not o.hide_render]
def bake(name,parts,pivot=(0,0,0),hidden=False,folder='world'):
    assert parts, name
    model=glb(name,parts,pivot)
    obj('cavern-'+name,model,[0,-120,0] if hidden else pivot,folder=folder)
def bucket(name,parts):
    # Independent, frustum-cullable lengths of the passage.
    spans=defaultdict(list)
    for o in parts:
        spans[math.floor(center(o)[0]/12)].append(o)
    for k,v in spans.items():bake(name+str(k),v,(12*k+6,0,0))
# Decimate repeated background assets only in this unsaved bake session.
import bmesh
seen=set()
for o in gather('Geode')+gather('Basalt')+gather('Minerals'):
    if o.data in seen or len(o.data.polygons)<600 or o.name.startswith('slab'):continue
    seen.add(o.data)
    mod=o.modifiers.new('Distant facets','DECIMATE')
    mod.ratio=min(1,330/len(o.data.polygons))
    ev=o.evaluated_get(bpy.context.evaluated_depsgraph_get())
    d=bpy.data.meshes.new_from_object(ev)
    o.modifiers.remove(mod)
    o.data.user_remap(d)
    seen.add(d)
bpy.context.view_layer.update()
from cavern_course import extend, HOURGLASS, OFFSET
extend(gather,center)
for label,key in [('Basalt','land'),('Geode','geode'),('Minerals','ore'),('Shift','prism'),('Stillwater','exit')]:
    bucket(key,gather(label))
def split(parts,pred):
    return [o for o in parts if pred(center(o))],[o for o in parts if not pred(center(o))]
sand,shop=split(gather('Sanctum'),lambda v:v[0]>23 and v[1]>.78)
stone,room=split(shop,lambda v:3<v[0]<5 and v[1]>1.25)
# Keep the Last Grain pedestal on the first neutral landing. The
# removable hourglass retains its original local mesh and pivot.
for o in room:
    if center(o)[0]>23:
        o.location.x+=HOURGLASS-25.3
bpy.context.view_layer.update()
bake('studio',room)
obj('cavern-sand',glb('sand',sand,(25.3,1,0)),[HOURGLASS,1,0])
bake('stone',stone,(3.8,1.85,0))
bake('giant',gather('Chase 1'),(27,0,0),True,'monsters')
bake('climber',gather('Chase 2'),(68,4,0),True,'monsters')
# Use the dedicated worm and the fractured warning seam, never the other staged pursuers.
breach=gather('Chase 3')
start=next(i for i,o in enumerate(breach) if o.name.startswith('fog') and center(o)[0]>102)
cracks,worm=split(breach[start:],lambda v:v[2]>1.53 and v[1]<0)
bake('worm',worm,(103,0,0),True,'monsters')
bake('crack',cracks,(103,0,0),True,'monsters')
bake('drop',[o for o in gather('Before') if not o.name.startswith(('Pose','book'))],(120+OFFSET,0,0))
stairs,rest=split(gather('After'),lambda v:v[0]<123.6+OFFSET)
arch,tunnel=split(rest,lambda v:v[0]<131+OFFSET)
for name,parts in [('step',stairs),('arch',arch),('tunnel',tunnel)]:bake(name,parts,(120+OFFSET,0,0),True)
for key,position,rgb,power,radius in [('cavern-eye',[1,2,1.4],[1,.74,.43],5,4),('cavern-spark',[3.8,2,1],[.15,.8,1],6,4),('cavern-rim',[1,2,-1.8],[.25,.72,1],6,4),('cavern-mark',[0,-120,0],[1,.03,.15],9,4)]:
    lamp=deepcopy(old['chroma-light'])
    lamp.update(key=key,name=key)
    lamp['transform']['position']=position
    lamp['components'][0]['data']['settings'].update(color=rgb,intensity=power,range=radius)
    add(lamp)
for name,data in [('scene',sc),('assets',assets)]:
    (stage/(name+'.json')).write_text(json.dumps(data,indent=2)+'\n')
print('Bake complete',len(entities),len(assets),sum(a['bytes'] for a in assets))

"""Bake the approved Mirror Lake.blend in a background Blender copy from game root."""
import bpy, json, sys, struct
from pathlib import Path
from mathutils import Vector, Matrix
from copy import deepcopy
from uuid import UUID, uuid5
from hashlib import sha256
from collections import defaultdict
sys.path.insert(0,str(Path.cwd()/'tools'))
from null_cloud import imported_normal

root=Path('assets')
stage=Path('target/lake-bake/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/lake').mkdir(exist_ok=True)
scene=bpy.context.scene
scene.frame_set(1)
bl=bpy.data.objects
cols=bpy.data.collections
def xyz(v):return [round(v.x,4),round(v.z,4),round(-v.y,4)]
from math import pi
assert scene.name.startswith('Mirror Lake') and scene.unit_settings.scale_length==1
sc=json.loads((root/'scenes/chapel-of-light.json').read_bytes())
catalog_path=root/'asset-catalog.json'
book=json.loads(catalog_path.read_bytes())
catalog={a['path']:a for a in book['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
assets=[]
ns=UUID('319ced26-f74a-4b3e-8f35-4aac7102797e')
def uid(name):return str(uuid5(ns,name))
def add(e,folder='world'):
    entities.append(e)
    if 'parent' not in e:groups[e['key']]=folder
    return e

for key,e in old.items():
    if key in (camera,'walker','stride','stride-plane','interact-prompt','air-radiance','chroma-light') or e.get('parent')==camera or key.startswith('chroma-glint'):
        if key!='chapel-aim':add(e,'player')
for key in (camera,'walker'):old[key]['transform']['position']=[-8.,2.21,0.]
cam=old[camera]
cam['name']='Still water'
cam['transform']['rotation']=[0.,pi/2,0]
lens=cam['components'][0]['data']['settings']
lens['rig']['settings'].update(initial_pitch=0.,initial_yaw=pi/2)
lens['lens']['far']=165.
sky=add(old[sc['environment']['active_sky']])
sky['name']='Pearl moon'
sky['components'][0]['data']['settings'].update(zenith=[.008,.017,.062],horizon=[.16,.29,.55])
sc['environment'].update(ambient_linear=[.14,.21,.38],fog=dict(color_linear=[.056,.117,.236],base_height=1.5,density=.017,height_falloff=.095,start_distance=9.))
sc['lights']=[dict(key='directional-light',name='Moonlight',kind='directional',position=[0,0,0],direction=[-.79,-.54,-.28],color=[.41,.65,1],intensity=.72,range=10.)]
old['chroma-light']['transform']['position']=[0,-120,0]
def obj(key,model,p,scale=1,yaw=0,folder='world',parent=None):
    e=dict(key=key,name=key.replace('-',' ').title(),transform=dict(position=list(p),rotation=[0,yaw,0],scale=[scale]*3),components=[])
    if model:
        a=catalog['models/'+model+'.glb']
        mesh=dict(kind='mesh_renderer',model_path=a['path'],asset_id=a['id'],mesh_index=0,mesh_id=a['meshes'][0]['identity']['id'])
        e['components'].append(dict(id='mesh',enabled=True,schema_version=1,data=mesh))
    if parent:e['parent']=parent
    return add(e,folder)

def box(e,half,offset=(0,0,0),layer=1):
    interaction=dict(sensor=layer!=1,layers=layer,mask={1:4294966943,2048:1024,8192:4096,32768:16384,16384:32768}[layer])
    shape=dict(kind='box',half_extents=half,offset=offset,interaction=interaction)
    e['components'].append(dict(id='collider',schema_version=1,enabled=True,data=dict(kind='collider',collider=shape)))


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
        shader=mat.node_tree.nodes.get('Principled BSDF') if mat.node_tree else None
        if shader:c=list(shader.inputs['Base Color'].default_value[:3])
        if name=='water':c=[.058,.145,.242]
        img=albedo(mat)
        glow=shader and shader.inputs['Emission Strength'].default_value>0
        if img:c=[1.,1.,1.]

        pbr=dict(baseColorFactor=c+[1],roughnessFactor=.87,metallicFactor=0.)
        if img:pbr['baseColorTexture']=dict(index=images.setdefault(img,len(images)))
        model=dict(name=mat.name,doubleSided=True,pbrMetallicRoughness=pbr)
        if glow:
            k=mat.node_tree.nodes.get('Principled BSDF').inputs['Emission Strength'].default_value
            if mat.name in ('Amber','Sunken brass'):k=1.35
            model['emissiveFactor']=[min(1,x*k) for x in c]



        if mat.name.startswith(('MI_PINE_FOLIAGE','MI_GrassSnow','MI_Grass_Leaves')):model.update(alphaMode='MASK',alphaCutoff=.43)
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
    path='models/lake/'+name+'.glb'
    (root/path).write_bytes(data)

    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(faces),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'lake/'+name



def bake(key,parts,p=(0,0,0),start=None,folder='world'):
    assert parts,key
    return obj('lake-'+key,glb(key,parts,p),start or p,folder=folder)

def parts_of(o):
    if o.instance_collection:
        for src in o.instance_collection.objects:
            if src.type=='MESH':
                copy=src.copy()
                copy.matrix_world=o.matrix_world@src.matrix_world
                yield copy
    elif o.type=='MESH':yield o

# The rig, reflected clues and enemies are static render templates. Recenter
# and orient them toward -Z to make the same model usable at any angle.
def template(name,collection,pivot,turn):
    transform=Matrix.Rotation(turn,4,'Z')@Matrix.Translation(-Vector(pivot))
    parts=[]
    for src in cols[collection].objects:
        if src.type!='MESH':continue
        copy=src.copy()
        if src.modifiers:
            ev=src.evaluated_get(bpy.context.evaluated_depsgraph_get())
            copy.data=bpy.data.meshes.new_from_object(ev)
        copy.parent=None
        copy.matrix_world=transform@src.matrix_world
        parts.append(copy)
    bake(name,parts,start=[0,-100,0],folder='monsters' if name=='echo' else 'world')

scene.frame_set(2)
bpy.context.view_layer.update()
template('mage','00 | The missing page',(2.65,0,.06),-pi/2)
scene.frame_set(3)
template('bell','Reflection 1',(10,-1.2,1.51),-pi/2)
scene.frame_set(5)
template('echo','Echo 1',(8,5.55,2.4),-pi/2-.6)
# Clear the northern aiming approach.
rock=next(o for o in cols['02 | Sanctuary'].objects if abs(o.location.x-12)<.01 and abs(o.location.y-10)<.01)
rock.location.x=10.4
scene.frame_set(10)
bpy.context.view_layer.update()
bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2,radius=1,location=(0,0,0))
spark=bpy.context.object
# The native renderer tints each glint. Baked moon emission would wash it out.
glint=bpy.data.materials.new('Specula light')
glint.diffuse_color=(1.,1.,1.,1.)
spark.data.materials.append(glint)
bake('spark',[spark],start=[0,-100,0])
bake('water',[bl['Lake | z = 0']],(13,0,-3))
bake('moon',[bl['Pearl moon']],(107,26,31.5))
bake('stars',list(cols['08 | Stars'].objects))
for i in range(1,4):
    bake('span-'+str(i),[part for o in cols['Span '+str(i)].objects for part in parts_of(o)],start=[0,-120,0])
floating=[o for o in cols['01 | Landing'].objects if o.name.startswith(('Fishing float','Float tip'))]
float_obj=bake('float',floating,(-3,.056,-2.65),start=[-4.7,.78,-1.9])
float_obj['transform']['scale']=[1.4]*3

# Keep the island pines on its rocky northwest lip, beyond the walking
# ellipse and clear of the return path from the second bell. World XYZ.
island_pines = {
    'SM_Pine_Medium_2_.141': [7.77, 0.14, -10.16],
    'SM_Pine_Medium_2_.142': [9.09, 0.18, -12.22],
    'SM_Pine_Medium_2_.143': [11.43, 0.18, -13.56],
}

# Reuse repeated source geometry instead of merging hundreds of tree copies.
instances={}
for n,collection in enumerate(['01 | Landing','02 | Sanctuary','03 | Ruins','04 | East gate','05 | Basin']):
    misc=[]
    for i,o in enumerate(cols[collection].objects):
        if o in floating:continue
        src=o.instance_collection
        if src and (n==4 or src.name in {'Source 00','Source 16','Source 17','Source 23'}):
            if src not in instances:
                key=src.name.lower().replace(' ','-')
                copies=[m.copy() for m in src.objects if m.type=='MESH']
                if src.name in {'Source 16','Source 17'}:
                    model=src.objects[0]
                    mod=model.modifiers.new('Tree budget','DECIMATE')
                    mod.ratio=.4
                    try:
                        ev=model.evaluated_get(bpy.context.evaluated_depsgraph_get())
                        copies[0].data=bpy.data.meshes.new_from_object(ev)
                    finally:model.modifiers.remove(mod)
                instances[src]=glb(key,copies)
            folder='buildings' if src.name in {'Source 00','Source 23'} else 'trees' if src.name in {'Source 16','Source 17'} else 'rocks'
            e=obj(f'lake-{n}-{i}',instances[src],xyz(o.location),yaw=o.rotation_euler.z,folder=folder)
            e['name']=o.name
            if n == 1 and o.name in island_pines:
                e['transform']['position']=island_pines[o.name]
            e['transform']['scale']=[o.scale.x,o.scale.z,o.scale.y]
        else:misc.extend(parts_of(o))
    if misc:bake(['shore','island','ruins','gate','ridge'][n],misc)

for i,(pos,radius) in enumerate([([10,-1.51,1.2],1),([25,-1.51,-13],1.2),([1,-1.51,1.6],1.85),([8,2.4,-5.55],1.4),([24,2.4,-8],1.4),([25,2.4,-.15],1.4),([8,2.4,-5.55],3.3),([24,2.4,-8],3.3),([25,2.4,-.15],3.3)]):
    sensor=obj(f'lake-target-{i}',None,pos)
    box(sensor,[radius]*3,layer=32768)
    shape=sensor['components'][0]['data']['collider']
    shape.pop('half_extents')
    shape.update(kind='sphere',radius=radius)
probe=obj('lake-aim',None,[0,0,-16.99],parent=camera)
box(probe,[.06,.06,17],layer=16384)
probe['components'][0]['data']['collider'].update(kind='oriented_box')
for name,x,z in [('health',-5.4,-2),('mana',-5,2),('health-2',11,-8)]:
    obj('lake-'+name,'tutorial/'+name.split('-')[0].title()+'Potion',[x,.53,z])
for i,(x,y,z) in enumerate([(-5.55,2.2,-2.44),(-.49,1.58,-1),(10.6,1.46,-6.3),(12,1.46,-12.1),(16.2,1.46,-6.1),(34,1.86,-1.64),(34,1.86,-5.36)]):
    lamp=deepcopy(old['chroma-light'])
    lamp.update(key=f'lake-lamp-{i}',name='Votive')
    lamp['transform']['position']=[x,y,z]
    lamp['components'][0]['data']['settings'].update(color=[1,.34,.093],intensity=6,range=4)
    add(lamp)
book['assets']=[a for a in book['assets'] if not a['path'].startswith('models/lake/')]+assets
from lake_material import bind_lake
bind_lake(root,book,sc)
from lake_audio import attach
attach(sc)
for path,data in [(root/'scenes/mirror-lake.json',sc),(catalog_path,book)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print('Lake bake',len(assets),'assets',len(entities),'entities',sum(a['bytes'] for a in assets),'bytes')

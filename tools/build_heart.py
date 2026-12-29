"""Bake the approved Heart of Creation - Twin Wheels.blend in a background Blender copy from game root."""
import bpy, json, sys, struct
from pathlib import Path
from mathutils import Vector, Matrix
from uuid import UUID, uuid5
from hashlib import sha256
from collections import defaultdict
sys.path.insert(0,str(Path.cwd()/'tools'))
from null_cloud import imported_normal

root=Path('assets')
stage=Path('target/duet/bake' if '--duet-only' in sys.argv else 'target/heart-view/bake' if '--keepsakes-only' in sys.argv or '--relics-only' in sys.argv or '--ascent-only' in sys.argv else 'target/last/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/heart').mkdir(exist_ok=True)
scene=bpy.context.scene
scene.frame_set(1)
bl=bpy.data.objects
def xyz(v):return [round(v.x,4),round(v.z,4),round(-v.y,4)]
from math import pi, atan, radians
assert scene.name.startswith('Heart') and scene.unit_settings.scale_length==1
sc=json.loads((root/'scenes/eternal-city.json').read_bytes())
catalog_path=root/'asset-catalog.json'
book=json.loads(catalog_path.read_bytes())
catalog={a['path']:a for a in book['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
assets=[]
ns=UUID('3bcc7424-6421-5eb4-b6b4-6a788c14f768')
def uid(name):return str(uuid5(ns,name))
def add(e,folder='world'):
    entities.append(e)
    if 'parent' not in e:groups[e['key']]=folder
    return e

sc['bindings']={}
cam=add(old[camera],'player')
cam['key']=sc['default_game_camera']='heart-camera'
groups.pop(camera)
groups['heart-camera']='player'
cam['name']='The final ascent'
cam['transform'].update(position=[0,1.68,5.9],rotation=[.298,0,0])
cam['components'][0]['data']['settings']=dict(lens=dict(near=.1,far=112.,vertical_fov=radians(48)),rig=dict(mode='fixed'))
add(old['walker'],'player')['transform']['position']=[0,1.68,5.9]
sky=add(old[sc['environment']['active_sky']])
sky['components'][0]['data']['settings'].update(zenith=[.008,.017,.062],horizon=[.046,.084,.133])
sc['environment'].update(ambient_linear=[.37,.42,.56],fog=dict(color_linear=[.053,.085,.143],base_height=6.,density=.018,height_falloff=.006,start_distance=38.))
sc['lights']=[dict(key='directional-light',name='Last watch',kind='directional',position=[0,0,0],direction=[-.49,-.84,-.28],color=[.79,.85,1],intensity=.85,range=10.)]
for k,e in old.items():
    if k.startswith('audio-'):add(e,'audio')
def obj(key,model,p,scale=1,yaw=0,folder='world',parent=None):
    e=dict(key=key,name=key.replace('-',' ').title(),transform=dict(position=list(p),rotation=[0,yaw,0],scale=[scale]*3),components=[])
    if model:
        a=catalog['models/'+model+'.glb']
        mesh=dict(kind='mesh_renderer',model_path=a['path'],asset_id=a['id'],mesh_index=0,mesh_id=a['meshes'][0]['identity']['id'])
        e['components'].append(dict(id='mesh',enabled=True,schema_version=1,data=mesh))
    if parent:e['parent']=parent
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
        if img.name.startswith('Vesper'):
            # Generated images lose unsaved pixels on Image.copy().
            import numpy as np
            pixels=np.empty(len(img.pixels),dtype=np.float32)
            img.pixels.foreach_get(pixels)
            copy.pixels.foreach_set(pixels)
            copy.update()
        limit=1536 if img.name.startswith('Vesper') else 1024 if 'StoneWall' in img.name else 512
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
        if o.type not in ('MESH','CURVE'):continue
        mesh=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh() if o.type=='CURVE' else o.data
        if mesh is None:continue
        mat=o.matrix_world.copy()

        if local: mat.identity()
        normal=mat.to_3x3().inverted().transposed()
        points=[mat @ v.co for v in mesh.vertices]
        tex=mesh.uv_layers.active
        normals=mesh.corner_normals
        for t in mesh.loop_triangles:
            m=mesh.materials[t.material_index]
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
        shader=next((n for n in mat.node_tree.nodes if n.type=='BSDF_PRINCIPLED'),None) if mat.node_tree else None
        if shader:c=list(shader.inputs['Base Color'].default_value[:3])

        img=albedo(mat)
        glow=shader and shader.inputs['Emission Strength'].default_value>0
        if img:c=[1.,1.,1.]

        pbr=dict(baseColorFactor=c+[1],roughnessFactor=.87,metallicFactor=0.)
        if img:pbr['baseColorTexture']=dict(index=images.setdefault(img,len(images)))
        model=dict(name=mat.name,doubleSided=True,pbrMetallicRoughness=pbr)
        if glow:
            k=shader.inputs['Emission Strength'].default_value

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
    path='models/heart/'+name+'.glb'
    (root/path).write_bytes(data)

    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(faces),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'heart/'+name


from copy import deepcopy
bpy.data.collections['10 · Fire through the prism'].hide_viewport=False
bpy.context.view_layer.update()
from math import sin,cos,hypot
off=(0,-100,0)
cols={int(c.name[:2]):list(c.objects) for c in bpy.data.collections if c.name[:2].isdigit()}
def center(o):
    return o.matrix_world@(sum((Vector(v) for v in o.bound_box),Vector())/8)

def bake(name,parts,pivot=(0,0,0),start=None,folder='world'):
    return obj('heart-'+name,glb(name,parts,pivot),start or pivot,folder=folder)

def shape(name,points,faces,material):
    mesh=bpy.data.meshes.new(name)
    mesh.from_pydata(points,[],faces)
    mesh.materials.append(bpy.data.materials[material])
    mesh.update()
    return bpy.data.objects.new(name,mesh)

def box(p,d,m):
    verts=[tuple(p[i]+(1 if n&(1<<i) else -1)*d[i]/2 for i in range(3)) for n in range(8)]
    return shape('inlay',verts,[(0,2,3,1),(4,5,7,6),(0,1,5,4),(1,3,7,5),(3,2,6,7),(2,0,4,6)],m)

def disc(rx,ry,z,m,width=0):
    verts=[]
    for k in range(32):
        a=pi*k/16
        verts.append((rx*cos(a),ry*sin(a),z))
    if width:
        verts.extend([(x*(1-width),y*(1-width),z) for x,y,z in verts])
        faces=[(i,(i+1)%32,(i+1)%32+32,i+32) for i in range(32)]
    else:faces=[tuple(range(32))]
    return shape('pool',verts,faces,m)

if '--keepsakes-only' in sys.argv:
    from keepsakes import build
    root=stage
    (root/'models/heart').mkdir(parents=True,exist_ok=True)
    for key,parts in build(shape).items():
        name=key.split('/')[-1]
        path='models/'+key+'.glb'
        previous=catalog[path]
        glb(name,parts)
        rec=assets[-1]
        (root/path).parent.mkdir(parents=True,exist_ok=True)
        (root/rec['path']).replace(root/path)
        rec.update(path=path,id=previous['id'],revision=previous['revision']+int(rec['fingerprint']!=previous['fingerprint']))
        rec['meshes'][0]['identity']['id']=previous['meshes'][0]['identity']['id']
    (stage/'keepsakes.json').write_text(json.dumps(assets),encoding='utf8')
    sys.exit(0)

from heart_relics import relics
relic_parts=relics(shape,box)
if '--relics-only' in sys.argv:
    root=stage
    (root/'models/heart').mkdir(parents=True,exist_ok=True)
    for name,parts in relic_parts.items():
        previous=catalog['models/heart/'+name+'.glb']
        glb(name,parts)
        rec=assets[-1]
        assert rec['id']==previous['id'] and rec['meshes'][0]['identity']['id']==previous['meshes'][0]['identity']['id']
        rec['revision']=previous['revision']+int(rec['fingerprint']!=previous['fingerprint'])
    (stage/'relics.json').write_text(json.dumps(assets),encoding='utf8')
    sys.exit(0)

from heart_duet import build as duet
tracks=duet(shape)
if '--duet-only' in sys.argv:
    root=stage
    (root/'models/heart').mkdir(parents=True,exist_ok=True)
    for name,parts in tracks.items():
        previous=catalog['models/heart/'+name+'.glb']
        glb(name,parts)
        rec=assets[-1]
        assert rec['id']==previous['id'] and rec['meshes'][0]['identity']['id']==previous['meshes'][0]['identity']['id']
        rec['revision']=previous['revision']+int(rec['fingerprint']!=previous['fingerprint'])
    (stage/'duet.json').write_text(json.dumps(assets),encoding='utf8')
    sys.exit(0)

from heart_ascent import build as ascent
approach=ascent(shape,box,cols)
if '--ascent-only' in sys.argv:
    root=stage
    (root/'models/heart').mkdir(parents=True,exist_ok=True)
    for name,parts in approach.items():
        previous=catalog.get('models/heart/'+name+'.glb')
        glb(name,parts)
        rec=assets[-1]
        if previous is None:
            assert name=='lanterns'
            continue
        assert rec['id']==previous['id'] and rec['meshes'][0]['identity']['id']==previous['meshes'][0]['identity']['id']
        rec['revision']=previous['revision']+int(rec['fingerprint']!=previous['fingerprint'])
    (stage/'ascent.json').write_text(json.dumps(assets),encoding='utf8')
    sys.exit(0)
for name in ['threshold','steps','lanterns','clock','mirror','city']:
    bake(name,approach[name],folder='buildings' if name=='city' else 'world')
bake('reflection',[bl['Original · Reunion']],(0,16,-69.21))
for i in range(11):
    obj(f'heart-echo-{i}',None,off,folder='monsters').update(
        name=f'Fragment {i+1}',components=old['city-mage']['components'])

# Keep serialized model IDs stable across existing saves and scene bindings.
for name in ('vault','spindle'):
    bake(name,tracks[name],start=(200,0,0))['name']='Vesper sky' if name=='vault' else 'City of bells'
for i,(name,z) in enumerate([('null',1.5),('original',-1.5)]):
    bake('wheel-'+name,tracks['wheel-'+name],start=(200,.17+3.3*i,z))['name']='Sunstone causeway' if i else 'Moonstone causeway'
    actor=deepcopy(old['city-mage'])
    actor.update(key='heart-'+name,name=name.title())
    actor['transform'].update(position=[201 if i else 197,.17+3.3*i,z],rotation=[0,pi/2,0],scale=[1,1,1])
    if i:
        original=catalog['models/magician/MagicianOriginal.glb']
        actor['components'][0]['data'].update(asset_id=original['id'],model_path=original['path'],mesh_id=original['meshes'][0]['identity']['id'])
        settings=actor['components'][1]['data']['settings']
        settings['binding']['source'].update(asset_id=original['id'],expected_sha256=original['fingerprint'])
        graph=json.loads((root/'animations/cavern.animator.json').read_bytes())
        graph['states'][0]['clip']['source']=settings['binding']['source']
        path='models/heart/original.animator.json'
        data=(json.dumps(graph,indent=2)+'\n').encode()
        (root/path).write_bytes(data)
        settings['asset_id']=uid(path)
        assets.append(dict(id=uid(path),path=path,kind='animator_graph',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),dependencies=[original['id']]))
    add(actor,'player')

for name in ('arch','gap'):
    parts=tracks[name]
    model=glb(name,parts)
    for i in range(2):obj(f'heart-{name}-{i}',model,off)
for name,parts in relic_parts.items():
    bake(name,parts,start=off)

# Reprise the forest composition in a separate camera volume. Reuse the
# exact terrain, oak, distant grove, fern beds and frozen bird placements.
forest=json.loads((root/'scenes/forgotten-forest.json').read_bytes())
for e in forest['entities']:
    k=e['key']
    x,y,z=e['transform']['position']
    dx,dz=x+7.8,z+41.5
    if k in ('forest-floor','ancient-crown','forest-oak','forest-detail') or (
          k.startswith(('grove-','fern-')) and abs(dx)<16 and -16<dz<5 and (abs(dx)>3.4 or dz<0)):
        c=e['components'][0]['data']
        new=obj('heart-'+k,c['model_path'][7:-4],[400+dx,y,dz],folder='trees')
        new['transform'].update(scale=e['transform']['scale'],rotation=e['transform']['rotation'])
# The three recovered boughs in solved order, without the puzzle sensors.
for i in range(3):
    obj(f'heart-bough-{i+1}',f'forgotten-forest/Bough{i+1}',[0,1.02+.5*i,2.095],parent='heart-forest-oak')
obj('heart-bird','stillwind/Seagull2',off,.82,.48,'trees')
leaf=bl['The suspended leaf']
bake('leaf',[leaf,bl['Petiole']],xyz(center(leaf)),off)
bake('pool',[disc(1.56,.91,.055,'Indigo'),disc(1.56,.91,.061,'Ice',.017)],start=[401,0,4.5])
bake('ripple',[disc(.6,.6,0,'White',.025),disc(.42,.42,.002,'Ice',.03)],start=off)
assert len(set(e['key'] for e in entities))==len(entities)
for path,data in [(root/'scenes/heart-of-creation.json',sc),(stage/'assets.json',assets)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print('Heart',len(assets),'assets',len(entities),'entities',sum(a['bytes'] for a in assets),'bytes')

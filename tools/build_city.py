"""Bake the approved Eternal City.blend in a background Blender copy from game root."""
import bpy, json, sys, struct
from pathlib import Path
from mathutils import Vector, Matrix
from uuid import UUID, uuid5
from hashlib import sha256
from collections import defaultdict
sys.path.insert(0,str(Path.cwd()/'tools'))
from null_cloud import imported_normal

root=Path('assets')
stage=Path('target/city-bake/scene')
stage.mkdir(parents=True,exist_ok=True)
(root/'models/city').mkdir(exist_ok=True)
scene=bpy.context.scene
scene.frame_set(1)
bl=bpy.data.objects
def xyz(v):return [round(v.x,4),round(v.z,4),round(-v.y,4)]
from math import pi, atan, radians
assert scene.name.startswith('Eternal City') and scene.unit_settings.scale_length==1
sc=json.loads((root/'scenes/chapel-of-light.json').read_bytes())
catalog_path=root/'asset-catalog.json'
book=json.loads(catalog_path.read_bytes())
catalog={a['path']:a for a in book['assets']}
camera=sc['default_game_camera']
old={e['key']:e for e in sc['entities']}
entities=sc['entities']=[]
groups=sc['organization']['root_membership']={}
assets=[]
ns=UUID('fd94bb67-c207-4d27-ada0-7b66316288a4')
def uid(name):return str(uuid5(ns,name))
def add(e,folder='world'):
    entities.append(e)
    if 'parent' not in e:groups[e['key']]=folder
    return e

sc['bindings']={}
cam=add(old[camera],'player')
cam['key']=sc['default_game_camera']='city-camera'
groups.pop(camera)
groups['city-camera']='player'
cam['name']='Midnight overhead'
cam['transform'].update(position=[0,24,23],rotation=[-atan(4.),0,0])
cam['components'][0]['data']['settings']=dict(lens=dict(near=.1,far=112.,vertical_fov=radians(56)),rig=dict(mode='fixed'))
add(old['walker'],'player')['transform']['position']=[0,0,17]
sky=add(old[sc['environment']['active_sky']])
sky['components'][0]['data']['settings'].update(zenith=[.008,.017,.062],horizon=[.046,.084,.133])
# The farthest 15 m cast lies sqrt(24^2 + 21^2) metres from the rig.
# Leave that radius clear, then dissolve the distant rooftops into blue haze.
sc['environment'].update(ambient_linear=[.28,.34,.51],fog=dict(color_linear=[.053,.085,.143],base_height=6.,density=.24,height_falloff=.006,start_distance=32.))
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
    path='models/city/'+name+'.glb'
    (root/path).write_bytes(data)

    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(faces),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'city/'+name

def bake(key,parts,p=(0,0,0),start=None,folder='world'):
    assert parts,key
    return obj('city-'+key,glb(key,parts,p),start or p,folder=folder)

# Render templates are split by state. Template origins are on the road
# so the simulation can move entire assemblies with one translation.
off=[0,-100,0]
def parts(o):
    if o.instance_collection:
        for src in o.instance_collection.all_objects:
            if src.type=='MESH':
                copy=src.copy()
                copy.parent=None
                copy.matrix_world=o.matrix_world@src.matrix_world
                yield copy
    elif o.type=='MESH':
        yield o

def geom(key,objects,p=(0,0,0),start=None,folder='world'):
    return bake(key,[m for o in objects for m in parts(o)],p,start,folder)

district={int(c.name[:2]):c.objects for c in scene.collection.children if c.name[:2].isdecimal()}
for i in (0,3,10,11,12,13,14,15,21,22,23,24):
    geom('district-'+str(i),district[i],folder='buildings' if 10<=i<=15 else 'world')

# Continue the stone streets behind the framing roofs on wide screens.
for dx in (-1,0,1):
    for dz in (-1,0,1):
        if dx or dz:
            obj('city-outskirts-'+str(3*dx+dz+4),'city/district-0',[dx*68,-.09,dz*44])
# Instance the distant rooftops, reusing their geometry.
models={}
for i,o in enumerate(district[9]):
    src=o.instance_collection
    if not src:continue
    if src not in models:
        models[src]=glb('roof-'+str(len(models)),src.all_objects)
    e=obj('city-rooftop-'+str(i),models[src],xyz(o.location),yaw=o.rotation_euler.z,folder='buildings')
    e['transform']['scale']=[o.scale.x,o.scale.z,o.scale.y]

# Give the arrival lane room for the full sprint route on either side of Coal.
for e in entities:
    if e['key'].startswith('city-rooftop-'):
        p=e['transform']['position']
        if p[2]>17.8:
            p[2]=20.25 if abs(p[0])<8 else 20.0

# Outer wards reuse the eight roof meshes. Keep full streets open every
# two or three lots, facing the gate avenue and the two cross streets.
def lot(x,z,turn):
    seed=int(abs(x*11+z*17)) + (3 if x<0 else 0)
    model=(seed+int(abs(x)/6)*3+int(abs(z)/7))%8
    size=(.70 if model in (4,7) else .90) - .022*(seed%4)
    # Preserve the original instance IDs when widening the second avenue.
    actual_x={54:57.5,60.5:64}.get(abs(x),abs(x)) * (1 if x>0 else -1)
    obj(f'city-ward-{x}-{z}',f'city/roof-{model}',[actual_x,-.1,z],size,turn,folder='buildings')

outer_columns=(41,47.5,54,60.5,74,80.5)
for side in (-1,1):
    for row in (29,36,45):
        for x in (5,11.5,23.5,30,*outer_columns):
            for sign in (-1,1):
                lot(sign*x,side*row,pi if (side==1) != (row==36) else 0)
    for col in outer_columns:
        for z in (-18,-11.5,-5,5,11.5,18):
            lot(side*col,z,side*pi/2 if col in (41,54,74) else -side*pi/2)

# Lay individual staggered pavers and pale kerbs in one shared street mesh.
# No collision changes outside the playable alleys.
def streets():
    verts,faces,tones=[],[],[]
    def stone(x,z,w,d,t):
        i=len(verts)
        verts.extend([(x,-z,.045),(x,-z-d,.045),(x+w,-z-d,.045),(x+w,-z,.045)])
        faces.append([i,i+1,i+2,i+3])
        tones.append(t)
    def run(a,b,c,vertical=False):
        for j in range(8):
            edge=j in (0,7)
            width=.18 if edge else .54
            across=c-1.8 if j==0 else c+1.62 if j==7 else c-1.62+.54*(j-1)
            u=a
            while u<b-.04:
                length=min(b-u,.52 if j%2 and u==a else 1.04)
                tone=3 if edge else (int((u+70)*13)+j*7)%3
                if vertical:stone(across,u,width-.018,length-.023,tone)
                else:stone(u,across,length-.023,width-.018,tone)
                u+=length
    # Continue the Foundry and Glass side streets between the warehouse
    # fronts and their cover pads. Join each road at its kerb to avoid z-fights.
    for z in (-23.7,24.5,-40.5,40.5):
        run(-84,84,z)
    for x in (0,17.5,-17.5):
        run(-38.7,-25.5,x,True)
        run(26.3,38.7,x,True)
    for side in (-1,1):
        run(-13.2,15.1,side*25.35,True)
        run(*((10.8,23.55) if side==1 else (-23.55,-10.8)),13.3)
        for avenue in (36,52.5,69):
            for north,south in ((-38.7,-25.5),(26.3,38.7),(-21.9,22.7)):
                run(north,south,side*avenue,True)
        for left,right in ((37.8,50.7),(54.3,67.2),(70.8,84)):
            run(*((left,right) if side==1 else (-right,-left)),0)
    run(18,22.7,0,True)
    m=bpy.data.meshes.new('Staggered granite')
    m.from_pydata(verts,[],faces)
    for i,c in enumerate((.085,.104,.125,.225)):
        mat=bpy.data.materials.new(f'Worn granite {i}')
        mat.diffuse_color=(c*.9,c*.94,c,1)
        mat.node_tree.nodes.get("Principled BSDF").inputs["Base Color"].default_value=mat.diffuse_color
        m.materials.append(mat)
    for face,tone in zip(m.polygons,tones):face.material_index=tone
    bake('outer-streets',[bpy.data.objects.new('Street',m)])
streets()

for i,o in enumerate(district[1]):
    # Leave clear routes to Terra pillars and through the charge lane.
    if o.name.startswith(('Loft','Merchant')):continue
    geom('shop-'+str(i),[o],xyz(o.location),folder='buildings')['name']=o.name
geom('sign',district[16],(9,0,-.12))
geom('gate',[o for o in district[17] if not o.name.startswith(('Flame','Cinder','Heart','SM_Book'))])
geom('book',[o for o in district[17] if o.name.startswith('SM_Book')],(-1.02,0,15.12))
geom('ignis',[o for o in district[17] if o.name.startswith(('Flame','Cinder','Heart'))],(0,0,15.33))
geom('market',[o for o in district[18] if not o.name.startswith(('echo','HealthPotion','ManaPotion'))])
for prefix,key in [('HealthPotion','health'),('ManaPotion','mana')]:
    src=next(o for o in district[18] if o.name.startswith(prefix))
    x,_,z=xyz(src.location)
    geom(key,[src],(x,0,z),folder='world')

bull=[o for o in district[19] if not o.name.startswith('Charge warning') and o.type=='MESH']
pivot=(-9.87,0,-.26)
geom('bull',bull,pivot,folder='monsters')
geom('charge',[o for o in district[19] if o.name.startswith('Charge warning')],pivot,off,'monsters')
calm=[]
for o in bull:
    if o.name.startswith(('Roof plate','Chain','Ridge','Drifting slag','Hot seam','Rivet')):continue
    copy=o.copy()
    copy.data=o.data.copy()
    old_name=copy.active_material.name
    if old_name in ('Iron','Carbon','Eye','Brass'):
        copy.data.materials[0]=bpy.data.materials[dict(Iron='Bronze',Carbon='Bronze',Eye='Carbon',Brass='Porcelain')[old_name]]
    calm.append(copy)
geom('cow',calm,pivot,off,'monsters')

# Use the same animated skin and baseline animator as the Caverns.
hero=next(e for e in json.loads((root/'scenes/crystal-caverns.json').read_bytes())['entities'] if e['key']=='cavern-hero')
obj('city-mage',None,[0,0,17],scale=1.28,folder='player')['components']=hero['components']
for i,pos in enumerate([(-24.6,0,-6.2),(25.23,0,3.68)]):
    obj(f'city-echo-{i}',None,pos,scale=1.36,folder='monsters').update(name=f'Afterimage {i+1}',components=hero['components'])
for i in range(12):
    obj(f'city-print-{i}',None,[0,-120,0],folder='monsters')['name']=f'Footprint {i+1}'

obj('city-mark',None,[0,-120,0],folder='monsters')['name']='Remembered cast'

# Fill all six inactive firepits with the same dark logs.
geom('hearths',[o for o in district[4] if not o.name.startswith(('Flame','Heart','Cinder'))])
fires=[(0,6.46),(-19,3.48),(19,3.48),(-19,-4.61),(19,-4.35),(0,-6.19)]
fire=glb('fire',[o for o in district[4] if o.name.startswith(('Flame','Heart')) and o.location.x>0],(19,0,-4.35))
for i,(x,z) in enumerate(fires):
    obj(f'city-fire-{i}',fire,[x,-100,z])
    if i in [1,4]:
        wood=bl['SM_Stylized_Bonfire.001'].copy()
        wood.location=(x,-z,1.12)
        bpy.context.scene.collection.objects.link(wood)
        bpy.context.view_layer.update()
        geom('logs-'+str(i),[wood],(x,0,z))

geom('drains',[o for o in district[5] if not o.name.startswith(('Heat','Flame','Heart','Warning sparks'))])
flame=glb('jet',[o for o in district[5] if o.name.startswith(('Flame','Heart','Heat')) and o.location.x<0],(-18.9,0,-1))
warning=glb('warning',[o for o in district[5] if o.name.startswith('Warning sparks') or o.name=='Heat.002'],(19,0,-2.16))
for i,(x,z) in enumerate([(-18.9,-1),(19,1.05),(19,-2.16)]):
    obj(f'city-jet-{i}',flame,[x,-100,z])
    obj(f'city-warning-{i}',warning,[x,-100,z])

def orb(p,r,m):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=2,radius=1,location=p)
    o=bpy.context.object
    o.scale=r
    o.data.materials.append(bpy.data.materials[m])
    bpy.context.view_layer.update()
    return o

for i,(x,z) in enumerate([(-25.6,1.08),(25.6,-1.08)]):
    geom('cover-base-'+str(i),[o for o in district[25] if o.location.x*x>0],(x,0,z))
    bpy.ops.mesh.primitive_cube_add(size=1,location=(0,0,1.1))
    block=bpy.context.object
    block.scale=(1,2.4,2.2)
    block.data.materials.append(bpy.data.materials['Slate'])
    bpy.context.view_layer.update()
    crown=[block]
    for end in (-1,1):
        band=block.copy()
        band.data=block.data.copy()
        band.matrix_world=Matrix.Translation((0,.89*end,1.12))@Matrix.Diagonal((1.04,.22,2.26,1.))
        band.data.materials[0]=bpy.data.materials['Brass']
        crown.append(band)
    for o in district[25]:
        if o.name.startswith('Raise') and o.location.x*x>0:
            rune=o.copy()
            rune.matrix_world=Matrix.Translation((-x,z,2.12))@o.matrix_world
            crown.append(rune)
    geom('cover-'+str(i),crown,start=off)
geom('shadow',[orb((0,0,.14),(.67,.49,.035),'Carbon')],start=[0,0,17])
geom('shot',[orb((0,0,0),(.32,.32,.32),'Fire'),orb((0,0,.22),(.21,.21,.18),'Hot')],start=off)
geom('bolt',[orb((0,0,0),(.34,.34,.34),'Null')],start=off)
bpy.ops.mesh.primitive_torus_add(major_radius=.48,minor_radius=.062,major_segments=20,minor_segments=6,location=(0,0,.21))
ring=bpy.context.object
ring.data.materials.append(bpy.data.materials['Hot'])
geom('cursor',[ring],start=off)
lamps=[orb((o.location.x,o.location.y,2.17),(.28,.28,.42),'Fire') for o in district[18] if o.name.startswith('SM_Stylized_Lamp')]
for x in (-1,1):
    for y in (-1,1):
        for a in (8.8,10.,11.2):
            lamps.append(orb((x*a,y*6.65,4.65),(.22,.4,.08),'Hot'))
for j in range(9):
    lamps.append(orb((0,7+j*.45,.2),(.23,.18,.14),'Fire'))
geom('restored',lamps,start=off)

book['assets']=[a for a in book['assets'] if not a['path'].startswith('models/city/')]+assets
for path,data in [(root/'scenes/eternal-city.json',sc),(catalog_path,book)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print('City bake',len(assets),'assets',len(entities),'entities',sum(a['bytes'] for a in assets),'bytes')

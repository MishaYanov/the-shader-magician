"""Rebuild M4 from the approved map and the local Valley assets.
Refresh the current scene by default. --bootstrap builds the legacy base for a new working copy.
"""
import sys
from pathlib import Path
from hashlib import sha256
from math import cos, sin, tau, dist, atan2, hypot
from copy import deepcopy
from uuid import uuid5, UUID
import random, struct, re, json
import forest_props
from null_cloud import imported_normal, MIST

root=Path('assets')
stage=Path('target/mountains/forest')
if '--dress' in sys.argv: stage=Path('target/forest-dressing')
if '--dress' in sys.argv or '--bootstrap' in sys.argv:stage.mkdir(parents=True,exist_ok=True)
(root/'models/forgotten-forest').mkdir(exist_ok=True)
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
ns=UUID('94e5f738-3bba-4e53-97c4-9245c135e403')

def forest_aim(items):
    aim=next(e for e in items if e['key']=='chroma-aim')
    collider=next(c['data']['collider'] for c in aim['components'] if c['id']=='collider')
    assert collider['kind']=='oriented_box'
    aim['transform']['position'][2]=-3.10
    collider['half_extents'][2]=3.08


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
    old[key]['transform']['position']=[-4.5,1.64,39.35]
forest_aim(entities)
cam=old[camera]
cam['name']='Forgotten Forest entrance'
cam['transform']['rotation'][0]=-.085
cam['components'][0]['data']['settings']['rig']['settings']['initial_pitch']=-.085
sky=add(old[sc['environment']['active_sky']])
sky['name']='Pine haze'
sky['components'][0]['data']['settings'].update(zenith=[.13,.35,.50],horizon=[.67,.75,.76])
sc['environment'].update(ambient_linear=[.37,.42,.46],fog=dict(color_linear=[.31,.48,.54],base_height=1.5,density=.036,height_falloff=.18,start_distance=7.0))
sc['lights'][0].update(color=[1,.9,.73],intensity=1.56,direction=[-.395,-.736,-.55])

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
    interaction=dict(sensor=layer!=1,layers=layer,mask={1:4294966943,2048:1024,8192:4096}[layer])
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
    path='models/forgotten-forest/'+name+'.glb'
    (root/path).write_bytes(data)
    rec=dict(id=uid(path),path=path,kind='model',revision=1,fingerprint=sha256(data).hexdigest(),bytes=len(data),meshes=[dict(name=name,index=0,primitives=len(colors),identity=dict(id=uid(name),geometry_sha256=digest.hexdigest()))])
    assets.append(rec)
    catalog[path]=rec
    return 'forgotten-forest/'+name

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
def branch(lines,c=gold,w=.034):
    faces=[]
    for line in lines:
        for (x,y),(u,v) in zip(line,line[1:]):
            d=hypot(x-u,y-v)
            a,b=(v-y)*w/d,(x-u)*w/d
            faces.append((c,[(x+a,y+b,0),(u+a,v+b,0),(u-a,v-b,0),(x-a,y-b,0)]))
    return faces

def make_wayfinding():
    marker=glb('Waypost',forest_props.timber(False))

    # The relief has the exact journal silhouette with a separate halo.
    # A single mesh allows the pickup to remove both at once.
    aura=branch(original_shape(1),teal)
    for i in range(40):
        if i%10 in (4,5):
            continue
        a,b=tau*i/40,tau*(i+1)/40
        aura.append((teal if i%10 in (3,6) else gold,
                     [(r*cos(t),1.16*r*sin(t),.012)
                      for r,t in ((.536,a),(.565,a),(.565,b),(.536,b))]))
    for i in range(12):
        t=tau*(i+.5)/12
        x,y=.71*cos(t),.81*sin(t)
        r=.032+.021*(i%2)
        aura.append((gold if i%3 else teal,
                     [(x,y-.094,.057),(x+r,y,.057),(x,y+.094,.057),(x-r,y,.057)]))
    relief=glb('Relief',aura)

    # A tapered swipe and flecks pick up the pigment chosen by the script.
    chalk=(1.,1.,1.)
    strokes=[]
    swipe=[(-.46,-.096,.008),(-.405,-.04,.055),(-.26,-.01,.089),
           (-.11,.015,.10),(.06,.028,.084),(.22,.036,.058),(.4,.084,.019),(.45,.114,.001)]
    for (x,y,h),(u,v,k) in zip(swipe,swipe[1:]):
        strokes.append((chalk,[(x,y-h,0),(u,v-k,0),(u,v+k,0),(x,y+h,0)]))
    for x,y,w,h in [(-.42,.078,.036,.028),(-.33,.123,.019,.015),
                    (.34,-.046,.043,.032),(.42,-.074,.02,.021),
                    (-.2,-.125,.089,.012),(.27,.121,.133,.009)]:
        strokes.append((chalk,[(x+w*cos(tau*i/8),y+h*sin(tau*i/8),.004) for i in range(8)]))
    # The paint reads as a quick brush mark across the wood, below the slate.
    strokes=[(c,[(x,y*.8-.043,z) for x,y,z in face]) for c,face in strokes]
    stain=glb('Paint',strokes)

    arrows=[]
    for i,s in enumerate((-1,1,-1)):
        # Match the Grimoire tracings. The long bough leans into the trail.
        arrow=branch([[(0,-.46),(0,.31)],[(0,-.08),(s*.33,.46)],
                      [(0,-.22),(-s*.20,.08)]],gold,.043)
        arrows.append(glb('Branch'+str(i),arrow))
    return marker,relief,stain,arrows


def original_shape(i):
    sign=-1 if i==0 else 1
    shape=[[(0,-.46),(-.17,-.29),(0,-.12),(.17,-.29),(0,-.46)],[(0,-.12),(0,.47)],
           [(0,.14),(-.29*sign,.34),(-.29*sign,.46)],[(0,.01),(.23*sign,.18),(.23*sign,.31)]]
    if i==2:shape[-1]=[(0,.13),(.29,.34),(.29,.46)]
    return shape


def pass_mesh():
    slate=(.098,.171,.22)
    marble=(.54,.58,.5)
    brass=(.71,.34,.07)
    pieces=block(sand,0,-.023,-.42,1.93,.03,4.8)
    # Set a thin lit border around a faceted nine-stone arch.
    def arch(r,R,i,n,c,depth):
        a,b=(i+.018)*tau/(2*n),(i+.982)*tau/(2*n)
        edge=[(d*cos(t),2.62+d*sin(t)) for d,t in ((r,a),(R,a),(R,b),(r,b))]
        front=[(u,v,depth)for u,v in edge]
        back=[(u,v,-depth)for u,v in edge]
        return [(c,front),(c,back[::-1])]+[(c,[front[j-1],back[j-1],back[j],front[j]]) for j in range(4)]
    for i in range(9):
        pieces+=arch(2,2.65 if i==4 else 2.47,i,9,brass if i==4 else marble if i%2 else slate,.37)
        pieces+=arch(1.86,2,i,9,gold,.39)
    for side in (-1,1):
        x=2.25*side
        pieces+=pillar(slate,x,0,0,2.62,.38,.31,8)
        for y in (.23,2.38):
            pieces+=block(marble,x,y,0,.42,.2,.42)
            pieces+=block(brass,x,y+.15,0,.44,.036,.44)
        pieces+=block(gold,1.93*side,1.44,.34,.07,1.18,.06)
        for z in (1.6,3.4):
            pieces+=pillar(slate,x,z,0,.64,.32,.22,7)
            pieces+=pillar(gold,x,z,.64,.51,.16,.01,6)
    # All coordinates are local to the gate. Both routes stay on the
    # walkable disc (r=5) around the oak (r=2.2) before joining the pass.
    for sign in (-1,1):
        lane=[(0,10.4),(1.06,9.97),(2.22,9.13),(3.03,8.04),(3.26,6.68),
              (3.07,5.31),(2.14,4.34),(1.06,3.49),(0,2.45),(0,1.24),(0,0)]
        for i in range(1,len(lane)-1):
            if sign<0 and lane[i][0]==0:continue
            x,z=lane[i]
            dx=lane[i+1][0]-lane[i-1][0]
            dz=lane[i+1][1]-lane[i-1][1]
            d=hypot(dx,dz)
            dx,dz=dx/d,dz/d
            for y,w,c in ((.035,.126,slate),(.041,.077,gold)):
                for _,face in branch([[(-.37,-.13),(0,.16),(.37,-.13)]],c,w):
                    points=[(sign*(x+dx*v-dz*u),y,z+dz*v+dx*u) for u,v,_ in face]
                    pieces.append((c,points if sign>0 else points[::-1]))
        # High beacons flank the hidden arch so the turn reads at eye level.
        for x,z in [(3.84,8.41),(3.82,4.72)]:
            pieces+=pillar(slate,sign*x,z,0,1.19,.21,.14,6)
            pieces+=pillar(brass,sign*x,z,1.19,.14,.14,.27,6)
            pieces+=pillar(gold,sign*x,z,1.33,.28,.06,.20,6)
            pieces+=pillar(gold,sign*x,z,1.61,.39,.20,.005,6)
    # Mountain crest over the opening.
    for _,face in branch([[(-1.18,0),(-.63,.60),(-.33,.32),(.18,1.1),(1.18,0)],
                          [(-1.18,0),(1.18,0)]],gold,.073):
        pieces.append((gold,[(x,y+3.72,z+.45) for x,y,z in face]))
    return glb('MountainPass',pieces)


if '--dress' in sys.argv:
    for name,faces in forest_props.models(gold).items():
        glb(name,faces)
    (stage/'catalog.json').write_text(json.dumps(assets,indent=2)+'\n',encoding='utf8')
    print([(a['path'],a['bytes']) for a in assets])
    sys.exit(0)

svg=Path('.design/structure/areas/02-forest-maze.svg').read_text()
def paths(key):
    data=re.search('id="'+key+'" d="([^"]+)"',svg)[1]
    tokens=iter(re.findall(r'[MLQCS]|\d+',data))
    for token in tokens:
        pts=[complex((int(next(tokens))-525)/10,(int(next(tokens))-560)/10) for _ in range(dict(M=1,L=1,Q=2,C=3,S=2)[token])]
        if token=='M':
            line=[pts[0]]
            yield line
            continue
        if token=='S':pts.insert(0,2*line[-1]-prev)
        if len(pts)>1:prev=pts[-2]
        controls=[line[-1]]+pts
        for i in range(1,10):
            sample=controls
            while len(sample)>1:
                sample=[a+(c-a)*i/9 for a,c in zip(sample,sample[1:])]
            line.append(sample[0])
lines=list(paths('route'))+list(paths('side'))
lines.extend([[complex(-23.5,-7.9),complex(-23.5,-1.9)],[complex(-5,38),complex(-2,38)], [complex(-5,34),complex(-2,34)], [complex(-7.8,-41.5),complex(-5,-37)]])
shortcut=[complex(-7.8,-39),complex(-7.8,-33),complex(-5,-12),complex(-4,4),complex(-.5,18.1)]
tree=(-7.8,-41.5)
cabin=(-5.,38.)
forks=[(-.5,18.1),(-21.7,-5.8),(20.3,-23.2)]
sigils=[[-7.8,y,-39.43] for y in (1.02,1.52,2.02)]
def segments(lines):
    return [[round(v,3) for v in (a.real,a.imag,b.real,b.imag)] for line in lines for a,b in zip(line,line[1:])]
def table(name,ty,rows):
    return f'pub const {name}: {ty} = '+json.dumps(rows)+';\n'
def trail(lines,shade):
    faces=[]
    for j,line in enumerate(lines):
        prev=None
        for i,p in enumerate(line):
            delta=line[min(i+1,len(line)-1)]-line[max(i-1,0)]
            side=delta/abs(delta)*1j*(1.83+.12*sin(i*.81))
            pair=[(a.real,-.009+j*.0006+i*.000014,a.imag) for a in (p+side,p-side)]
            if prev:faces.append((shade,[*prev,*pair[::-1]]))
            prev=pair
    return faces

# Retain the live scene hierarchy and camera, including for the old --signs command.
if '--bootstrap' not in sys.argv:
    import missing_branch
    missing_branch.rebuild(globals())
    sys.exit(0)

rs='// Generated by tools/build_forgotten_forest.py\n'
for key,val in [('CABIN',cabin),('TREE',tree),('HORSE',[-23.5,-4.9])]:rs+=table(key,'[f32; 2]',val)
rs+=table('FORKS','[[f32; 2]; 3]',forks)+table('SIGILS','[[f32; 3]; 3]',sigils)
for key,values in [('PATH',lines),('SHORTCUT',[shortcut])]:
    rs+=f'pub const {key}: &[[f32; 4]] = &[\n'+''.join('    '+str(row)+',\n' for row in segments(values))+'];\n'
(root.parent/'gameplay/areas/forgotten-forest/forest_map2.rs').write_text(rs)

floor=block((.105,.19,.061),0,-.32,0,66,.30,66)
floor+=trail(lines,sand)
for x,z in [tree,*forks,cabin]:
    floor.append((sand,ring(x,z,.001,5.7 if (x,z)==tree else 3.45,20)))
floor.append(((.07,.34,.39),ring(33.1,-28.1,.006,5.65,20)))
ground=obj('forest-floor',glb('Earth',floor),(0,0,0))
box(ground,[66,.3,66],[0,-.3,0])
obj('forest-shortcut',glb('Shortcut',trail([shortcut],(.29,.27,.095))),(0,.025,0),interactive=True)
house=obj('woodcarver','valley/GardenHouse',[-11.6,5.195,35.6],1.5,.48,'buildings')
box(obj('cabin-walls',None,[0,0,0],parent='woodcarver'),[2.8,3.2,2.5],[0,-.27,0])
marker,relief,stain,arrows=make_wayfinding()
box(obj('relief-post',marker,[-5.45,0,37.55],1,.67,'buildings'),[.47,1.1,.42],[0,1.1,0])
obj('carved-pair',glb('CarvedPair',forest_props.carved_pair(gold)),[-5.45,0,37.55],1,.67,'buildings')
glyphs=[glb('Rune'+str(i),branch(original_shape(i),teal)) for i in range(3)]
obj('forest-relief',relief,[-5.11,1.55,37.97],1,.67,interactive=True)
obj('forest-book',glyphs[1],[-.075,.015,-.38],.114,parent=camera,interactive=True)
for i,((x,z),angle) in enumerate(zip(forks,[0,.22,-.86])):
    post=obj('waypost-'+str(i),marker,[x,0,z],1,angle,'trees')
    box(post,[.42,2,.42],[0,2,0])
    obj('waypost-canopy-'+str(i),'forestwalk/WoodSMTree01001',[x,0,z],.45,angle,'trees')
    glyph=arrows[i]
    p=[x+.54*sin(angle),1.55,z+.54*cos(angle)]
    target=obj('forest-mark-'+str(i),glyph,p,1,angle,interactive=True)
    box(target,[.42,.56,.26],layer=2048)
    obj('forest-paint-'+str(i),stain,[p[0],.99,p[2]],1,angle,interactive=True)
oak=forest_props.timber(True)
obj('forest-oak',glb('OldOak',oak),[-7.8,0,-41.5],folder='trees')
box(obj('oak-solid',None,[0,0,0],parent='forest-oak'),[1.83,4,1.83],[0,4,0])
obj('ancient-crown','forestwalk/WoodSMTree06001',[-7.8,0,-41.5],1.15,.46,'trees')
detail=forest_props.roots(True)
obj('forest-detail',glb('Bark',detail),[-7.8,0,-41.5],interactive=True)
for i,p in enumerate(sigils):
    target=obj('forest-sigil-'+str(i),glyphs[i],p,interactive=True)
    box(target,[.48,.58,.094],layer=2048)
obj('forest-roots',glb('Roots',forest_props.roots(False)),[-7.8,0,-36.5],interactive=True)
obj('forest-whistle',glb('Whistle',forest_props.whistle()),[-5,1,34],interactive=True)
obj('whistle-stump',glb('Stump',forest_props.stump()),[-5,0,34])
# Reuse the village's imported flying bird. Keep the stable limbo role for the finale.
obj('forest-swallow','stillwind/Seagull2',[-5.4,2.75,-38.9],.82,.48,interactive=True)
horse=forest_props.bay()
model=glb('Bay',horse)
box(obj('forest-horse',model,[-23.5,0,-4.9],folder='monsters',interactive=True),[.51,1,.83],[0,1,0],8192)
fallen=obj('forest-fallen',model,[-23.5,.46,-4.9],folder='monsters',interactive=True)
fallen['transform']['rotation'][2]=tau/4
obj('forest-blood',glb('Pool',[((.39,.015,.013),ring(0,0,.021,.79))]),[-23.5,0,-4.9],interactive=True)
cloud=deepcopy(old[MIST])
cloud.update(key='forest-cloud',name='Corruption',parent='forest-horse')
cloud['transform'].update(position=[0,1,0],scale=[1.18]*3)
add(cloud)
objects.append('forest-cloud')
for key,model in [('forest-hp','HealthPotion'),('forest-mana','ManaPotion')]:
    obj(key,'tutorial/'+model,[0,-120,0],interactive=True)

samples=[]
for line in lines+[shortcut]:
    for a,b in zip(line,line[1:]):
        count=max(1,int(abs(a-b)*2))
        samples.extend(a+(b-a)*i/count for i in range(count))
for x in range(-54,55,3):
    for z in range(-54,55,3):
        p=complex(x+rng.uniform(-1,1),z+rng.uniform(-1,1))
        if min(abs(p-complex(*f)) for f in forks)<3.95 or abs(p-complex(*tree))<6 or abs(p-complex(-11.6,35.6))<7 or abs(p-complex(33,-28))<6:continue
        gap=min(abs(p-q) for q in samples)
        if gap<2.25:continue
        if gap<3.2:
            species=rng.choice(['Fern','Bush01','Grass01'])
            scale=rng.uniform(.67,1.2)
            group='plants'
        else:
            species=rng.choice(['Tree01001','Tree03001','Tree06001','PineBig1001','PineMedium1001','PineSmall1001','Rock01001'])
            group='rocks' if 'Rock' in species else 'trees'
            scale=rng.uniform(.32,.55) if 'Tree' in species else rng.uniform(.81,1.23)
        obj('grove-'+str(len(entities)),'forestwalk/WoodSM'+species,[p.real,-.034,p.imag],scale,rng.random()*tau,group)
for i in range(210):
    p=rng.choice(samples)
    theta=rng.random()*tau
    p+=complex(cos(theta),sin(theta))*rng.uniform(2,3.9)
    if min(abs(p-q) for q in samples)<1.87 or abs(p-complex(*tree))<5: continue
    obj('fern-'+str(i),'forestwalk/WoodSM'+rng.choice(['Grass01','Bush01','Fern']),[p.real,-.01,p.imag],rng.uniform(.46,.81),theta,'plants')
# Leave a clear line of sight during the first arrival at the relief.
def clips_intro(e):
    if not e['key'].startswith(('grove-','fern-')): return False
    x,_,z=e['transform']['position']
    t=max(0,min(1,(z-24)/15.35))
    return 22<z<41 and abs(x-(1.5-6*t*t))<1.85
for e in list(entities):
    if clips_intro(e):
        groups.pop(e['key'],None)
        entities.remove(e)
# The restored oak opens a northbound passage. Cull after seeding so the
# original grove keys, placements and all other random draws stay unchanged.
def mountain_pass():
    for e in list(entities):
        x,_,z=e['transform']['position']
        if e['key'].startswith(('grove-','fern-')) and z<-43 and abs(x+7.8)<3.85:
            groups.pop(e['key'],None)
            entities.remove(e)
    obj('forest-pass',pass_mesh(),[-7.8,0,-48.],interactive=True)

mountain_pass()
for path,data in [(stage/'catalog.json',assets),(stage/'objects.json',objects),(root/'scenes/forgotten-forest.json',sc)]:
    path.write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
print(len(entities),'objects,',len(assets),'models',objects)

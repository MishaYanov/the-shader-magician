"""Rebuild the Missing Branch overlay without replacing unrelated scene edits."""
import json
from math import cos,sin,pi,tau
from pathlib import Path
import forest_props

def rebuild(g):
    glb,branch,ring,block,trail=(g[k] for k in ('glb','branch','ring','block','trail'))
    gold,teal,sand=g['gold'],g['teal'],g['sand']
    def stroke(lines,c=gold,w=.032):
        return branch(lines,c,w)
    def place(mesh,x=0,y=0,z=0,r=0,k=1):
        return [(c,[(x+k*(a*cos(r)-b*sin(r)),y+k*(a*sin(r)+b*cos(r)),z+k*d) for a,b,d in face]) for c,face in mesh]
    def shape(i,r,c=gold,w=.031):
        n=(0,3,20,4)[i]
        # Joined edges keep each contact continuous at viewing distance.
        def edge(j,side):
            radius=r+side*w/cos(pi/n)
            return (radius*sin(tau*j/n),radius*cos(tau*j/n),0.)
        return [(c,[edge(j,-1),edge(j,1),edge(j+1,1),edge(j+1,-1)]) for j in range(n)]
    def limb(i):
        s=1 if i==2 else -1
        return stroke([[(0,0),(.29*s,.08),(.53*s,.31)]],gold,.049)+place(shape(i,.176,gold,.041),.66*s,.415)+shape(2,.082,teal,.029)
    def sketch(missing=(),angle=0):
        # Open diamond anchors the root, even on the rotated second carving.
        art=stroke([[(0,-.395),(0,.602)]],teal,.023)+place(shape(3,.108,teal,.022),0,-.503)
        for i in (1,2,3):
            art+=place(limb(i) if i not in missing else shape(2,.065,teal,.034),0,(i-2)*.313,k=.49)
        return place(art,r=angle)
    def stone(label):
        # Flatten the face of a scanned pack boulder for a lichen-edged tablet.
        tris=forest_props.source('models/forestwalk/WoodSMRock01001')
        axes=list(zip(*(v for tri in tris for v in tri)))
        def unit(a,i):
            return (a-min(axes[i]))/(max(axes[i])-min(axes[i]))
        faces=[]
        for t in tris:
            pts=[((unit(x,0)-.5)*1.40,unit(y,1)*1.88-.15,min(.25,(unit(z,2)-.5)*1.04)) for x,y,z in t]
            faces.append(((.072,.133,.126) if max(p[1] for p in pts)>1.45 else (.065,.078,.11),pts))
        for j,s in enumerate(label):
            faces+=place(shape(int(s),.219,gold,.043),0,.83+(j-(len(label)-1)/2)*.55,.27)
        if len(label)>1:faces+=place(shape(3,.082,teal,.022),0,.17,.27)
        return faces
    scene=Path('assets/scenes/forgotten-forest.json')
    data=json.loads(scene.read_bytes())
    entities=data['entities']
    groups=data['organization']['root_membership']
    for e in list(entities):
        if e['key'].startswith(('forest-piece-','forest-stand-','memory-stone-','stand-base-')):
            entities.remove(e);groups.pop(e['key'],None)
    g.update(sc=data,entities=entities,groups=groups,objects=[])
    E={e['key']:e for e in entities}
    def update(key,model):
        m=next(c['data'] for c in E[key]['components'] if c['id']=='mesh')
        a=g['catalog']['models/'+model+'.glb']
        m.update(model_path=a['path'],asset_id=a['id'],mesh_id=a['meshes'][0]['identity']['id'])
    for j,art in enumerate([sketch((2,)),sketch((3,),pi/2),sketch((1,3))]):
        update('forest-mark-'+str(j),glb('Branch'+str(j),art))
    update('forest-book',glb('Original',sketch()))
    halo=[]
    for i in range(36):
        a,b=i*tau/36,(i+.75)*tau/36
        halo.append((gold if i%3 else teal,[(r*cos(t),1.19*r*sin(t),.006) for r,t in ((.62,a),(.658,a),(.658,b),(.62,b))]))
    update('forest-relief',glb('Relief',sketch()+halo))
    layout=json.loads(Path('tools/forest_layout.json').read_bytes())
    stones={}
    for j,(x,z,yaw,label) in enumerate(layout['stones']):
        if label not in stones:stones[label]=glb('Memory'+label,stone(label))
        model=stones[label]
        g['obj']('memory-stone-'+str(j),model,[x,0,z],1,yaw,'rocks')
    update('forest-detail',glb('Bark',forest_props.roots(True)))
    stands=[(-5.68,-40.24),(-11.75,-38.55),(-9.52,-38.84)]
    E['forest-roots']['transform']['position'][2]=-35.1
    for j,(x,z) in enumerate(stands):
        n=str(j+1)
        e=E['forest-sigil-'+str(j)]
        e['transform']['position']=[-7.8,1.02+j*.50,-39.43]
        next(c['data']['collider'] for c in e['components'] if c['id']=='collider')['half_extents']=[.26,.18,.07]
        socket=stroke([[(0,-.37),(0,.37)]],teal,.043)+shape(2,.168,teal,.025)
        if not j:socket+=place(shape(3,.191,teal,.037),0,-.56)
        update(e['key'],glb('Socket'+n,place(socket,k=.50/.74)))
        stand=g['obj']('forest-stand-'+n,None,[x,1.2,z],interactive=True)
        g['box'](stand,[.24,.28,.1],layer=2048)
        g['obj']('forest-piece-'+n,glb('Bough'+n,place(limb(j+1),z=.04,k=.69)),[x,1.2,z],interactive=True)
        g['obj']('stand-base-'+n,'forgotten-forest/Stump',[x,0,z],1.0)
    # Curves sampled from Blender drive both trail and movement footprint.
    lines=list(g['paths']('route'))+[[complex(x,z) for x,z in L] for L in layout['loops']]+g['lines'][-4:]
    seg=g['segments'](lines)
    path=Path('gameplay/areas/forgotten-forest/forest_map2.rs')
    src=path.read_text().split('pub const LANDMARKS:')[0]
    points=stands+[(float(x),float(z)) for x,z,*_ in layout['stones']]
    src+='pub const LANDMARKS: &[[f32; 2]] = &'+json.dumps(points)+';\n'
    a=src.index('\n',src.index('pub const PATH:'))+1
    path.write_text(src[:a]+''.join('    '+str(row)+',\n' for row in seg)+src[src.index('];',a):],newline='\n')
    floor=block((.105,.19,.061),0,-.32,0,66,.30,66)+trail(lines,sand)
    for x,z in [g['tree'],*g['forks'],g['cabin']]:
        floor.append((sand,ring(x,z,.001,5.7 if (x,z)==g['tree'] else 3.45,24)))
    floor.append(((.07,.34,.39),ring(33.1,-28.1,.006,5.65,20)))
    update('forest-floor',glb('Earth',floor))
    samples=[p for line in lines for p in line]
    for e in list(entities):
        if not e['key'].startswith(('grove-','fern-')):continue
        x,_,z=e['transform']['position']
        if min(abs(complex(x,z)-p) for p in samples)<2.04 or any(abs(complex(x-a,z-b))<1.15 for a,b,*_ in layout['stones']):
            entities.remove(e);groups.pop(e['key'],None)
    def save(path,d):
        path.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n',encoding='utf8',newline='\n')
    # Materialize the same pack UVs as the campaign after every rebuild.
    from texture_ground import bake
    earth=next(r for r in g['assets'] if r['path'].endswith('/Earth.glb'))
    bake(Path('assets')/earth['path'],earth,[0,0,0])
    manifest=Path('assets/asset-catalog.json')
    index=json.loads(manifest.read_bytes())
    current={r['path']:r for r in index['assets']}
    for a in g['assets']:
        old=current.get(a['path'])
        if old is None:index['assets'].append(a)
        else:
            assert old['id']==a['id']
            a['revision']=old['revision']+int(old['fingerprint']!=a['fingerprint'])
            old.update(a)
    save(manifest,index)
    save(scene,data)
    project=Path('project.json')
    d=json.loads(project.read_bytes())
    keys=d['gameplay_settings']['objects']
    keys.extend(k for k in g['objects'] if k not in keys)
    save(project,d)

"""Bake the campaign's planted ground edges and lighting into the game project.
Run from the game root with python -B tools/landscape.py [--install].
"""
import argparse
from collections import defaultdict
from copy import deepcopy
from hashlib import sha256
import json
from math import hypot
from pathlib import Path
from uuid import UUID, uuid5

from art_pass import Mesh, unit
import landscape_embers as embers
import landscape_groves as groves
import landscape_heights as heights
import heart_procession

ROOT = Path('assets')
STAGE = Path('target/wildlight/bake')
PREFIX = 'models/landscape/'
NAMESPACE = UUID('41337980-4daf-454a-8cdd-6aa91b6caaba')

# Linear RGB. Keep the valley neutral, and let the chapel script control sunrise.
# Scene, author, ambient, high sky, horizon, mist, fog density, sun direction, sun color, power.
REGIONS = [
 ('colorless-valley', groves.valley, (.224,.231,.244), (.08,.085,.108), (.51,.51,.52),
  (.34,.38,.49), .034, (-.58,-.59,.45), (1.,.99,.975), 1.26),
 ('forgotten-forest', groves.forest, (.185,.28,.304), (.034,.177,.245), (.78,.615,.37),
  (.12,.37,.375), .049, (-.64,-.52,.47), (1.,.763,.43), 1.84),
 ('hollow-mountains', heights.mountains, (.28,.345,.48), (.033,.084,.25), (.56,.363,.38),
  (.137,.271,.539), .067, (-.57,-.67,.42), (1.,.706,.452), 1.53),
 ('chapel-of-light', heights.chapel, (.115,.146,.285), (.013,.016,.129), (.324,.17,.289),
  (.132,.135,.35), .021, None, None, None),
 ('crystal-caverns', embers.caverns, (.173,.231,.437), (.019,.008,.072), (.085,.039,.214),
  (.066,.054,.241), .039, (-.355,-.775,-.53), (.517,.895,1.), 1.24),
 ('mirror-lake', heights.lake, (.101,.148,.303), (.008,.011,.067), (.131,.264,.526),
  (.049,.095,.227), .02, (-.84,-.412,-.312), (.48,.74,1.), .93),
 ('eternal-city', embers.city, (.109,.153,.323), (.026,.008,.05), (.18,.059,.117),
  (.045,.065,.17), .224, (-.633,-.666,.395), (.44,.56,1.), .84),
 ('heart-of-creation', embers.ascent, (.213,.249,.405), (.041,.009,.112), (.172,.098,.244),
  (.111,.066,.239), .022, (.562,-.59,-.575), (.754,.864,1.), 1.27),
]


def data(doc):
    return (json.dumps(doc,indent=2,ensure_ascii=False,allow_nan=False)+'\n').encode()


def fresh(name):
    m=Mesh.__new__(Mesh)
    m.tris=[]
    m.name=name
    m.materials={}
    m.doc=dict(asset=dict(version='2.0'), scene=0, scenes=[dict(nodes=[0])],
               nodes=[dict(mesh=0)],meshes=[dict(name=name)])
    return m


def bundles(name, bake):
    src=fresh(name)
    bake(src)
    batches=defaultdict(list)
    for triangle in src.tris:
        xyz=triangle[1:]
        x,_,z=[sum(a)/3 for a in zip(*xyz)]
        if name == 'colorless-valley':
            # The existing Chroma sensors resolve concentric groups of plants.
            tag=next(t for t in (5,9,14,20,27,34,39) if min(39,hypot(x,z))<=t)
        elif name=='crystal-caverns':
            tag=max(0,int(x//54))
        elif name=='heart-of-creation':
            tag=int(x>100)
        elif name in ('forgotten-forest','chapel-of-light'):
            tag=int((z+60)//30)
        else:
            tag=0
        batches[tag].append(triangle)
    for tag,tris in sorted(batches.items()):
        m=fresh(f'{name}-{tag}')
        m.tris=tris
        m.materials=src.materials
        yield m,tag


def chroma(scene, key, tag):
    entities=scene['entities']
    sensors={int(e['name'].split()[-1]):e['key'] for e in entities
             if e['name'].startswith('Woodland wave ')}
    template=deepcopy(next(c for e in entities for c in e.get('components',[])
                           if c['data']['kind']=='native_behavior' and
                           c['data']['behavior']['definition']['initial']=='gray'))
    state=template['data']['behavior']['definition']
    if tag in sensors:
        sensor=sensors[tag]
    else:
        sensor=f'landscape-reach-{tag}'
        reach=deepcopy(next(e for e in entities if e['key']==sensors[39]))
        reach.update(key=sensor,name=f'Garden wave {tag}',parent=key)
        reach['transform']['position']=[tag+1,-94.5,.5]
        entities.append(reach)
    state['inputs'][0]['sensor']=sensor
    for phase in state['states']:
        for command in phase['on_enter']:
            command['entity']=key
    return template


def register(catalog,m,scene,tag):
    raw,count,digest,n=m.encode()
    path=PREFIX+m.name+'.glb'
    out=STAGE/path
    out.parent.mkdir(exist_ok=True,parents=True)
    out.write_bytes(raw)
    old=catalog.get(path)
    key='bank-'+m.name
    model_id=str(uuid5(NAMESPACE,path))
    mesh_id=str(uuid5(NAMESPACE,m.name))
    if old:
        assert old['id']==model_id and old['meshes'][0]['identity']['id']==mesh_id
        assert sha256((ROOT/path).read_bytes()).hexdigest()==old['fingerprint']
    fingerprint=sha256(raw).hexdigest()
    revision=old['revision']+int(fingerprint!=old['fingerprint']) if old else 1
    catalog[path]=dict(id=model_id,path=path,kind='model',revision=revision,
        fingerprint=fingerprint,bytes=len(raw),meshes=[dict(name=m.name,index=0,
        primitives=count,identity=dict(id=mesh_id,geometry_sha256=digest))])
    component=dict(kind='mesh_renderer',model_path=path,asset_id=model_id,mesh_index=0,mesh_id=mesh_id)
    entity=dict(key=key,name=m.name.replace('-',' ').title()+' • Ground cover',
                transform=dict(position=[0,0,0],rotation=[0,0,0],scale=[1,1,1]),
                components=[dict(id='mesh',enabled=True,schema_version=1,data=component)])
    scene['entities'].append(entity)
    scene['organization']['root_membership'][key]='world'
    if m.name.startswith('colorless-valley-'):
        entity['components'].append(chroma(scene,key,tag))
    print(m.name,n,'triangles',count,'materials')
    return path


def refine(path, expected, bake, catalog, install):
    target=ROOT/path
    source=Path('authoring/art-pass/originals')/path
    original=(source if source.exists() else target).read_bytes()
    if sha256(original).hexdigest()!=expected:
        raise ValueError(f'Restore the authored {path} before refining it')
    raw,count,geometry=bake(original)
    entry=catalog[path]
    previous=sha256(target.read_bytes()).hexdigest()
    assert previous==entry['fingerprint'] and len(entry['meshes'])==1
    if not source.exists() and install:
        source.parent.mkdir(parents=True,exist_ok=True)
        source.write_bytes(original)
    digest=sha256(raw).hexdigest()
    entry.update(fingerprint=digest,bytes=len(raw),revision=entry['revision']+int(previous!=digest))
    entry['meshes'][0]['primitives']=count
    entry['meshes'][0]['identity']['geometry_sha256']=geometry
    (STAGE/path).parent.mkdir(exist_ok=True,parents=True)
    (STAGE/path).write_bytes(raw)
    return path


def accents(scene,name):
    # Bounded local pools. Reserve slots for casting, glow pickups and combat.
    amber=(1.,.396,.082)
    ice=(.15,.735,1.)
    pearl=(.61,.38,1.)
    mint=(.185,1.,.65)
    lamps={
        'forgotten-forest':[
            ((-4.71,1.4,38.6),mint,2.8,4.),
            ((.6,2.7,19.57),amber,4.8,6.),
            ((-21.3,2.7,-5.15),amber,5.8,6.),
            ((20.45,2.65,-22.),amber,4.8,6.),
            ((-7.87,2.6,-38.35),mint,5.0,5.7)],
        'hollow-mountains':[
            ((5.43,4.44,41.36),amber,7.5,5.25),
            ((28.4,16.,-30.35),amber,6.4,6.2)],
        'crystal-caverns':[((x,-.59,1.97),mint,2.79,3.36) for x in (1.85,8.4,34.25,92.6)],
        'eternal-city':[
            ((x,1.95,z),amber,5.8,5.1) for x,z in
            [(-2.48,14.13),(2.48,14.13),(-8.15,5.42),(8.15,5.42),(-14.92,-5.3),(14.92,-5.3)]],
        'heart-of-creation':[
            ((side*4.48,d*.25+1.43,-d),ice if d%32==0 else pearl,6.2,6.3)
            for d in (0,16,32,48,64) for side in (-1,1)]+[
            ((400.,2.31,3.45),(1.,.624,.219),4.85,5.2),
            ((401.,.78,4.45),mint,1.22,2.75)],
    }.get(name,[])
    scene['entities']=[e for e in scene['entities'] if not e['key'].startswith('landscape-light-')]
    for i,(pos,color,power,radius) in enumerate(lamps):
        key=f'landscape-light-{i}'
        settings=dict(kind='point',color=color,intensity=power,range=radius)
        scene['entities'].append(dict(key=key,name=f'Light pool {i+1}',
            transform=dict(position=pos,rotation=[0,0,0],scale=[1,1,1]),
            components=[dict(id='light',schema_version=1,enabled=True,data=dict(kind='light',settings=settings))]))
        scene['organization']['root_membership'][key]='world'
    total=len(scene['lights'])+sum(c['data']['kind']=='light' for e in scene['entities']
                                  for c in e.get('components',[]))
    assert total<=16,(name,total)


def main(install):
    book=json.loads((ROOT/'asset-catalog.json').read_bytes())
    catalog={r['path']:r for r in book['assets']}
    import landscape_meadow
    import landscape_summits
    files=[
        refine('models/chapel/meadow.glb',
               'a1cf4138ddd4817cd4c6ce785d89eddc10e27bbea08cc4d25f668f2937ee6d33',
               landscape_meadow.refine, catalog, install),
        refine('models/hollow-mountains/Ridge02_10_10.glb',
               'b0f27ea0b806355415ccb192338984de0920180cd9459426da7c5817cb2b6185',
               landscape_summits.refine, catalog, install),
    ]
    for name,author,ambient,high,horizon,mist,density,sun,rgb,power in REGIONS:
        path='scenes/'+name+'.json'
        scene=json.loads((ROOT/path).read_bytes())
        env=scene['environment']
        env['ambient_linear']=ambient
        env['fog'].update(color_linear=mist,density=density)
        sky=next(e for e in scene['entities'] if e['key']==env['active_sky'])
        sky['components'][0]['data']['settings'].update(zenith=high,horizon=horizon)
        if sun:
            light=next(l for l in scene['lights'] if l['kind']=='directional')
            light.update(color=rgb,intensity=power,direction=[round(v,6) for v in unit(sun)])
        scene['entities']=[e for e in scene['entities']
                           if not e['key'].startswith(('bank-'+name+'-','bank-reunion-','landscape-reach-'))]
        for mesh,tag in bundles(name,author):
            files.append(register(catalog,mesh,scene,tag))
        if name=='heart-of-creation':
            for mesh,tag in bundles('reunion',groves.heart):
                files.append(register(catalog,mesh,scene,tag))
        accents(scene,name)
        if name=='heart-of-creation':
            scene['entities']=[e for e in scene['entities'] if not e['key'].startswith('heart-procession-')]
            membership=scene['organization']['root_membership']
            for key in list(membership):
                if key.startswith('heart-procession-'):
                    del membership[key]
            heart_procession.dress(scene,catalog)
        if name=='eternal-city':
            # Keep the workshop props above the foundation layer on repeat bakes.
            scene['entities'].sort(key=lambda e:e['key'].startswith(('city-market-', 'city-lantern-')))
        keys={e['key'] for e in scene['entities']}
        assert len(keys)==len(scene['entities'])
        assert all(e['parent'] in keys for e in scene['entities'] if 'parent' in e)
        (STAGE/path).parent.mkdir(parents=True,exist_ok=True)
        (STAGE/path).write_bytes(data(scene))
        files.append(path)
    book['assets']=list(catalog.values())
    (STAGE/'asset-catalog.json').write_bytes(data(book))
    files.append('asset-catalog.json')
    changed=0
    for path in files:
        encoded=(STAGE/path).read_bytes()
        target=ROOT/path
        if not target.exists() or target.read_bytes()!=encoded:
            changed+=1
            if install:
                target.parent.mkdir(parents=True,exist_ok=True)
                target.write_bytes(encoded)
    print(changed,'changed files', 'installed' if install else 'staged')


if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--install',action='store_true')
    main(parser.parse_args().install)

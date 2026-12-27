"""Reuse the private Stylized Village library for the Eternal City.

Run after build_city and landscape. Without --install this only validates
the inputs and prints the resulting change set.
"""
import argparse
from hashlib import sha256
from uuid import uuid5
from landscape import data, NAMESPACE
from null_cloud import imported_normal
from pathlib import Path
import json,struct
names={'lanterns':['SM_Stylized_Lamp_A','SM_Window_03'],'market':['SM_Chimney','SM_Stylized_Food_Bread','SM_Stylized_Table_A','SM_Stylized_Hammer','SM_Slylized_Wheel','SM_Pot3']}
def find(stem):
 files=list(Path('assets/library').glob('**/stylized-village/'+stem+'.glb'))
 assert len(files)==1,(stem,files)
 return files[0]
def read(file):
 data=file.read_bytes()
 n=struct.unpack_from('<I',data,12)[0]
 doc=json.loads(data[20:20+n])
 return doc,data[28+n:]

ROOT=Path('assets')
SCENE=ROOT/'scenes/eternal-city.json'
BOOK=ROOT/'asset-catalog.json'


def geometry(doc, blob, mesh):
    def unpack(index):
        a=doc['accessors'][index]
        v=doc['bufferViews'][a['bufferView']]
        fmt='<'+{'SCALAR':'', 'VEC2':'2', 'VEC3':'3'}[a['type']]+{5121:'B',5123:'H',5125:'I',5126:'f'}[a['componentType']]
        start=v.get('byteOffset',0)+a.get('byteOffset',0)
        stride=v.get('byteStride',struct.calcsize(fmt))
        for i in range(a['count']):
            yield struct.unpack_from(fmt,blob,start+i*stride)
    h=sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(mesh['primitives'])))
    for p in mesh['primitives']:
        a=p['attributes']
        h.update(struct.pack('<Q',doc['accessors'][a['POSITION']]['count']))
        rows=[unpack(a[k]) for k in ('POSITION','TEXCOORD_0','NORMAL')]
        for pos,uv,normal in zip(*rows,strict=True):
            h.update(struct.pack('<8f',*pos,*uv,*imported_normal(normal)))
        ix=[i for i, in unpack(p['indices'])]
        h.update(struct.pack('<Q',len(ix)))
        h.update(struct.pack('<%dI'%len(ix),*ix))
    return h.hexdigest()


def resources(catalog, output):
    for folder, stems in names.items():
        for stem in stems:
            source=find(stem)
            path='models/city/'+source.name
            role='models/city/'+folder+'/'+source.name
            raw=source.read_bytes()
            doc, blob=read(source)
            assert len(doc['meshes'])==1 and not any('uri' in x for x in doc['images'])
            mesh=doc['meshes'][0]
            uid=str(uuid5(NAMESPACE,role))
            fingerprint=sha256(raw).hexdigest()
            old=catalog.get(path)
            if old:
                assert old['id']==uid and old['fingerprint']==fingerprint, path
            if (ROOT/path).exists():
                assert (ROOT/path).read_bytes()==raw, path
            record=dict(id=uid,path=path,kind='model',revision=1,fingerprint=fingerprint,bytes=len(raw),
                        meshes=[dict(index=0,name=mesh['name'],primitives=len(mesh['primitives']),
                                identity=dict(id=str(uuid5(NAMESPACE,role+'#0')),geometry_sha256=geometry(doc,blob,mesh)))])
            catalog[path]=record
            output[ROOT/path]=raw


def sites(lanterns, market):
    # The native host draws the light around the dressed props. Coordinates
    # are generated together with the scene so a moved fixture stays aligned.
    s=['// Generated from the market and lantern placements by tools/city_lamplight.py.']
    s.append('pub(super) const LAMPS: &[[f32; 3]] = &[')
    for xyz in lanterns.CENTERS:
        s.append('    '+str([round(float(a),4) for a in xyz])+',')
    s.append('];')
    s.append('pub(super) const FLUES: &[(i32, [f32; 3])] = &[')
    for i,xyz in zip(market.CHIMNEY_WORKS,market.CHIMNEYS,strict=True):
        s.append('    ('+str(i)+', '+str([round(float(a),4) for a in xyz])+'),')
    return ('\n'.join(s)+'\n];\n').encode()


def arrange(scene, catalog, output):
    import city_market, city_lanterns
    entries=scene['entities']
    members=scene['organization']['root_membership']
    for e in entries[:]:
        if e['key'].startswith(('city-market-', 'city-lantern-')):
            entries.remove(e)
            members.pop(e['key'],None)
    # Preserve the script's transform anchor. The old combined glowing dots
    # are superseded by physical lamp housings and the staged light reveal.
    marker=next(e for e in entries if e['key']=='city-restored')
    marker['components']=[c for c in marker['components'] if c['data'].get('model_path')!='models/city/restored.glb']
    city_market.dress(scene,catalog)
    city_lanterns.dress(scene,catalog)
    output[Path('native/src/scene_rendering/immersion/lamplight/sites.rs')]=sites(city_lanterns, city_market)
    keys={e['key'] for e in entries}
    assert len(keys)==len(entries)
    for e in entries:
        if e['key'].startswith(('city-lantern-', 'city-market-')):
            assert e.get('parent') in keys or e['key'] in members
            for c in e['components']:
                d=c['data']
                item=catalog[d['model_path']]
                assert d['kind']=='mesh_renderer' and item['id']==d['asset_id']
                assert item['meshes'][d['mesh_index']]['identity']['id']==d['mesh_id']
    print('Market and lanterns',sum(k.startswith(('city-market-', 'city-lantern-')) for k in keys))
    output[SCENE]=data(scene)


def main(install):
    book=json.loads(BOOK.read_bytes())
    catalog={a['path']:a for a in book['assets']}
    output={}
    resources(catalog,output)
    arrange(json.loads(SCENE.read_bytes()),catalog,output)
    book['assets']=list(catalog.values())
    output[BOOK]=data(book)
    changes=[p for p,b in output.items() if not p.exists() or p.read_bytes()!=b]
    for p in changes:
        if install:
            p.parent.mkdir(exist_ok=True,parents=True)
            p.write_bytes(output[p])
    print(len(changes),'files','updated' if install else 'would change')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--install',action='store_true')
    main(parser.parse_args().install)

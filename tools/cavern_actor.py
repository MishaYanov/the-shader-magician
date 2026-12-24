"""Register the side-view skinned magician and the native blend's base pose."""
import hashlib
import json
from pathlib import Path
import struct

ASSETS = Path(__file__).resolve().parents[1] / 'assets'
GRAPH_ID = '9c649f64-5f5e-45e7-a6a0-10923b18fb52'
GRAPH_PATH = 'animations/cavern.animator.json'


def actor(catalog):
    assets = catalog['assets']
    model = next(a for a in assets if a['path'] == 'models/magician/MagicianNull.glb')
    raw = (ASSETS / model['path']).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == model['fingerprint']
    gltf = json.loads(raw[20:20 + struct.unpack_from('<I', raw, 12)[0]])
    node = next(i for i, n in enumerate(gltf['nodes']) if n.get('mesh') == 0)
    source = dict(asset_id=model['id'], expected_sha256=model['fingerprint'],
                  scene_index=gltf['scene'], mesh_node=node, skin_index=gltf['nodes'][node]['skin'])
    binding = dict(kind='imported', source=source)
    index = next(i for i, clip in enumerate(gltf['animations']) if clip['name'] == 'Idle')
    idle = dict(id='idle', name='Idle', clip=dict(**binding, clip_index=index), looping=True)
    graph = dict(schema_version=1, entry='idle', states=[idle], parameters=[], transitions=[])
    payload = (json.dumps(graph, indent=2) + '\n').encode()
    (ASSETS / GRAPH_PATH).write_bytes(payload)
    record = dict(id=GRAPH_ID, path=GRAPH_PATH, kind='animator_graph', revision=1,
                  fingerprint=hashlib.sha256(payload).hexdigest(), bytes=len(payload),
                  dependencies=[model['id']])
    assets[:] = [a for a in assets if a['id'] != GRAPH_ID] + [record]
    mesh = dict(kind='mesh_renderer', asset_id=model['id'], model_path=model['path'],
                mesh_id=model['meshes'][0]['identity']['id'], mesh_index=0)
    anim = dict(kind='animator', settings=dict(asset_id=GRAPH_ID, binding=binding))
    return dict(key='cavern-hero', name='Magician | Velora',
                transform=dict(position=[1, 0, 0], rotation=[0, 1.5707963, 0], scale=[1, 1, 1]),
                components=[dict(id=key, schema_version=1, enabled=True, data=data)
                            for key, data in [('mesh', mesh), ('animator', anim)]])

"""Bind Mirror Lake's authored lake surface to the standard planar reflection pass."""
import json
from pathlib import Path
from hashlib import sha256
from uuid import UUID, uuid5


def bind_lake(root, book, sc):
    path = 'materials/lake.material.json'
    data = (root/path).read_bytes()
    fingerprint = sha256(data).hexdigest()
    entry = next((e for e in book['assets'] if e['path'] == path), None)
    if entry is None:
        identity = uuid5(UUID('319ced26-f74a-4b3e-8f35-4aac7102797e'), path)
        entry = dict(id=str(identity), path=path, kind='material', revision=1)
        book['assets'].append(entry)
    elif entry['fingerprint'] != fingerprint:
        entry['revision'] += 1
    entry.update(bytes=len(data), fingerprint=fingerprint)
    lake = next(e for e in sc['entities'] if e['key'] == 'lake-water')
    mesh = next(c['data'] for c in lake['components'] if c['id'] == 'mesh')
    mesh['material'] = dict(base_color_factor=[1, 1, 1, 1], binding=dict(asset_id=entry['id'], overrides={}))


if __name__ == '__main__':
    root = Path('assets')
    scene = root/'scenes/mirror-lake.json'
    catalog = root/'asset-catalog.json'
    sc = json.loads(scene.read_bytes())
    book = json.loads(catalog.read_bytes())
    bind_lake(root, book, sc)
    for path, data in [(scene, sc), (catalog, book)]:
        path.write_text(json.dumps(data, indent=2, ensure_ascii=False)+'\n', encoding='utf8', newline='\n')

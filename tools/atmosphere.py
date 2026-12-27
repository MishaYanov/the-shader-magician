"""Bake seamless falloff masks and bind them as disabled project emitter templates.
The native host samples these same textures for the transient scene particles.
Run after regenerating any region. Keep every path relative to the game project.
"""
import hashlib
import json
import math
from pathlib import Path
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1] / 'assets'
MASKS = {
    'radiance': 'eda269a4-36fe-48bb-94db-444b86a5bf71',
    'vapour': 'ab567cce-fb74-4475-b5fa-c3cd0415e3e3',
}
REGIONS = ('chapel-of-light', 'colorless-valley', 'forgotten-forest', 'hollow-mountains',
           'crystal-caverns', 'mirror-lake', 'eternal-city', 'heart-of-creation')


def png(name):
    def chunk(tag, data):
        return struct.pack('>I', len(data)) + tag + data + struct.pack('>I', zlib.crc32(tag + data))

    height = 64 if name == 'radiance' else 72
    width = 64 if name == 'radiance' else 192
    rows = bytearray()
    for j in range(height):
        rows.append(0)
        for i in range(width):
            x, y = 2*i/(width-1)-1, 2*j/(height-1)-1
            if name == 'vapour':
                # Three spatial frequencies break up the edge of a broad bank.
                offset = sum(math.sin(x*n + y*3)/n for n in (7, 13, 31))
                r2 = x*x + (y + offset*(1-y*y))**2
                alpha = max(0, 1-r2)**2 * (.85+.15*math.sin(12*x + math.sin(9*y)))
            else:
                r2 = x*x+y*y
                alpha = max(0, 1-r2)**2/(1+3*r2)
            rows.extend((255,255,255,round(255*alpha)))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB',width,height,8,6,0,0,0))
            + chunk(b'IDAT',zlib.compress(rows,9)) + chunk(b'IEND',b''))


def save(path, value):
    path.write_text(json.dumps(value,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')


def main():
    catalog = ROOT/'asset-catalog.json'
    data = json.loads(catalog.read_bytes())
    records = {e['id']: e for e in data['assets']}
    for name, uid in MASKS.items():
        path = ROOT/'effects'/(name+'.png')
        path.parent.mkdir(exist_ok=True)
        image = png(name)
        path.write_bytes(image)
        digest = hashlib.sha256(image).hexdigest()
        old = records.get(uid, {})
        records[uid] = dict(id=uid,path=path.relative_to(ROOT).as_posix(),kind='texture',
                            revision=old.get('revision',0)+int(old.get('fingerprint')!=digest),
                            fingerprint=digest,bytes=len(image))
    save(catalog,dict(data,assets=list(records.values())))
    bind_regions()


def bind_regions():
    # Disabled templates declare the textures that the game host also samples
    # directly. Chapter-only exports cannot inherit them from the first map.
    for region in REGIONS:
        file = ROOT/'scenes'/(region+'.json')
        scene = json.loads(file.read_bytes())
        entities = {e['key']:e for e in scene['entities']}
        for name, uid in MASKS.items():
            key = 'air-'+name
            if key in entities:
                continue
            settings = dict(rate_per_second=1.,lifetime_seconds=1.,speed=0.,spread_degrees=0.,
                            gravity=0.,size=1.,color=[1.,1.,1.],seed=1,sprite_asset_id=uid,sprite_blend='alpha')
            entities[key] = dict(key=key,name='Atmosphere '+name,
                transform=dict(position=[0,0,0],rotation=[0,0,0],scale=[1,1,1]),
                components=[dict(id='air',schema_version=1,enabled=False,data=dict(kind='particle_emitter',settings=settings))])
            scene['organization']['root_membership'][key]='world'
        if len(entities) != len(scene["entities"]):
            save(file,dict(scene,entities=list(entities.values())))


if __name__ == '__main__':
    main()

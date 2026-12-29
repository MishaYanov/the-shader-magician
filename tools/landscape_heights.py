"""Grounded alpine crevices, pilgrim meadow and moonlit shallows.

Read the baked terrain triangles to place decorative ground cover. Keep
collision, puzzle motion and engine-specific scene components separate.
"""

import json
from collections import defaultdict
from math import cos, floor, hypot, sin, tau
from pathlib import Path
from random import Random
import struct


class Ground:
    """Index upward terrain samples by two-metre cells in world space."""

    def __init__(self):
        self.cells = defaultdict(list)

    def add(self, path, include, offset=(0, 0, 0)):
        self.add_mesh(Path('assets', path).read_bytes(), include, offset)

    def add_mesh(self, data, include, offset=(0, 0, 0)):
        size = struct.unpack_from('<I', data, 12)[0]
        doc = json.loads(data[20:20+size])

        def values(index, fmt):
            a = doc['accessors'][index]
            view = doc['bufferViews'][a['bufferView']]
            start = 28 + size + view.get('byteOffset', 0) + a.get('byteOffset', 0)
            width = struct.calcsize(fmt)
            assert view.get('byteStride', width) == width
            return struct.iter_unpack(fmt, memoryview(data)[start:start + width*a['count']])

        dx, dy, dz = offset
        for p in doc['meshes'][0]['primitives']:
            name = doc['materials'][p['material']]['name']
            if not include(name):
                continue
            pts = [(x+dx, y+dy, z+dz) for x, y, z in values(p['attributes']['POSITION'], '<fff')]
            assert doc['accessors'][p['indices']]['componentType'] == 5125
            indices = values(p['indices'], '<I')
            for (i,), (j,), (k,) in zip(indices, indices, indices):
                (x, y, z), (a, b, c), (u, v, w) = pts[i], pts[j], pts[k]
                det = (a-x)*(w-z) - (c-z)*(u-x)
                if abs(det) < 1e-7:
                    continue
                tx = ((b-y)*(w-z) - (v-y)*(c-z))/det
                tz = ((v-y)*(a-x) - (b-y)*(u-x))/det
                if tx*tx + tz*tz > 1.7:
                    continue
                tri = x, y, z, (w-z)/det, (x-u)/det, (z-c)/det, (a-x)/det, tx, tz, name
                for ix in range(floor(min(x, a, u)/2), floor(max(x, a, u)/2)+1):
                    for iz in range(floor(min(z, c, w)/2), floor(max(z, c, w)/2)+1):
                        self.cells[ix, iz].append(tri)

    def at(self, x, z, low=-100, high=100):
        best = None
        for a, b, c, i, j, k, l, tx, tz, name in self.cells.get((floor(x/2), floor(z/2)), ()):
            u, v = x-a, z-c
            f, g = i*u+j*v, k*u+l*v
            if f >= 0 and g >= 0 and f+g <= 1:
                y = b + tx*u + tz*v
                if low <= y <= high:
                    low = y
                    best = (y, name)
        return best


def mountain_ground():
    terrain = Ground()
    scene = json.loads(Path('assets/scenes/hollow-mountains.json').read_bytes())
    for e in scene['entities']:
        if e['key'].startswith('ridge01_'):
            for c in e['components']:
                if c['data']['kind'] == 'mesh_renderer':
                    terrain.add(c['data']['model_path'], lambda n: True, e['transform']['position'])
    return terrain


def route():
    source = Path('gameplay/areas/hollow-mountains/mountain_map.rs').read_text()
    return json.loads(source.split('pub const FLOORS:')[1].split('= &')[1].split(';')[0].replace(',\n]', ']'))


def lake_ground():
    terrain = Ground()
    for layer in ('shore', 'island', 'gate'):
        terrain.add(f'models/lake/{layer}.glb', lambda n: n in (
            'M_PropMasterRVT', 'MI_RockCluster', 'MI_Rocks_Basic_slab'))
    return terrain

def mountains(m):
    # Source UVs, normals and alpha masks need the textured bank encoder.
    from mountain_botany import AlpineBank
    return AlpineBank()


def chapel(m):
    rnd = Random(40403)
    ground = Ground()
    ground.add('models/chapel/meadow.glb', lambda name: name != 'Sage')
    scene = json.loads(Path('assets/scenes/chapel-of-light.json').read_bytes())
    rods = [e['transform']['position'] for e in scene['entities'] if e['key'].startswith('chapel-rod-')]
    # Follow the actual edges of the winding pilgrim road. The underlying
    # moor is tessellated independently, so check each plant a second time.
    pockets = []
    for i in range(52):
        z = 9-i*1.18
        path = []
        for j in range(-34, 35):
            hit = ground.at(j*.21, z)
            if hit and hit[1] == 'Pilgrim stone':
                path.append(j*.21)
        if path:
            for s in (-1, 1):
                if rnd.random() < .73:
                    edge = min(path) if s < 0 else max(path)
                    pockets.append((edge+s*rnd.uniform(.16, .63), z, .67))
    # Staggered sweeps across the main hillside and around the church foot.
    for i in range(79):
        pockets.append((rnd.uniform(-19, 19), rnd.uniform(-50, 11), 1.48))
    for s in (-1, 1):
        for z in (-54, -52.5, -51.4, -50.7):
            pockets.append((s*rnd.uniform(3.2, 5.6), z, .91))
        for z in (6.3, 8.6, 10.6):
            pockets.append((.9+s*rnd.uniform(1.5, 2.7), z, .85))
    for x, _, z in rods:
        pockets.append((x+rnd.choice((-1, 1))*.95, z+.17, .65))

    for x, z, radius in pockets:
        full = rnd.random() < .56
        size = rnd.uniform(.76, 1.22)
        for j in range(6):
            u = x+radius*rnd.uniform(-1, 1)
            v = z+radius*rnd.uniform(-.59, .59)
            if any(hypot(u-a, v-b) < .71 for a, _, b in rods):
                continue
            if hypot(u+2.2, v-3.25) < 1.45 or (v < -51 and abs(u) < 3.15):
                continue
            hit = ground.at(u, v)
            if not hit or hit[1] == 'Pilgrim stone':
                continue
            y = hit[0]
            if j == 0 and radius < 1:
                m.put("shale",u,y-.04,v,rnd.uniform(.39,.83),rnd.random()*tau)
            else:
                m.put("grass",u,y-.026,v,size*rnd.uniform(.71,1.33),rnd.random()*tau)
            if full and j in (2, 3):
                m.put(rnd.choice(("white","blue")),u,y-.016,v,size*rnd.uniform(.32,.55),rnd.random()*tau)


def lake(m):
    rnd = Random(61307)
    ground = lake_ground()
    # Sheltered coves along the landing and behind the pillar. Keep the boat,
    # the backward view of the pier and all three reflected beams unobstructed.
    bays = [(-2.5, -2.45), (-2.15, -5.4), (-3.35, -8), (-4.2, -10.3),
            (-3.35, 3.65), (-4.06, 5.28), (-5.41, 7.79),
            (6.8, -10), (7.04, -8.6), (8.1, -11.43), (9.15, -12.65),
            (12.85, -14.68), (15.75, -14.26), (19.05, -11.6), (19.72, -9.65),
            (10.46, -4.44), (12.15, -3.72), (15.76, -3.42), (17.37, -4.21),
            (31.92, -7.68), (32.48, -9.4), (31.7, -.07), (32.44, 1.84)]
    for x, z in bays:
        for i in range(29):
            u = x+rnd.uniform(-1.09, 1.09)
            v = z+rnd.uniform(-.93, .93)
            hit = ground.at(u, v)
            if not hit or not -.14 < hit[0] < .33:
                continue
            y = hit[0]
            # Keep all bell sightlines open above the near shore.
            kind = "fern" if i%9 == 0 else "grass"
            m.put(kind,u,y-.025,v,rnd.uniform(.31,.61) if kind == "fern" else rnd.uniform(.85,1.31),rnd.random()*tau)

    shoals = [(-1.09, -2.8), (-.39, -5.62), (-1.4, 3.52), (-2.2, 5.48),
              (5.05, -9.26), (7.5, -12.82), (10.63, -15.31), (16.55, -15.64),
              (20.73, -10.23), (10.32, -2.71), (13.66, -2.31), (16.03, -1.8),
              (30.18, -7.76), (30.47, 1.02)]
    for x, z in shoals:
        pads = []
        for _ in range(28):
            u, v = x+rnd.uniform(-1.1, 1.1), z+rnd.uniform(-.69, .69)
            r = rnd.uniform(.128, .339)
            hit = ground.at(u, v)
            if hit and hit[0] > -.04:
                continue
            if any(hypot(u-a, v-b) < r+s+.024 for a, b, s in pads):
                continue
            m.put("lilies",u,.012,v,r*2.75,rnd.random()*tau)
            pads.append((u, v, r))
            if len(pads) == 8:
                break

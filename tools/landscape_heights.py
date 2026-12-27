"""Grounded alpine crevices, pilgrim meadow and moonlit shallows.

Read only the baked terrain triangles. No collision geometry, animated puzzle
pieces, imported textures or engine-specific scene components are copied.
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
        data = Path('assets', path).read_bytes()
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

def palette(m, leaves, flowers):
    colors = {
        'slate': (.105, .146, .172), 'mica': (.227, .277, .292),
        'shade': leaves[0], 'blade': leaves[1], 'rim': leaves[2],
        'bell': flowers[0], 'silk': flowers[1], 'pollen': (.95, .596, .175),
        'rush': (.41, .234, .119),
    }
    for name, rgb in colors.items():
        m.mat(name, rgb, .14 if name in ('pollen', 'silk') else .025)


def polar(x, y, z, a, r):
    return x+r*cos(a), y, z+r*sin(a)


def stone(m, rnd, x, y, z, size):
    """Split shale with a tilted crown and a foot buried in the slope."""
    a = rnd.random()*tau
    low, high = [], []
    for i in range(6):
        t = a + i*tau/6
        r = size*rnd.uniform(.76, 1.13)
        dx, dz = cos(t)*r, sin(t)*r*.7
        low.append((x+dx, y-.38*size, z+dz))
        high.append((x+dx*.72, y+size*(.37+.14*sin(t))+.08*dx, z+dz*.75))
    for i in range(6):
        m.face('slate', low[i], low[i-1], high[i-1], high[i])
        m.face('mica' if i%3 or size < .15 else 'slate', high[i], high[i-1],
               (x+.09*size, y+.51*size, z))


def tuft(m, rnd, x, y, z, size, alpine=False):
    """A basal rosette on rock or a fan of bent blades in softer soil."""
    a = rnd.random()*tau
    root = (x, y-.032, z)
    for i in range(6):
        t = a + i*2.4
        h = size*rnd.uniform(.6, 1.25)
        r = h*(1.14 if alpine else rnd.uniform(.24, .82))
        w = h*(.245 if alpine else .102)
        mid = polar(x, y+.58*h, z, t, .32*r)
        left = polar(*mid, t-tau/4, w)
        right = polar(*mid, t+tau/4, w)
        crease = (mid[0], mid[1]+.105*h, mid[2])
        tip = polar(x, y+h*(.65 if alpine else .91), z, t+.15, r)
        m.face('shade', root, right, crease)
        m.face('blade', root, crease, left)
        m.face('blade', crease, right, tip)
        m.face('rim' if i%2 else 'blade', left, crease, tip)


def flower(m, rnd, x, y, z, size, lily=False):
    """Cupped petals, tilted towards the light. Water lilies have a second tier."""
    angle = rnd.random()*tau
    center = (x, y+.028, z) if lily else polar(x, y+size*2.8, z, angle, size*.66)
    if not lily:
        m.tube('shade', (x, y-.02, z), center, .092*size, .068*size, 4)
    for row in range(2 if lily else 1):
        n = (8 if not row else 6) if lily else 5
        for i in range(n):
            t = angle + tau*i/n + row*.35
            r = size * rnd.uniform(.92, 1.1)
            def point(offset, length, height):
                u, v, w = center
                return polar(u, v+height*r, w, t+offset, length*r)
            left = point(-.31, .72, .39+row*.32)
            right = point(.31, .72, .39+row*.32)
            ridge = point(0, .58, .21+row*.29)
            tip = point(0, 1.1-row*.29, .51+row*.46)
            m.face('bell', center, right, ridge)
            m.face('bell', center, ridge, left)
            m.face('silk', left, ridge, tip)
            m.face('silk', tip, ridge, right)
    m.gem('pollen', (center[0], center[1]+.16*size, center[2]),
          (.29*size, .24*size, .29*size), 6)


def mountains(m):
    palette(m, ((.033, .103, .106), (.083, .246, .224), (.247, .482, .397)),
            ((.375, .627, .754), (.824, .942, .965)))
    rnd = Random(30217)
    ground = mountain_ground()
    # Skip the bank rectangles, every moving column and the stair treads.
    # The route table carries both the goat shelf and the mine shortcut.
    clumps = []
    for x, z, w, _, y, a, _ in route():
        if not 1.73 <= w <= 1.89:
            continue
        if rnd.random() > .227:
            continue
        side = rnd.choice((-1, 1))
        clumps.append((x, z, y, a, side))
    for x, z, y in ((4.8, 43, 2.04), (28.4, -30, 14), (28.4, -28.5, 14),
                    (-1.4, 54.7, .10), (-3.65, 50.5, .715)):
        for side in (-1, 1):
            clumps.append((x, z, y, 0 if x > 0 else -2.8, side))

    for x, z, y, a, side in clumps:
        size = rnd.uniform(.76, 1.26)
        for i in range(9):
            lateral = side*rnd.uniform(1.59, 2.58)
            ahead = rnd.uniform(-1, 1)
            u = x+lateral*cos(a)+ahead*sin(a)
            v = z-lateral*sin(a)+ahead*cos(a)
            hit = ground.at(u, v, y-.53, y+.64)
            if not hit:
                continue
            height = hit[0]
            if i < 4:
                stone(m, rnd, u, height, v, size*rnd.uniform(.12, .47))
            else:
                tuft(m, rnd, u, height, v, size*rnd.uniform(.099, .22), True)
                if i == 5 or (i == 7 and rnd.random() < .35):
                    flower(m, rnd, u, height, v, size*rnd.uniform(.062, .095))


def chapel(m):
    palette(m, ((.046, .117, .074), (.183, .316, .134), (.386, .528, .216)),
            ((.36, .25, .613), (.774, .696, .97)))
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
                stone(m, rnd, u, y, v, rnd.uniform(.13, .31))
            else:
                tuft(m, rnd, u, y, v, size*rnd.uniform(.15, .32))
            if full and j in (2, 3):
                flower(m, rnd, u, y, v, size*rnd.uniform(.084, .122))


def lily_pad(m, rnd, x, z, r, blossom):
    # A narrow V notch faces away from the centre of each cupped leaf.
    y = rnd.uniform(.014, .022)
    a = rnd.random()*tau
    previous = polar(x, y, z, a, r)
    for i in range(1, 12):
        p = polar(x, y+.017*sin(i*.81)+.018, z, a+tau*i/12, r*rnd.uniform(.90, 1.03))
        m.face('blade' if i%4 else 'rim', (x, y, z), p, previous)
        previous = p
    if blossom:
        flower(m, rnd, x, y, z, r*.68, True)


def lake(m):
    palette(m, ((.034, .105, .112), (.069, .259, .22), (.253, .431, .308)),
            ((.48, .375, .691), (.86, .821, .98)))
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
            h = rnd.uniform(.28, .68)
            tuft(m, rnd, u, y, v, h)
            if i%4 == 0:
                tip = (u+rnd.uniform(-.13, .13), y+h*1.38, v+rnd.uniform(-.11, .11))
                m.tube('rim', (u, y-.02, v), tip, .013, .009, 4)
                m.tube('rush', tip, (tip[0]+.02, tip[1]+.155, tip[2]), .026, .021, 6)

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
            lily_pad(m, rnd, u, v, r, not pads or (len(pads) == 3 and r > .21))
            pads.append((u, v, r))
            if len(pads) == 8:
                break

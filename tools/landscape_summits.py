"""Re-cut the detached skyline meshes around the Hollow Mountains basin."""

from collections import defaultdict
from math import atan2, cos, sin, hypot
from random import Random
import json
import struct

from art_pass import cross, sub, unit
from landscape_meadow import _geometry, _rows, FORMATS


def _ridge(group, rnd, face):
    # Fit each range to its original footprint. The long axis follows the
    # rim of the basin. Nearby shoulders stay inside the authored rock apron.
    base = min(y for _, y, _ in group)
    top = max(y for _, y, _ in group)
    floor = [(x, z) for x, y, z in group if y == base]
    x = sum(u for u, v in floor) / len(floor)
    z = sum(v for u, v in floor) / len(floor)
    angle = atan2(z+9, x+9) + rnd.uniform(-.33, .33)
    dx, dz = cos(angle), sin(angle)
    r = sum(hypot(u-x, v-z) for u, v in floor)/len(floor)
    width = r * (1.13 if base == -14 else 1.44)
    height = top*rnd.uniform(.84, 1.02)
    # Distinct saddles and traverses. Break the cornices into unequal steps,
    # twist the main divide and carry isolated buttresses down both faces.
    profiles = (
        (.08, .34, .50, .53, .74, .69, .87, 1, .94, .93, .62, .43, .08),
        (.05, .36, .51, .72, .94, 1, .81, .80, .65, .55, .62, .41, .12),
        (.06, .35, .64, .67, .67, .84, .81, .9, .98, .78, .48, .42, .06),
        (.08, .37, .67, .71, .91, .99, .75, .58, .67, .68, .47, .23, .05),
    )
    profile = rnd.choice(profiles)[::rnd.choice((-1, 1))]
    phase = rnd.uniform(0, 6.28)
    last = None
    for i in range(25):
        t = (i + rnd.uniform(-.29, .29))/24
        u = t*2-1
        h = profile[i//2] if i%2 == 0 else (profile[i//2]+profile[i//2+1])/2
        h += rnd.uniform(-.047, .047)
        crest = height*h
        rib = .86 + .12*cos(t*26+phase) + rnd.uniform(-.075, .075)
        drift = .17*sin(t*8+phase)+.044*sin(t*29)
        # Pairs of close contour bands give the rock its ledges and reveal
        # strata through the snow. The two sides meet on one shared crest.
        bands = [(0., 1.), (.129, .90), (.19, .745), (.31, .70),
                 (.41, .471), (.61, .386), (.82, .075), (1., 0.)]
        cut = []
        for j in range(-7, 8):
            side = -1 if j < 0 else 1
            run, lift = bands[abs(j)]
            depth = r*(drift*(1-run) + side*run*rib*(1-.35*u*u))
            lateral = u*width + r*(.074*run*sin(t*12+phase)+rnd.uniform(-.012, .012))
            y = base + (crest-base)*lift
            if 0 < abs(j) < 7:
                y += (crest-base)*rnd.uniform(-.028, .028)
            cut.append((x+dx*depth-dz*lateral, y, z+dz*depth+dx*lateral))
        if last:
            for j in range(14):
                a, b, c, d = last[j], cut[j], cut[j+1], last[j+1]
                band = int(abs(j-6.5))
                shade = (2, 0, 2, 1, 0, 1, 3)[band]
                if band < 3 and crest > top*(.38+.13*band+.08*sin(t*14+phase)):
                    shade = 4 if band != 1 or rnd.random() < .28 else 0
                if rnd.random() < .5:
                    face(shade, a, b, c)
                    face(shade, a, c, d)
                else:
                    face(shade, a, b, d)
                    face(shade, b, c, d)
        if i in (0, 24):
            for j in range(14):
                foot = (cut[j][0], base, cut[j][2])
                other = (cut[j+1][0], base, cut[j+1][2])
                if j > 0:
                    face(1, foot, cut[j], cut[j+1])
                if j < 13:
                    face(3, foot, cut[j+1], other)
        last = cut


def refine(original_glb_bytes):
    """Keep the basin, rubble, all six material slots and the embedded rock texture."""
    size = struct.unpack_from('<I', original_glb_bytes, 12)[0]
    doc = json.loads(original_glb_bytes[20:20+size])
    body = memoryview(original_glb_bytes)[28+size:]
    views = [body[v['byteOffset']:v['byteOffset']+v['byteLength']] for v in doc['bufferViews']]
    mesh, = doc['meshes']
    assert mesh['name'] == 'Ridge02_10_10'
    prims = mesh['primitives']
    edges = defaultdict(set)
    triangles = []
    for k, p in enumerate(prims[:5]):
        pts = list(_rows(doc, views, p['attributes']['POSITION']))
        indices = _rows(doc, views, p['indices'])
        for (i,), (j,), (l,) in zip(indices, indices, indices):
            tri = pts[i], pts[j], pts[l]
            triangles.append((k, *tri))
            for v in tri:
                edges[v].update(tri)
    groups = []
    while edges:
        stack = [next(iter(edges))]
        seen = set()
        while stack:
            v = stack.pop()
            if v not in seen:
                seen.add(v)
                stack.extend(edges.pop(v))
        if len(seen) == 54:
            groups.append(sorted(seen))
    assert len(groups) == 42
    data = [([], [], [], []) for p in prims[:5]]

    def face(k, a, b, c):
        pos, norm, uv, indices = data[k]
        n = unit(cross(sub(b, a), sub(c, a)))
        omit = max(range(3), key=lambda i: abs(n[i]))
        for v in (a, b, c):
            indices.append((len(pos),))
            pos.append(v)
            norm.append(n)
            uv.append(tuple(x/5.7 for i, x in enumerate(v) if i != omit))

    rnd = Random(32118)
    summit_vertices = set()
    for group in groups:
        summit_vertices.update(group)
        _ridge(group, rnd, face)
    for k, a, b, c in triangles:
        if a not in summit_vertices:
            face(k, a, b, c)

    for p, arrays in zip(prims, data):
        attrs = p['attributes']
        keys = attrs['POSITION'], attrs['NORMAL'], attrs['TEXCOORD_0'], p['indices']
        for index, rows in zip(keys, arrays, strict=True):
            acc = doc['accessors'][index]
            fmt = FORMATS[acc['type']]
            views[acc['bufferView']] = b''.join(struct.pack(fmt, *row) for row in rows)
            acc['count'] = len(rows)
            if 'min' in acc:
                packed = list(_rows(doc, views, index))
                acc['min'] = list(map(min, zip(*packed)))
                acc['max'] = list(map(max, zip(*packed)))

    buf = bytearray()
    for view, chunk in zip(doc['bufferViews'], views, strict=True):
        view.update(byteOffset=len(buf), byteLength=len(chunk))
        buf.extend(chunk)
        buf.extend(bytes(-len(buf)%4))
    doc['buffers'][0]['byteLength'] = len(buf)
    header = json.dumps(doc, separators=(',', ':'), allow_nan=False).encode()
    header += b' ' * (-len(header)%4)
    raw = (struct.pack('<4sIII4s', b'glTF', 2, 28+len(header)+len(buf), len(header), b'JSON') +
           header + struct.pack('<I4s', len(buf), b'BIN\0') + buf)
    return raw, len(prims), _geometry(doc, views)

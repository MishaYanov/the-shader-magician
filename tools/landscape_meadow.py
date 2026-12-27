"""Refine the chapel's Sage primitive, preserving the baked moor and pilgrim path."""

from collections import defaultdict
from hashlib import sha256
import json
from math import cos, floor, sin, tau
from random import Random
import struct

from null_cloud import imported_normal


FORMATS = {'VEC3': '<3f', 'VEC2': '<2f', 'SCALAR': '<I'}


def _rows(doc, views, index):
    acc = doc['accessors'][index]
    view = acc['bufferView']
    fmt = FORMATS[acc['type']]
    assert not acc.get('byteOffset') and not doc['bufferViews'][view].get('byteStride')
    assert acc['componentType'] == (5125 if fmt == '<I' else 5126)
    assert len(views[view]) == acc['count'] * struct.calcsize(fmt)
    return struct.iter_unpack(fmt, views[view])


def _geometry(doc, views):
    # Use the same normalized float32 normals as the original chapel bake.
    prims = doc['meshes'][0]['primitives']
    digest = sha256(b'engine-mesh-geometry-v1' + struct.pack('<Q', len(prims)))
    for p in prims:
        attrs = p['attributes']
        digest.update(struct.pack('<Q', doc['accessors'][attrs['POSITION']]['count']))
        rows = (_rows(doc, views, attrs[k]) for k in ('POSITION', 'TEXCOORD_0', 'NORMAL'))
        for pos, uv, normal in zip(*rows, strict=True):
            digest.update(struct.pack('<8f', *pos, *uv, *imported_normal(normal)))
        index = doc['accessors'][p['indices']]
        assert index['componentType'] == 5125
        digest.update(struct.pack('<Q', index['count']))
        digest.update(views[index['bufferView']])
    return digest.hexdigest()


def _ground(doc, views):
    # A few tufts in the original bake sit above the ground. Project every
    # foot onto the painted triangles rather than reusing the old heights.
    cells = defaultdict(list)
    for p in doc['meshes'][0]['primitives']:
        if not doc['materials'][p['material']]['name'].startswith('Moor |'):
            continue
        pts = list(_rows(doc, views, p['attributes']['POSITION']))
        indices = _rows(doc, views, p['indices'])
        for (i,), (j,), (k,) in zip(indices, indices, indices):
            (x, y, z), (a, b, c), (u, v, w) = pts[i], pts[j], pts[k]
            det = (a-x)*(w-z) - (c-z)*(u-x)
            if abs(det) < 1e-8:
                continue
            tri = x, y, z, (w-z)/det, (x-u)/det, (z-c)/det, (a-x)/det, b-y, v-y
            for ix in range(floor(min(x, a, u)), floor(max(x, a, u))+1):
                for iz in range(floor(min(z, c, w)), floor(max(z, c, w))+1):
                    cells[ix, iz].append(tri)

    def height(x, z):
        for a, b, c, i, j, k, l, dy, ey in cells[floor(x), floor(z)]:
            f = i*(x-a) + j*(z-c)
            g = k*(x-a) + l*(z-c)
            if min(f, g) >= 0 and f+g <= 1:
                return b + f*dy + g*ey
        raise ValueError(f'Sage foot outside the baked meadow at {x}, {z}')
    return height


def _blades(points, height):
    rnd = Random(40409)
    pos, normals, uv, indices = [], [], [], []
    # The source has four triangles per clump. Keep each original foot and
    # add short secondary shoots to three of them, with a shared wind lean.
    for start in range(0, len(points), 12):
        wind = rnd.random()*tau
        scale = rnd.uniform(.82, 1.11)
        for j in range(7):
            i = start + 3*(j % 4)
            (x0, y0, z0), (x1, _, z1), (_, y2, _) = points[i:i+3]
            angle = wind + j*2.4 + rnd.uniform(-.34, .34)
            dx, dz = cos(angle), sin(angle)
            x, z = (x0+x1)*.5, (z0+z1)*.5
            h = (.059 + .48*(y2-y0))*scale
            if j >= 4:
                x, z = x+.023*dx, z+.023*dz
                h *= rnd.uniform(.52, .78)
            y = height(x, z)
            lean = rnd.uniform(.24, .68)
            tx, tz = dx*lean+.21*cos(wind), dz*lean+.21*sin(wind)
            width = rnd.uniform(.012, .019) * (.78 if j >= 4 else 1.)
            first = len(pos)
            # A broad foot, a curved shoulder, then a swept point. Roll the
            # normal up along the blade for shaded roots and lighter tips.
            for rise, bend, radius, lift in ((-.026/h, 0, 1, .18), (.62, .28, .76, .56), (1, 1, 0, .89)):
                for side in ((-1, 1) if radius else (0,)):
                    span = side*radius*width
                    pos.append((x+tx*h*bend-dz*span, y+rise*h, z+tz*h*bend+dx*span))
                    d = (1-lift*lift)**.5
                    normals.append((-dx*d, lift, -dz*d))
                    uv.append(((1+side)*.5, 1-max(0, rise)))
            indices.extend((first+k,) for k in (0, 1, 2, 2, 1, 3, 2, 3, 4))
    return pos, normals, uv, indices


def refine(original_glb_bytes):
    """Return GLB bytes, primitive count and catalog geometry hash without writing files."""
    size = struct.unpack_from('<I', original_glb_bytes, 12)[0]
    doc = json.loads(original_glb_bytes[20:20+size])
    body = memoryview(original_glb_bytes)[28+size:]
    views = [body[v['byteOffset']:v['byteOffset']+v['byteLength']] for v in doc['bufferViews']]
    mesh, = doc['meshes']
    sage, = (p for p in mesh['primitives'] if doc['materials'][p['material']]['name'] == 'Sage')
    attrs = sage['attributes']
    points = list(_rows(doc, views, attrs['POSITION']))
    if len(points) != 12840 or any(i != j for i, (j,) in enumerate(_rows(doc, views, sage['indices']))):
        raise ValueError('Expected the original four-blade chapel tufts')
    result = _blades(points, _ground(doc, views))
    assert len(result[-1]) - len(points) < 20000*3
    # Keep the Sage slot and lower its albedo to meet the shaded meadow.
    doc['materials'][sage['material']]['pbrMetallicRoughness']['baseColorFactor'] = [.113, .222, .095, 1.]
    keys = attrs['POSITION'], attrs['NORMAL'], attrs['TEXCOORD_0'], sage['indices']
    for index, rows in zip(keys, result, strict=True):
        acc = doc['accessors'][index]
        fmt = FORMATS[acc['type']]
        views[acc['bufferView']] = b''.join(struct.pack(fmt, *row) for row in rows)
        acc['count'] = len(rows)
        if 'min' in acc:
            packed = list(_rows(doc, views, index))
            acc['min'] = list(map(min, zip(*packed)))
            acc['max'] = list(map(max, zip(*packed)))

    buf = bytearray()
    for view, data in zip(doc['bufferViews'], views, strict=True):
        view.update(byteOffset=len(buf), byteLength=len(data))
        buf.extend(data)
        buf.extend(bytes(-len(buf)%4))
    doc['buffers'][0]['byteLength'] = len(buf)
    header = json.dumps(doc, separators=(',', ':'), allow_nan=False).encode()
    header += b' ' * (-len(header)%4)
    raw = (struct.pack('<4sIII4s', b'glTF', 2, 28+len(header)+len(buf), len(header), b'JSON') +
           header + struct.pack('<I4s', len(buf), b'BIN\0') + buf)
    return raw, len(mesh['primitives']), _geometry(doc, views)

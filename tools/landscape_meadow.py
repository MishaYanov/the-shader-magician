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
    from mountain_botany import source
    vertices, faces, *_ = source("grass")
    # One complete clump at each surveyed foot of the old four-blade mesh.
    for start in range(0,len(points),12):
        a,b,c = points[start:start+3]
        x,z = (a[0]+b[0])*.5, (a[2]+b[2])*.5
        y = height(x,z)-.019
        size = rnd.uniform(.78,1.16)
        angle = rnd.random()*tau
        co,si = cos(angle),sin(angle)
        base = len(pos)
        for (u,h,v),(i,j,k),tex in vertices:
            pos.append((x+size*(co*u-si*v),y+h*size,z+size*(si*u+co*v)))
            normals.append((co*i-si*k,j,si*i+co*k))
            uv.append(tex)
        indices.extend((base+i,) for i in faces)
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
    from mountain_masonry import texture
    from mountain_botany import grass_texture
    mat = doc['materials'][sage['material']]
    mat.update(alphaMode="MASK", doubleSided=True, alphaCutoff=.4)
    mat['pbrMetallicRoughness'].update(baseColorFactor=[.25,.38,.14,1.],
        baseColorTexture=texture(doc,views,"T_Alpha_grass_opacity",grass_texture()))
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

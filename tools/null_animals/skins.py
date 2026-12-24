"""Bake Null skin donors. Run Blender -b --factory-startup -P tools/null_animals/skins.py.

The geometry, skeleton and clips are copied byte-for-byte. Only the deer has
authored fur UVs. Project the other meshes in their own rest space, once,
so the cracks follow skinning without an additional shell.
"""
import copy
import json
import math
from pathlib import Path
import struct
import tempfile
import zlib

import bpy
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
MODELS = ROOT / 'assets/models'
OUTPUT = MODELS / 'null_animals'
SOURCES = {
    'deer': ('creatures/GardenDeer', 30),
    'horse': ('encounters/Bay', 40),
    'goat': ('encounters/Goat', 50),
    'bull': ('city/bull', 0),
}


def u32(value):
    return struct.pack('<I', value)


def png(rgb):
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))
    h, w = rgb.shape[:2]
    data = b''.join(b'\0' + row.tobytes() for row in rgb.astype('uint8'))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0))
            + chunk(b'IDAT', zlib.compress(data, 5)) + chunk(b'IEND', b''))


def fur(data, n):
    # Read raw sRGB bytes without Blender's display transform.
    with tempfile.TemporaryDirectory(dir=ROOT / 'target') as temp:
        path = Path(temp) / 'fur.png'
        path.write_bytes(data)
        im = bpy.data.images.load(str(path))
        im.colorspace_settings.name = 'Non-Color'
        im.scale(n, n)
        pixels = np.empty(n*n*4, np.float32)
        im.pixels.foreach_get(pixels)
        bpy.data.images.remove(im)
        return pixels.reshape(n, n, 4)[::-1, :, :3] * 255


def field(n, density):
    """A warped cellular edge field broken into branching fissures."""
    v, u = (np.indices((n, n), dtype='f') + .5) / n
    x = density*u + .073*np.sin(v*63 + np.cos(29*u)) + .021*np.sin(145*v + 19*u)
    y = density*v + .083*np.cos(u*67 + np.sin(v*33)) + .017*np.cos(165*u + 32*v)
    ix, iy = np.floor(x).astype(int)+2, np.floor(y).astype(int)+2
    jitter = np.random.default_rng(58).uniform(.16, .84, size=(density+5, density+5, 2))
    near = second = np.full_like(x, 10.)
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            a, b = ix+i, iy+j
            dx, dy = jitter[a, b].transpose(2, 0, 1)
            d = np.hypot(a-2+dx-x, b-2+dy-y)
            second = np.minimum(second, np.maximum(d, near))
            near = np.minimum(near, d)
    clouds = .5 + .17*np.sin(17*u + 4*v) + .14*np.cos(25*v - 7*u) + .11*np.cos(39*u + 29*v)
    edge = np.exp(-((second-near)/.047)**2) * np.clip(3.4*clouds-.74, 0, 1)
    return u, v, clouds, edge


def project(animal, mesh, doc, views):
    def floats(attr, cols):
        index = mesh['attributes'][attr]
        accessor = doc['accessors'][index]
        assert accessor['componentType'] == 5126
        return np.frombuffer(views[accessor['bufferView']], '<f4').reshape(-1, cols)

    x, y, z = floats('POSITION', 3).T
    if animal == 'bull':
        x, z, span = z, x, 6.7
    elif animal == 'goat':
        c, s = math.cos(math.radians(70)), math.sin(math.radians(70))
        x, z, span = c*x - s*z, s*x + c*z, 2.5
    else:
        span = 3.45
    uv = floats('TEXCOORD_0', 2)
    uv[:, 0] = .5 + (z + .48*x)/span
    uv[:, 1] = .94 - (y + .22*x)/span
    # Bay2 also includes the entire socket. Light only the central pupil.
    if animal == 'horse' and mesh['material'] == 2:
        uv[:, 0] = .5 + (z-1.122)*5.
        uv[:, 1] = .5 - (y-1.799)*4.
    # The goat eyes are small cuboids in the same material as its body.
    if animal == 'goat':
        eyes = (np.abs(np.abs(x)-.233)<.035) & (abs(y-1.386)<.031) & (abs(z-.595)<.032)
        uv[eyes] = .014
    assert (uv >= 0).all() and (uv <= 1).all()


def write(name, doc, views):
    buf = bytearray()
    for view, data in zip(doc['bufferViews'], views, strict=True):
        view.update(byteOffset=len(buf), byteLength=len(data))
        buf.extend(data)
        buf.extend(bytes(-len(buf) % 4))
    doc['buffers'][0]['byteLength'] = len(buf)
    header = json.dumps(doc, separators=(',', ':')).encode()
    header += b' ' * (-len(header) % 4)
    raw = (b'glTF' + u32(2) + u32(28 + len(header) + len(buf)) + u32(len(header)) + b'JSON'
           + header + u32(len(buf)) + b'BIN\0' + buf)
    (OUTPUT / name).write_bytes(raw)
    print(name, len(raw), flush=True)


def bake(animal, source, maximum):
    raw = (MODELS / (source+'.glb')).read_bytes()
    end = 20 + struct.unpack_from('<I', raw, 12)[0]
    doc = json.loads(raw[20:end])
    data = raw[end+8:]
    views = [bytearray(data[v.get('byteOffset', 0):v.get('byteOffset', 0)+v['byteLength']])
             for v in doc['bufferViews']]
    n = 768 if animal == 'deer' else 384
    u, v, clouds, veins = field(n, 10 if animal == 'deer' else 7)
    eyes = np.zeros_like(u)
    if animal == 'deer':
        base = doc['images'][0]['bufferView']
        natural = fur(views[base], n)
        for cx, cy in ((.882, .219), (.886, .411)):
            eyes += np.clip((.092 - np.hypot(u-cx, v-cy)) * 160, 0, 1)
    else:
        for mesh in doc['meshes'][0]['primitives']:
            project(animal, mesh, doc, views)
        if animal == 'goat':
            eyes = ((u<.03) & (v<.03)).astype('f')
    materials = copy.deepcopy(doc['materials'])
    for hp in range(maximum, -1 if not maximum else 0, -10):
        strength = hp/maximum if maximum else 1.
        mask = np.clip((strength + clouds*.81 - .93)*5.5 + .5, 0, 1)
        mask = np.maximum(mask, eyes)
        glow = np.maximum(veins * (.45 + .55*strength), eyes)
        shade = np.array([16, 6, 35]) + clouds[..., None]*[38, 17, 51]
        violet = shade + glow[..., None]*[162, 100, 187]
        violet += eyes[..., None]*[37, 70, 25]
        output = copy.deepcopy(doc)
        blocks = list(views)
        for i, mat in enumerate(materials):
            pbr = output['materials'][i]['pbrMetallicRoughness']
            if animal == 'deer':
                tex = mask[..., None]*violet + (1-mask[..., None])*natural
                blocks[base] = png(np.clip(tex, 0, 255))
                continue
            if mat['name'] == 'Eye':
                pbr['baseColorFactor'] = [.83, .42, 1., 1.]
                output['materials'][i]['emissiveFactor'] = [.54, .13, 1.]
                continue
            if animal == 'bull' and mat['name'] in ('Brass', 'Porcelain'):
                continue
            rgb = np.array(pbr.pop('baseColorFactor')[:3])
            natural = 255*np.clip(1.055*rgb**(1/2.4)-.055, 0, 1)
            tex = mask[..., None]*violet + (1-mask[..., None])*natural
            if mat['name'] == 'Bay2':
                pupil = np.clip((.155-np.hypot(u-.5, v-.5))*24, 0, 1)
                tex = [19, 7, 34] + pupil[..., None]*[225, 172, 221]
                output['materials'][i]['emissiveFactor'] = [.018, .003, .032]
            pbr['baseColorTexture'] = {'index': len(output.setdefault('textures', []))}
            output['textures'].append({'source': len(output.setdefault('images', []))})
            output['images'].append({'mimeType':'image/png', 'bufferView': len(blocks)})
            output['bufferViews'].append({'buffer': 0})
            blocks.append(png(np.clip(tex, 0, 255)))
        write(f'{animal}-{hp}.glb' if maximum else 'bull.glb', output, blocks)


if __name__ == '__main__':
    OUTPUT.mkdir(exist_ok=True)
    for key, args in SOURCES.items():
        bake(key, *args)

"""Run after the scene generators to author tiled ground materials in place.
Preserve scene bindings, primitive order, positions, normals and index streams.
"""
import json
import base64
import subprocess
import struct
import zlib
from functools import lru_cache
from hashlib import sha256
from pathlib import Path

from null_cloud import imported_normal

ROOT = Path('assets')
RUINS = {'SanctuaryThreshold','Terrace','Beam','Causeway','Crossing'}
STAMP = 'groundTileV2'
# Source, repeat length (meters), sample size. Ridge tiles are repeated in many
# independently streamed GLBs so use a compact copy of the same rock image.
TILES = {
    'grass': ('nature/ground-cover/stylized-village/T_Grass_Field_C.png', 2.8, 256),
    'dirt': ('props/general/wildwood/T_Dirt_02_BaseColor2.png', 4.2, 256),
    'paving': ('terrain/rocks-and-ground/stylized-village/T_Stone_Ground_C.png', 2.6, 256),
    'rock': ('terrain/rocks-and-ground/stylized-nature/T_Ancienrock_basecolor.png', 4.5, 128),
}


@lru_cache(None)
def tile(kind):
    """Read the pack albedo with Windows' image decoder, without extra pip packages."""
    source, _, size = TILES[kind]
    path = (ROOT / 'library/textures' / source).resolve(strict=True)
    script = r'''
        $ErrorActionPreference = 'Stop'
        Add-Type -AssemblyName System.Drawing
        $source = [Drawing.Image]::FromFile($env:GROUND_SOURCE)
        $n = [int]$env:GROUND_SIZE
        $img = [Drawing.Bitmap]::new($n,$n)
        $g = [Drawing.Graphics]::FromImage($img)
        $g.InterpolationMode = 'HighQualityBicubic'
        $wrap = [Drawing.Imaging.ImageAttributes]::new()
        $wrap.SetWrapMode('Tile')
        $rect = [Drawing.Rectangle]::new(0,0,$n,$n)
        $g.DrawImage($source,$rect,0,0,$source.Width,$source.Height,'Pixel',$wrap)
        $g.Dispose()
        $data = $img.LockBits($rect,'ReadOnly','Format32bppArgb')
        $bytes = [byte[]]::new($n*$n*4)
        [Runtime.InteropServices.Marshal]::Copy($data.Scan0,$bytes,0,$bytes.Length)
        $img.UnlockBits($data)
        $img.Dispose()
        $source.Dispose()
        $wrap.Dispose()
        [Convert]::ToBase64String($bytes)
    '''
    import os
    result = subprocess.check_output(['pwsh', '-NoProfile', '-Command', script],
                                     env=dict(os.environ, GROUND_SOURCE=str(path), GROUND_SIZE=str(size)))
    pixels = base64.b64decode(result)
    assert len(pixels) == size*size*4
    # Each mesh already supplies its palette in linear baseColorFactor. Keep
    # that palette and normalize the albedo detail to avoid double tinting.
    values = [(r*3 + g*6 + b)/10 for b,g,r,a in struct.iter_unpack('4B', pixels)]
    mean = sum(values)/len(values)
    deviation = (sum((v-mean)**2 for v in values)/len(values))**.5
    ramp = bytes(min(255,max(45,round(209 + 23*(v-mean)/deviation))) for v in values)

    def chunk(name,data):
        return struct.pack('>I',len(data))+name+data+struct.pack('>I',zlib.crc32(name+data))
    rows = b''.join(b'\0'+b''.join(bytes([v,v,v]) for v in ramp[i:i+size])
                    for i in range(0,len(ramp),size))
    return (b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',size,size,8,2,0,0,0))
            +chunk(b'IDAT',zlib.compress(rows,9))+chunk(b'IEND',b''))


def terrain(name, index, mat):
    if name in RUINS:
        # Repeated stone palette across the five ruins. Preserve the brass
        # compass inlay, hanging foliage, beams and other non-masonry slots.
        if mat['name'][:6] in {'b9aa97','c9bca6','cebea6','9a9384','bdae9a',
                              'baae9f','aa9b88','ceb692','b7a896','c0ad91'}:
            return 'paving'
        return None
    if name == 'Earth':
        return ['grass','dirt',None][index]
    if name == 'Shortcut':
        return 'dirt'
    if name == 'Square':
        return 'grass' if index == 0 else 'paving'
    if name == 'Path':
        return 'grass' if index == 2 else 'paving'
    if name == 'TrailFit':
        r,g,b = mat['pbrMetallicRoughness']['baseColorFactor'][:3]
        return 'grass' if g > r else 'dirt'
    # Keep bright magic, metals and trim flat for contrast.
    rgb = tuple(round(c,3) for c in mat['pbrMetallicRoughness']['baseColorFactor'][:3])
    if rgb in {(0.096,0.13,0.18),(0.394,0.334,0.247),(0.694,0.482,0.235),
               (0.062,0.096,0.128),(0.554,0.448,0.307),(0.325,0.316,0.267),
               (0.082,0.125,0.145),(0.142,0.187,0.205),(0.723,0.843,0.891)}:
        return 'rock'


def bake(path, record, origin):
    raw = path.read_bytes()
    n = struct.unpack_from('<I',raw,12)[0]
    doc = json.loads(raw[20:20+n])
    if doc['asset'].get('extras',{}).get(STAMP):
        assert record['fingerprint'] == sha256(raw).hexdigest()
        return False
    upgrading = doc['asset'].get('extras',{}).pop('groundTileV1',False)
    assert (upgrading or not doc.get('images')) and len(doc['meshes']) == 1
    buf = bytearray(raw[28+n:])
    primitives = doc['meshes'][0]['primitives']
    views, accessors = doc['bufferViews'],doc['accessors']
    # V1 interleaves images with vertex buffers. Repack in view order,
    # keeping all accessor references and avoiding obsolete texture bytes.
    old_images = [image['bufferView'] for image in doc.pop('images',[])]
    doc.pop('textures',None)
    replacements = {}
    textures = {}
    digest = sha256(b'engine-mesh-geometry-v1'+struct.pack('<Q',len(primitives)))

    def rows(i):
        a = accessors[i]
        view = views[a['bufferView']]
        start = view.get('byteOffset',0)+a.get('byteOffset',0)
        fmt = '<'+{'VEC3':'3','VEC2':'2','SCALAR':''}[a['type']]+{5123:'H',5125:'I',5126:'f'}[a['componentType']]
        assert not view.get('byteStride')
        return list(struct.iter_unpack(fmt,buf[start:start+struct.calcsize(fmt)*a['count']]))

    def append(data):
        buf.extend(bytes(-len(buf)%4))
        views.append(dict(buffer=0,byteOffset=len(buf),byteLength=len(data)))
        buf.extend(data)
        return len(views)-1

    for prim in primitives:
        attrs = prim['attributes']
        pos,norm = rows(attrs['POSITION']),rows(attrs['NORMAL'])
        mat = doc['materials'][prim['material']]
        kind = terrain(path.stem,prim['material'],mat)
        if kind:
            if kind not in textures:
                textures[kind] = len(textures)
                if old_images:
                    image_view = old_images.pop(0)
                    replacements[image_view] = tile(kind)
                else:
                    image_view = append(tile(kind))
                doc.setdefault('images',[]).append(dict(bufferView=image_view,mimeType='image/png',
                                                        name=TILES[kind][0].split('/')[-1]))
                doc.setdefault('textures',[]).append(dict(source=textures[kind],sampler=0))
            mat['pbrMetallicRoughness']['baseColorTexture'] = dict(index=textures[kind])
            repeat = TILES[kind][1]
            uv = bytearray()
            for (x,y,z),(a,b,c) in zip(pos,norm):
                x,y,z = x+origin[0],y+origin[1],z+origin[2]
                u,v = (x,z) if abs(b)>.55 else ((z,y) if abs(a)>abs(c) else (x,y))
                uv.extend(struct.pack('<2f',u/repeat,v/repeat))
            if 'TEXCOORD_0' in attrs:
                view = views[accessors[attrs['TEXCOORD_0']]['bufferView']]
                assert view['byteLength']==len(uv)
                start = view['byteOffset']
                buf[start:start+len(uv)] = uv
            else:
                attrs['TEXCOORD_0'] = len(accessors)
                accessors.append(dict(bufferView=append(uv),componentType=5126,count=len(pos),type='VEC2'))
        coords = rows(attrs['TEXCOORD_0']) if 'TEXCOORD_0' in attrs else [(0.,0.)]*len(pos)
        digest.update(struct.pack('<Q',len(pos)))
        for p,t,nrm in zip(pos,coords,norm):
            digest.update(struct.pack('<8f',*p,*t,*imported_normal(nrm)))
        indices = rows(prim['indices'])
        digest.update(struct.pack('<Q',len(indices)))
        digest.update(struct.pack('<%dI'%len(indices),*(v for v, in indices)))
    if not textures:
        return False
    assert not old_images
    if replacements:
        packed = bytearray()
        for i,view in enumerate(views):
            offset = view.get('byteOffset',0)
            content = replacements.get(i,buf[offset:offset+view['byteLength']])
            packed.extend(bytes(-len(packed)%4))
            view.update(byteOffset=len(packed),byteLength=len(content))
            packed.extend(content)
        buf = packed
    doc['asset'].setdefault('extras',{})[STAMP] = True
    doc['samplers'] = [dict(wrapS=10497,wrapT=10497,magFilter=9729,minFilter=9987)]
    doc['buffers'][0]['byteLength'] = len(buf)
    buf.extend(bytes(-len(buf)%4))
    h = json.dumps(doc,separators=(',',':')).encode()
    h += b' '*(-len(h)%4)
    data = struct.pack('<4sIII4s',b'glTF',2,28+len(h)+len(buf),len(h),b'JSON')+h+struct.pack('<I4s',len(buf),b'BIN\0')+buf
    path.write_bytes(data)
    record.update(fingerprint=sha256(data).hexdigest(),bytes=len(data),revision=record['revision']+1)
    record['meshes'][0]['identity']['geometry_sha256'] = digest.hexdigest()
    return True


def main():
    manifest = ROOT/'asset-catalog.json'
    catalog = json.loads(manifest.read_bytes())
    by_path = {a['path']:a for a in catalog['assets']}
    changed = 0
    for scene in ['forgotten-forest','colorless-valley','hollow-mountains']:
        for obj in json.loads((ROOT/'scenes'/(scene+'.json')).read_bytes())['entities']:
            for component in obj['components']:
                name = component['data'].get('model_path','')
                ruin = name.startswith('models/forestwalk/') and Path(name).stem in RUINS
                if ruin or name in {'models/forgotten-forest/Earth.glb','models/forgotten-forest/Shortcut.glb',
                            'models/forestwalk/TrailFit.glb','models/stillwind/Path.glb','models/stillwind/Square.glb','models/valley/Path.glb'} or name.startswith(('models/hollow-mountains/Ridge','models/hollow-mountains/Column')):
                    changed += bake(ROOT/name,by_path[name],obj['transform']['position'])
    if changed:
        manifest.write_text(json.dumps(catalog,indent=2,ensure_ascii=False)+'\n',encoding='utf8',newline='\n')
    print(changed,'ground models textured')


if __name__=='__main__':
    main()

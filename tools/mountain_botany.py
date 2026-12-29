"""Batch supplied alpine ground cover, preserving the artists' UVs and masks.

Run python -B tools/mountain_botany.py OUTPUT from the game root to stage
one replacement GLB, its existing catalog record and a provenance report.
"""
from collections import Counter
import csv
from functools import cache
from hashlib import sha256
import json
from math import cos, hypot, sin, tau
from pathlib import Path
from random import Random
import struct
import sys
import zlib

from landscape_heights import mountain_ground, route
from landscape_meadow import _geometry, FORMATS

LIBRARY = Path("assets/library")
GROUND = "nature/ground-cover/"
STONE = "terrain/rocks-and-ground/wildlands/SM_Small_Rock_"
GRASS_MASK = "textures/nature/ground-cover/stylized-nature/T_Alpha_grass_opacity.png"
# Keep cool silver greens beside the warm ochre stone. The supplied fern
# is a neutral luminance atlas with a red material tint in the export.
SOURCES = {
    "shale": (STONE + "1.glb", (.78, .79, .91)),
    "chip": (STONE + "3.glb", (.78, .79, .91)),
    "fern": (GROUND + "stylized-nature/SM_Fern.glb", (.16, .36, .20)),
    "grass": (GROUND + "stylized-nature/SM_Alpha_grass_short.glb", (.25, .38, .14)),
    "greens": (GROUND + "wildwood/SM_WildGreens_01.glb", (.81, .91, .83)),
    "white": ("nature/flowers/wildwood/SM_Flowers_White_01.glb", (1., 1., 1.)),
    "blue": ("nature/flowers/wildwood/SM_Flowers_Blue_01.glb", (1., 1., 1.)),
}


@cache
def inventory():
    with (LIBRARY / "index.csv").open(encoding="utf-8-sig", newline="") as f:
        return {r["asset"]: r for r in csv.DictReader(f)}


def supplied(path):
    raw = (LIBRARY / path).read_bytes()
    if sha256(raw).hexdigest() != inventory()[path]["asset_sha256"]:
        raise ValueError(f"Local art library checksum mismatch for {path}")
    return raw


def grass_texture():
    """Copy the supplied grass opacity channel into glTF alpha without resampling."""
    raw = supplied(GRASS_MASK)
    header = raw[16:29]
    width, height, *fmt = struct.unpack(">IIBBBBB", header)
    assert fmt == [8, 2, 0, 0, 0], "Expected non-interlaced RGB8 mask"
    offset = 8
    compressed = bytearray()
    while offset < len(raw):
        size, name = struct.unpack_from(">I4s", raw, offset)
        if name == b"IDAT":
            compressed.extend(raw[offset+8:offset+8+size])
        offset += 12+size
    pixels = zlib.decompress(compressed)
    # PNG filter predictors operate independently on each channel. Copy
    # the filtered red samples, retaining each row's original predictor.
    stride = 3*width+1
    assert len(pixels) == stride*height
    rgba = bytearray()
    for y in range(height):
        row = pixels[y*stride:(y+1)*stride]
        out = bytearray(4*width+1)
        out[0] = row[0]
        for channel in (1, 2, 3, 4):
            out[channel::4] = row[1::3]
        rgba.extend(out)

    def chunk(k, b):
        return struct.pack(">I", len(b))+k+b+struct.pack(">I", zlib.crc32(k+b))

    return (raw[:8] + chunk(b"IHDR", header[:9]+b"\x06"+header[10:])
            + chunk(b"IDAT", zlib.compress(rgba, 9)) + chunk(b"IEND", b""))


@cache
def source(kind):
    return read_pack(kind, *SOURCES[kind])


@cache
def read_pack(kind, name, tint):
    raw = supplied(name)
    end = 20 + struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20:end])
    assert doc["nodes"] == [{"mesh": 0}]
    part, = doc["meshes"][0]["primitives"]
    mat = doc["materials"][part["material"]]
    assert part.get("mode", 4) == 4

    def view(i):
        v = doc["bufferViews"][i]
        assert "byteStride" not in v
        start = end + 8 + v.get("byteOffset", 0)
        return raw[start:start+v["byteLength"]]

    def rows(index):
        a = doc["accessors"][index]
        assert not a.get("byteOffset")
        fmt = {5121: "B", 5123: "<H", 5125: "<I"}.get(a["componentType"], FORMATS[a["type"]])
        return list(struct.iter_unpack(fmt, view(a["bufferView"])))

    vertices = tuple(zip(*(rows(part["attributes"][key]) for key in
                           ("POSITION", "NORMAL", "TEXCOORD_0")), strict=True))
    indices = [i for i, in rows(part["indices"])]
    if kind == "grass":
        image, label = grass_texture(), Path(GRASS_MASK).stem
    else:
        tex = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
        img = doc["images"][doc["textures"][tex]["source"]]
        image, label = view(img["bufferView"]), img["name"]
    mask = mat.get("alphaMode") == "MASK"
    if kind == "lilies":
        from pack_banks import lily_texture
        image = lily_texture(image)
    assert image.startswith(b"\x89PNG") and (not mask or image[25] == 6)
    return vertices, indices, image, label, mat["name"], mask, tint


def clusters():
    """Keep the planted shoulders, never the crossing decks or their stairs."""
    rnd = Random(30217)
    for x, z, w, _, y, a, _ in route():
        if 1.73 <= w <= 1.89 and rnd.random() <= .227:
            side = rnd.choice((-1, 1))
            # The cave has a separate floor mesh above the approach.
            if not (-.1 < x + 2*side*cos(a) < 9 and 39 < z < 45):
                yield x+2*side*cos(a), z-2*side*sin(a), y, a, False
    # Frame the giant with white flowers in two seams of its stone apron.
    # Leave the centre line in front of Terra and the ear at (8,44) clear.
    for x, z in [(2.22, 41.), (3.07, 41.62), (7.7, 41.49), (8.53, 42.1), (2.16, 44.9)]:
        yield x, z, 2.04, 0., True
    for x, z, y, a in [(28.4, -30, 14., 0.), (28.4, -28.5, 14., 0.),
                       (-1.4, 54.7, .1, -2.8), (-3.65, 50.5, .715, -2.8)]:
        for side in [-1, 1]:
            yield x+2*side*cos(a), z-2*side*sin(a), y, a, False


class AlpineBank:
    name = "hollow-mountains-0"

    def __init__(self):
        self.plants = []
        ground = mountain_ground()
        # The original ground sampler only knew about Ridge01. The cave
        # apron is above it and needs its own receiving surface.
        ground.add("models/hollow-mountains/Ridge07_10_12.glb",
                   lambda mat: mat == "Ridge07_10_122", (9., 0., 45.))
        spine = [(u, v, h) for u, v, w, _, h, _, _ in route() if 1.73 <= w <= 1.89]
        rnd = Random(83810)
        for x, z, y, a, cave in clusters():
            # A windward rock, a low mat of grass, a fern or broad leaves
            # in its lee. Blossoms are sparse away from the cave.
            scale = rnd.uniform(.8, 1.09)
            group = [("shale", 0., 0., .68), ("chip", .17, -.31, .71),
                     ("grass", -.1, -.36, 1.04), ("grass", -.24, .13, .78),
                     ("grass", .27, .31, .98)]
            if cave or rnd.random() < .58:
                group.append(("fern", .23, .05, .43))
            else:
                group.append(("greens", .24, .03, .49))
            if cave or rnd.random() < .38:
                bloom = "white" if cave or rnd.random() < .58 else "blue"
                group.extend([(bloom, -.12, .35, .54), (bloom, .1, .54, .41)])
            for kind, dx, dz, size in group:
                dx += rnd.uniform(-.08, .08)
                dz += rnd.uniform(-.12, .12)
                u = x + dx*cos(a) + dz*sin(a)
                v = z - dx*sin(a) + dz*cos(a)
                hit = ground.at(u, v, y-.49, y+.4)
                if not hit or (cave and hit[1] != "Ridge07_10_122"):
                    continue
                if any(hypot(u-p, v-q) < .15 for _, p, _, q, _, _ in self.plants):
                    continue
                level = hit[0]
                # Reject exposed ledges under wide leaf fans. Tie the
                # base to actual terrain instead of the collision ramp.
                if kind in ("fern", "grass", "shale") and not all(
                        ground.at(u+i, v+j, level-.13, level+.13)
                        for i, j in ((.12, 0.), (-.12, 0.), (0., .12), (0., -.12))):
                    continue
                size *= scale*rnd.uniform(.81, 1.14)
                angle = rnd.uniform(0, tau)
                # The mine shortcut can put the verge in the middle of a
                # different trail. Keep both paths clear at their junctions.
                if any(abs(level-h) < .75 and hypot(u-p, v-q) < 1.3 for p, q, h in spine):
                    continue
                self.plants.append((kind, u, level-.025, v, size, angle))

    sample = staticmethod(source)

    def encode(self):
        prims = []
        doc = dict(asset=dict(version="2.0"), scene=0, scenes=[dict(nodes=[0])],
                   nodes=[dict(mesh=0)], meshes=[dict(name=self.name, primitives=prims)],
                   materials=[], textures=[], images=[], buffers=[{}], bufferViews=[], accessors=[])
        views, textures = [], {}
        binary = bytearray()

        def view(data, target=None):
            v = dict(buffer=0, byteOffset=len(binary), byteLength=len(data))
            if target:
                v["target"] = target
            binary.extend(data)
            binary.extend(bytes(-len(binary) % 4))
            doc["bufferViews"].append(v)
            views.append(data)
            return len(views)-1

        def accessor(rows, kind):
            indices = kind == "SCALAR"
            pack = struct.Struct(FORMATS[kind]).pack
            data = b"".join(pack(*row) for row in rows)
            a = dict(bufferView=view(data, 34963 if indices else 34962), count=len(rows),
                     componentType=5125 if indices else 5126, type=kind)
            if kind == "VEC3":
                xyz = list(zip(*struct.iter_unpack("<3f", data)))
                a.update(min=list(map(min, xyz)), max=list(map(max, xyz)))
            doc["accessors"].append(a)
            return len(doc["accessors"])-1

        batches = {}
        for kind, x, y, z, scale, angle in self.plants:
            vertices, indices, image, label, material, mask, tint = self.sample(kind)
            if image not in textures:
                textures[image] = len(doc["images"])
                doc["textures"].append(dict(source=textures[image]))
                doc["images"].append(dict(bufferView=view(image), mimeType="image/png", name=label))
            group = (material, textures[image], tint, mask)
            positions, normals, uv, faces = batches.setdefault(group, ([], [], [], []))
            c, s = cos(angle), sin(angle)
            base = len(positions)
            for (u, h, v), (i, j, k), tex in vertices:
                positions.append((x+scale*(c*u-s*v), y+scale*h, z+scale*(s*u+c*v)))
                normals.append((c*i-s*k, j, s*i+c*k))
                uv.append(tex)
            faces.extend((base+i,) for i in indices)

        triangles = 0
        for (material, tex, tint, mask), (pos, norm, uv, faces) in batches.items():
            mat = dict(name=material, pbrMetallicRoughness=dict(
                baseColorTexture=dict(index=tex), baseColorFactor=[*tint, 1.],
                metallicFactor=0., roughnessFactor=.88))
            if mask:
                mat.update(alphaMode="MASK", doubleSided=True, alphaCutoff=.4)
            attrs = dict(POSITION=accessor(pos, "VEC3"), NORMAL=accessor(norm, "VEC3"),
                         TEXCOORD_0=accessor(uv, "VEC2"))
            prims.append(dict(attributes=attrs, indices=accessor(faces, "SCALAR"), material=len(prims)))
            doc["materials"].append(mat)
            triangles += len(faces)//3
        if self.name != "hollow-mountains-0":
            doc["asset"]["extras"] = {"coverSources": sorted({k for k, *_ in self.plants})}
        doc["buffers"][0]["byteLength"] = len(binary)
        header = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode()
        header += b" " * (-len(header) % 4)
        raw = (struct.pack("<4sIII4s", b"glTF", 2, 28+len(header)+len(binary), len(header), b"JSON")
               + header + struct.pack("<I4s", len(binary), b"BIN\0") + binary)
        return raw, len(prims), _geometry(doc, views), triangles


def stage(folder):
    import landscape
    catalog = json.loads(Path("assets/asset-catalog.json").read_bytes())
    records = {a["path"]: a for a in catalog["assets"]}
    scene = dict(entities=[], organization=dict(root_membership={}))
    bank = AlpineBank()
    previous = landscape.STAGE
    try:
        landscape.STAGE = folder
        path = landscape.register(records, bank, scene, 0)
    finally:
        landscape.STAGE = previous
    (folder/"asset-record.json").write_bytes(landscape.data(records[path]))
    sources = {k: inventory()[path] for k, (path, _) in SOURCES.items()}
    sources["grass alpha"] = inventory()[GRASS_MASK]
    proof = dict(sources=sources, counts=Counter(p[0] for p in bank.plants),
                 instances=bank.plants)
    (folder/"sources.json").write_bytes(landscape.data(proof))


if __name__ == "__main__":
    stage(Path(sys.argv[1]))

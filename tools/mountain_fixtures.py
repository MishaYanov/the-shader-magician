"""Stage supplied furnishings for the Sculptor, Terra resets and mine, after masonry.

Run from the game root. This never installs files or edits the asset catalog.
Each old primitive remains in its original slot, including the split reset sign.
"""
from argparse import ArgumentParser
from functools import cache
from hashlib import sha256
from math import sin, cos, radians
from pathlib import Path
import json
import base64
import os
import subprocess
import struct

from art_pass import unit
from keeper_import import require
from landscape_meadow import _geometry, _rows
from mountain_masonry import streams, texture
from mountain_restoration import ASSETS, MODELS, decode, encode

LANDINGS = ("Ridge031_9_11", "Ridge031_10_11", "Ridge032_9_10",
            "Ridge032_10_10", "Ridge033_8_8", "Ridge033_11_8")
TABLE, MALLET, STEPS = "Ridge07_10_12", "Ridge07_9_12", "Ridge09_10_12"
# Both overlook lamps stand on the edge of the stair, but the trail
# shoulder overlaps the west tread. Seat its lamp on the higher surface.
OVERLOOK = {"Ridge09_8_9": (0, (-18.60, 11.82, -14.34)),
            "Ridge09_9_9": (2, (-15.17, 11.12, -14.34))}
# Wildlands rock variant, measured buttress crown, scale and yaw. Leave
# the timber gantries exposed instead of hanging slabs over the mine.
CRAGS = {
    "Ridge06_9_10": (
        (1, (-17.45, 12.94, -.96), (.55, .79, .45), 19),
        (3, (-12.30, 13.55, -3.10), (.65, .94, .52), 128),
        (2, (-6.95, 13.89, -4.16), (.56, .68, .47), -12)),
    "Ridge06_9_9": (
        (1, (-4.21, 14.76, -4.87), (.59, .96, .44), -81),
        (3, (3.70, 14.96, -7.92), (.52, .76, .47), 46)),
}
THIRD = (*OVERLOOK, *CRAGS)
NAMES = (*LANDINGS, TABLE, MALLET, STEPS, *THIRD)
LIBRARY = ASSETS / "library"
ROCK = "terrain/rocks-and-ground/wildlands/SM_ROCK_BIG_{}.glb"
SHRINE = "props/shrines/stylized-nature/SM_Toro_shrine.glb"
LANTERN = "props/lighting/stylized-nature/SM_Toro_lantern.glb"
BENCH = "props/furniture/stylized-village/SM_Stylized_Table_A.glb"
HAMMER = "props/tools-and-weapons/stylized-village/SM_Stylized_Hammer.glb"


@cache
def anchors():
    scene = json.loads((ASSETS / "scenes/hollow-mountains.json").read_bytes())
    frames = {e["key"]: e["transform"] for e in scene["entities"]}
    origins = {}
    for name in NAMES:
        frame = frames[name.lower()]
        require(frame["rotation"] == [0]*3 and frame["scale"] == [1]*3, f"{name} was reoriented")
        origins[name] = frame["position"]
    source = Path("gameplay/areas/hollow-mountains/mountain_map.rs").read_text()
    rows = source.split("pub const RESET:", 1)[1].split("= [", 1)[1].split("];", 1)[0]
    points = [json.loads(line.strip().rstrip(",")) for line in rows.splitlines() if line.strip()]
    return origins, dict(zip(LANDINGS, points, strict=True))


@cache
def supplied(path):
    """Read the indexed pack mesh with its actual normals, seams and embedded albedo."""
    raw = (LIBRARY / path).read_bytes()
    end = 20 + struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20:end])
    require(doc["nodes"] == [{"mesh": 0}], f"unexpected instance transform in {path}")
    views = []
    for v in doc["bufferViews"]:
        start = end + 8 + v.get("byteOffset", 0)
        views.append(memoryview(raw)[start:start+v["byteLength"]])
    p, = doc["meshes"][0]["primitives"]
    attrs = p["attributes"]
    vertices = list(zip(*(_rows(doc, views, attrs[k]) for k in
                           ("POSITION", "NORMAL", "TEXCOORD_0")), strict=True))
    acc = doc["accessors"][p["indices"]]
    fmt = {5121: "<B", 5123: "<H"}[acc["componentType"]]
    require(not acc.get("byteOffset"), path)
    faces = [vertices[i] for i, in struct.iter_unpack(fmt, views[acc["bufferView"]])]
    mat = doc["materials"][p["material"]]
    require(mat.get("alphaMode", "OPAQUE") == "OPAQUE", f"check alpha coverage for {path}")
    base = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
    image = doc["images"][doc["textures"][base]["source"]]
    require(image["mimeType"] == "image/png", path)
    return faces, image["name"], views[image["bufferView"]]


def place(path, origin, anchor, scale, pitch=0., yaw=0.):
    """Bake an instance into the ridge's local frame. Scale normals by inverse transpose."""
    c, s = cos(radians(pitch)), sin(radians(pitch))
    u, v = cos(radians(yaw)), sin(radians(yaw))

    def turn(x, y, z):
        b, d = c*y-s*z, s*y+c*z
        return u*x+v*d, b, -v*x+u*d

    shift = tuple(a-b for a, b in zip(anchor, origin))
    for p, normal, uv in supplied(path)[0]:
        moved = turn(*(a*b for a, b in zip(p, scale)))
        n = turn(*(a/b for a, b in zip(normal, scale)))
        yield tuple(a+b for a, b in zip(moved, shift)), unit(n), uv


def station(doc, views, parts, origin, reset, anchor):
    x, y, z = anchor
    rows = list(place(SHRINE, origin, (x, y-.009, z-.04), (.98, .98, .98)))
    body, roof = [], []
    for i in range(0, len(rows), 3):
        face = rows[i:i+3]
        # Both bands use the same texture and the original smooth normals.
        (roof if min(p[1] for p, _, _ in face) > y+.71 else body).extend(face)
    streams(doc, views, parts[2], body)
    streams(doc, views, parts[3], roof)

    # Retain the two level marks verbatim. The first pair of reset arrows
    # straddles a tile boundary, so match each glyph to its own nearest shrine.
    attrs = parts[4]["attributes"]
    kept = []
    removed = 0
    for p, n, uv in zip(*(_rows(doc, views, attrs[key]) for key in
                           ("POSITION", "NORMAL", "TEXCOORD_0")), strict=True):
        if p[1] > y+1.05:
            removed += 1
            continue
        if p[1] > y+.10:
            wx = p[0]+origin[0]
            ax, ay, az = min(reset.values(), key=lambda a: abs(wx-a[0])+abs(z-a[2]))
            p = (ax-origin[0]+.56*(wx-ax), ay+.23+.56*(p[1]-ay-.60),
                 az-origin[2]+.34+.56*(p[2]+origin[2]-az-.48))
        kept.append((p, n, uv))
    require(removed == 660 and len(kept) % 3 == 0, "unexpected reset crest topology")
    streams(doc, views, parts[4], kept)


@cache
def prop_atlas(source):
    """Keep pack UVs. Use a 384px mip for each repeated opaque fixture."""
    path = ASSETS / "library/textures" / Path(source).parent / (supplied(source)[1]+".png")
    script = r"""
    $ErrorActionPreference="Stop"
    Add-Type -AssemblyName System.Drawing
    $src=[Drawing.Bitmap]::FromFile($env:PROP_TEXTURE)
    $buf=[Drawing.Bitmap]::new(384,384,[Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $g=[Drawing.Graphics]::FromImage($buf)
    $g.InterpolationMode="HighQualityBicubic"
    $g.DrawImage($src,0,0,384,384)
    $g.Dispose()
    $out=[System.IO.MemoryStream]::new()
    $buf.Save($out,[Drawing.Imaging.ImageFormat]::Png)
    [Convert]::ToBase64String($out.ToArray())
    $out.Dispose()
    $buf.Dispose()
    $src.Dispose()
    """
    return base64.b64decode(subprocess.check_output(["pwsh","-NoProfile","-Command",script],
                            env=dict(os.environ,PROP_TEXTURE=str(path.resolve(strict=True)))))


def seat_crags(doc, views, parts, origin, crags):
    # All three supplied variants share one UV atlas. Retain the original
    # mine's support columns and keep each replacement in its old slot.
    atlas = texture(doc, views, supplied(ROCK.format(1))[1], prop_atlas(ROCK.format(1)))
    for slot, (variant, crown, scale, yaw) in enumerate(crags, start=5):
        part = parts[slot]
        require(doc["accessors"][part["indices"]]["count"] == 118*3, "unexpected mine overhang")
        mesh = list(place(ROCK.format(variant), origin, crown, scale, yaw=yaw))
        x, y, z = (value-base for value, base in zip(crown, origin))
        xs, ys, zs = zip(*(p for p, _, _ in mesh))
        dx, dz = x-(min(xs)+max(xs))/2, z-(min(zs)+max(zs))/2
        dy = y - min(ys) - .88
        rows = [((a+dx, b+dy, c+dz), n, uv) for (a,b,c), n, uv in mesh]
        streams(doc, views, part, rows)
        doc["materials"][part["material"]]["pbrMetallicRoughness"].update(
            baseColorTexture=atlas, baseColorFactor=[.65, .77, .87, 1.])


def fixture(path, raw=None):
    """Replace only the reviewed fixtures, retaining other appearance passes."""
    name = Path(path).stem
    require(name in NAMES, f"not a fixture ridge: {path}")
    if raw is None:
        raw = (MODELS / f"{name}.glb").read_bytes()
    doc, views = decode(raw)
    extras = doc["asset"].setdefault("extras", {})
    if extras.get("mountainFixtures") == 1:
        return raw
    parts = doc["meshes"][0]["primitives"]
    origins, reset = anchors()
    origin = origins[name]
    if name in CRAGS:
        seat_crags(doc, views, parts, origin, CRAGS[name])
        extras["mountainFixtures"] = 1
        return encode(doc, views)
    if name in OVERLOOK:
        start, anchor = OVERLOOK[name]
        source, slots, counts = LANTERN, (start, start+1), (60, 60)
    elif name in reset:
        source, slots, counts = SHRINE, (2, 3), (60, 60)
    elif name == TABLE:
        source, slots, counts = BENCH, (10,), (56,)
    elif name == MALLET:
        source, slots, counts = HAMMER, (1,), (28,)
    else:
        source, slots, counts = LANTERN, (2,), (56,)
    for slot, count in zip(slots, counts, strict=True):
        require(doc["accessors"][parts[slot]["indices"]]["count"] == 3*count,
                f"{name} primitive {slot} no longer matches the reviewed fixture")
    albedo = texture(doc, views, supplied(source)[1], prop_atlas(source))
    for slot in slots:
        material = doc["materials"][parts[slot]["material"]]
        material["pbrMetallicRoughness"] = dict(baseColorTexture=albedo,
            baseColorFactor=[1., 1., 1., 1.], metallicFactor=0., roughnessFactor=.82)
    if name in OVERLOOK:
        # Preserve both original primitive slots. Partition the pack lantern
        # along the roof line using whole triangles and one shared albedo.
        lamp = list(place(LANTERN, origin, anchor, (.72,)*3))
        base, lid = [], []
        for j in range(0, len(lamp), 3):
            tri = lamp[j:j+3]
            (lid if min(p[1] for p, _, _ in tri) > anchor[1]+.79 else base).extend(tri)
        streams(doc, views, parts[start], base, indexed=True)
        streams(doc, views, parts[start+1], lid, indexed=True)
    elif name in reset:
        station(doc, views, parts, origin, reset, reset[name])
    elif name == TABLE:
        # The carved study remains centered on the slab at y=3.09.
        streams(doc, views, parts[10], place(BENCH, origin, (.25, 2.036, 42.51), (.79, 1.14, .79)))
    elif name == MALLET:
        # The original left table leg lived in the neighbouring tile. Reuse
        # its material slot for the mallet resting to the left of the carving.
        rows = list(place(HAMMER, origin, (-.63, 0., 42.40), (.78,)*3, 80, 67))
        lift = 3.09 - min(p[1] for p, _, _ in rows)
        streams(doc, views, parts[1], [((a, b+lift, c), n, uv) for (a,b,c), n, uv in rows])
    else:
        # Centre both lantern soles on the same tread. Clear the walking lane.
        lamps = [v for x in (4.38, 6.82) for v in
                 place(LANTERN, origin, (x, 2.374, 42.72), (.86,)*3)]
        streams(doc, views, parts[2], lamps)
    extras["mountainFixtures"] = 1
    return encode(doc, views)


def stage(output, names=NAMES):
    require(output.resolve().is_relative_to(Path("target").resolve()), "stage under target/")
    output.mkdir(parents=True, exist_ok=True)
    manifest = {}
    for name in names:
        path = MODELS / f"{name}.glb"
        raw = path.read_bytes()
        data = fixture(path, raw)
        doc, views = decode(data)
        manifest[path.relative_to(ASSETS).as_posix()] = dict(
            original_fingerprint=sha256(raw).hexdigest(), fingerprint=sha256(data).hexdigest(),
            bytes=len(data), geometry_sha256=_geometry(doc, views),
            primitives=len(doc["meshes"][0]["primitives"]))
        (output / path.name).write_bytes(data)
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2)+"\n", encoding="utf8", newline="\n")
    print(f"Staged {len(manifest)} ridge files under {output}")


if __name__ == "__main__":
    parser = ArgumentParser()
    parser.add_argument("--output", type=Path, default=Path("target/mountain-fixtures"))
    parser.add_argument("--third-only", action="store_true")
    args = parser.parse_args()
    stage(args.output, THIRD if args.third_only else NAMES)

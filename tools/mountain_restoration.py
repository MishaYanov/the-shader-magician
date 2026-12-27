"""Repair the decimated mountain bake. Run from game root, add --install to apply.

Match exact Blender source topology before changing a triangle stream. Keep the
author's path mesh, whole scene graph, collision, puzzle transforms and UV images.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
from math import cos, sin, hypot, tau
from pathlib import Path
import struct

from art_pass import cross, sub, unit
from keeper_import import install, require
from landscape_heights import Ground
from landscape_meadow import _geometry, _rows, FORMATS

ASSETS = Path("assets")
MODELS = ASSETS / "models/hollow-mountains"
BACKUP = Path("authoring/art-pass/originals/mountain-restoration")
CATALOG = ASSETS / "asset-catalog.json"
STAMP = "mountainRestoration"


def baseline(path):
    saved = BACKUP / path.name
    return (saved if saved.exists() else path).read_bytes()


def decode(raw):
    end = 20 + struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20:end])
    binary = memoryview(raw)[end + 8:]
    return doc, [binary[v["byteOffset"]:v["byteOffset"] + v["byteLength"]] for v in doc["bufferViews"]]


def encode(doc, views):
    doc["asset"].setdefault("extras", {})[STAMP] = 1
    body = bytearray()
    for v, data in zip(doc["bufferViews"], views, strict=True):
        v.update(byteOffset=len(body), byteLength=len(data))
        body.extend(data)
        body.extend(bytes(-len(body) % 4))
    doc["buffers"][0]["byteLength"] = len(body)
    header = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode()
    header += b" " * (-len(header) % 4)
    return (struct.pack("<4sIII4s", b"glTF", 2, 28 + len(header) + len(body), len(header), b"JSON")
            + header + struct.pack("<I4s", len(body), b"BIN\0") + body)


def replace_stream(doc, views, prim, triangles):
    positions, normals, uvs = [], [], []
    for a, b, c in triangles:
        n = unit(cross(sub(b, a), sub(c, a)))
        omit = max(range(3), key=lambda k: abs(n[k]))
        for p in (a, b, c):
            normals.append(n)
            positions.append(p)
            uvs.append(tuple(x / 2.65 for j, x in enumerate(p) if j != omit))
    attrs = prim["attributes"]
    keys = attrs["POSITION"], attrs["NORMAL"], attrs["TEXCOORD_0"], prim["indices"]
    require(bool(positions), "empty material")
    for index, rows in zip(keys, [positions, normals, uvs, [(i,) for i in range(len(positions))]]):
        acc = doc["accessors"][index]
        pack = struct.Struct(FORMATS[acc["type"]]).pack
        views[acc["bufferView"]] = b"".join(pack(*row) for row in rows)
        acc["count"] = len(rows)
        if "min" in acc:
            packed = list(_rows(doc, views, index))
            acc["min"] = list(map(min, zip(*packed)))
            acc["max"] = list(map(max, zip(*packed)))


def dot(a, b):
    return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]


def closed_rock(vertices):
    """Recover a sealed convex skin directly from one fractured stone's points."""
    points = list(dict.fromkeys(vertices))
    a = min(points)
    b = max(points, key=lambda p: hypot(*sub(p, a)))
    c = max(points, key=lambda p: hypot(*cross(sub(b, a), sub(p, a))))
    axis = cross(sub(b, a), sub(c, a))
    d = max(points, key=lambda p: abs(dot(axis, sub(p, a))))
    center = tuple(sum(v) / 4 for v in zip(a, b, c, d))

    def plane(x, y, z):
        n = unit(cross(sub(y, x), sub(z, x)))
        if dot(n, sub(center, x)) > 0:
            n = tuple(-v for v in n)
            y, z = z, y
        return (x, y, z), n, dot(n, x)

    faces = [plane(a, b, c), plane(b, c, d), plane(c, d, a), plane(d, a, b)]
    for p in points:
        kept, rim = [], {}
        for face in faces:
            (x, y, z), normal, distance = face
            if dot(normal, p) <= distance + 1e-7:
                kept.append(face)
                continue
            for s, t in ((x, y), (y, z), (z, x)):
                if (t, s) in rim:
                    del rim[t, s]
                else:
                    rim[s, t] = True
        faces = kept + [plane(u, v, p) for u, v in rim]
    result = [tri for tri, _, _ in faces]
    edges = Counter((p, q) for tri in result for p, q in zip(tri, tri[1:] + tri[:1]))
    require(all(n == 1 and edges[q, p] == 1 for (p, q), n in edges.items()), "open rock")
    return result


def signature(points):
    indices = {}
    return tuple(indices.setdefault(p, len(indices)) for p in points)


def template(name, i, count):
    doc, views = decode(baseline(MODELS / f"{name}.glb"))
    p = doc["meshes"][0]["primitives"][i]
    return signature(list(_rows(doc, views, p["attributes"]["POSITION"]))[:count * 3])


def parts(points, sources):
    # Only complete matches at triangle boundaries qualify. This also protects
    # adjoining path and sculpture faces sharing one of the rock materials.
    i = 0
    while i < len(points):
        for kind, pattern in sources.items():
            if (points[i:i+15] and signature(points[i:i+15]) == pattern[:15]
                    and signature(points[i:i+len(pattern)]) == pattern):
                yield kind, points[i:i+len(pattern)]
                i += len(pattern)
                break
        else:
            yield None, points[i:i+3]
            i += 3


def prism(out, rings):
    # Rings wind clockwise viewed from above. All side quads share their edges.
    for lower, upper in zip(rings, rings[1:]):
        for i in range(len(lower)):
            a, b, c, d = lower[i-1], upper[i-1], upper[i], lower[i]
            out.extend([(a, b, c), (a, c, d)])
    for ring in [rings[0], rings[-1][::-1]]:
        for i in range(1, len(ring)-1):
            out.append((ring[0], ring[i], ring[i+1]))


def column(index, w, d):
    # The top plane follows the authored collision origin precisely. Tuck all
    # masonry into the shaft instead of piercing the deck with the old spire.
    rock, slate, patina, bronze, stone, sun, glow = data = [[] for _ in range(7)]

    def block(mat, x, z, u, v, bottom, top, cut, bevel):
        rings = []
        for y, inset in [(bottom, 0), (top-bevel, 0), (top, bevel)]:
            a, b = u-inset, v-inset
            rings.append([(x+dx, y, z+dz) for dx, dz in (
                (-a+cut, -b), (a-cut, -b), (a, -b+cut), (a, b-cut),
                (a-cut, b), (-a+cut, b), (-a, b-cut), (-a, -b+cut))])
        prism(mat, rings)

    block(rock, 0, 0, w-.25, d-.25, -22.5, -.69, .37, .08)
    for y in [-4.75, -3.35, -1.95]:
        block(slate, 0, 0, w-.19, d-.19, y-.18, y, .36, .045)
    block(slate, 0, 0, w-.115, d-.11, -1.1, -.59, .26, .04)
    block(patina, 0, 0, w-.078, d-.075, -.66, -.43, .215, .025)
    block(bronze, 0, 0, w-.042, d-.04, -.49, -.37, .17, .018)
    block(stone, 0, 0, w-.018, d-.018, -.41, -.09, .12, .022)
    # Tight staggered flagstones with a warm surround and recessed, luminous
    # mineral inlay. No coplanar painting or freestanding puzzle symbols.
    for sign in [-1, 1]:
        block(stone, 0, sign*(d-.235), w-.02, .217, -.14, 0, .095, .018)
        block(patina, 0, sign*(d-.235), w-.18, .068, -.05, .003, .032, .006)
        block(glow, 0, sign*(d-.235), w-.26, .033, -.04, .006, .018, .004)
        block(glow, 0, sign*(d-.066), w-.32, .018, -.588, -.528, .009, .004)
    span = d-.46
    for row in range(3):
        z = (row-1)*span*2/3
        split = w * (.28 if (row+index)%2 else -.28)
        for left, right in [(-w+.02, split-.005), (split+.005, w-.02)]:
            block(sun, (left+right)*.5, z, (right-left)*.5, span/3-.005, -.14, 0, .04, .013)
    require(max(p[1] for group in data for tri in group for p in tri) <= .006, "deck obstruction")
    return data

def shoulder(x, z, count, lower, top, radius):
    return [[(x + r*cos(i*tau/count), y, z + r*sin(i*tau/count)) for i in range(count)]
            for r, y in [(radius*1.1, lower), (radius, top-.08), (radius*.8, top)]]


def preview(w, d):
    # The old transverse bars filled the camera at the bank. Keep both long
    # edges and turn their tips inward, leaving the player's sightline clear.
    tris = []
    for sign in (-1, 1):
        for x, z, width, depth in [(0, sign*(d-.11), w-.09, .043),
                                  (w-.13, sign*(d-.31), .04, .16),
                                  (.13-w, sign*(d-.31), .04, .16)]:
            prism(tris, [[(x+i*width, y, z+j*depth) for i, j in
                         [(-1, -1), (1, -1), (1, 1), (-1, 1)]] for y in (.03, .102)])
    return tris


def overlook(name, i, pts, dx, dz):
    # The stairs climbed 1.24 m above the catch floor and extended 2.38 m
    # out over empty space. Return the landing to its real edge and move
    # both bronze-capped finials with it. The higher switchback stays intact.
    if name == "Ridge09_9_9" and i < 2:
        if i == 0:
            return [(-18.86 + (x+dx+21.05)*.65 - dx,
                     10.96 - (11.18 + .17*(j//84) - y), -12.25+(z+dz+10.19)*.3-dz)
                    for j, (x, y, z) in enumerate(pts)]
        return [(-18.86+(x+dx+21.04)*.65-dx, y-1.21, -14.69+(z+dz+17.08)*.89-dz)
                for x, y, z in pts]
    shift = 2.24 if name == "Ridge09_8_9" else -.02
    return [(x+shift, y-1.12, z+2.26) for x, y, z in pts]


def repair(name, raw, origin, columns, path, sources, stats):
    doc, views = decode(raw)
    prims = doc["meshes"][0]["primitives"]
    delta_x, _, delta_z = origin
    changed = False
    if name.startswith("Ghost"):
        _, _, w, d, _ = columns[int(name[5:])]
        replace_stream(doc, views, prims[0], preview(w, d))
        changed = True
        stats["previews"] += 1
    elif name.startswith("Column"):
        j = int(name[6:])
        _, _, w, d, _ = columns[j]
        for prim, tris in zip(prims, column(j, w, d), strict=True):
            replace_stream(doc, views, prim, tris)
        changed = True
        stats["decks"] += 1
    else:
        for i, prim in enumerate(prims):
            pts = list(_rows(doc, views, prim["attributes"]["POSITION"]))
            if len(pts) > 4000 * 3:
                continue  # Preserve the original pathway ribbons and distant ridgelines.
            require(all(j == k for j, (k,) in enumerate(_rows(doc, views, prim["indices"]))),
                    f"unexpected indexed source {name}")
            tris = []
            modified = False
            if name == "Ridge09_9_9" or name == "Ridge09_8_9" and i < 2:
                pts = overlook(name, i, pts, delta_x, delta_z)
                modified = True
            for kind, part in parts(pts, sources):
                if kind == "post" and name.startswith("Ridge09_") and name.endswith("_8"):
                    x, _, z = [(min(row)+max(row))*.5 for row in zip(*part)]
                    prism(tris, shoulder(x, z, 9, -9.74, 11.96, .18))
                elif kind in ("cap", "tower"):
                    if name == "Ridge01_9_9":
                        part = [(x, min(y, 11.04) if -19 < x+delta_x < -14.8 and z+delta_z < -13.2
                                 else y, z) for x, y, z in part]
                    tris.extend(closed_rock(part))
                elif kind == "slab" and name.startswith(("Ridge01_", "Ridge09_", "Ridge07_")):
                    x, y, z = [(min(row)+max(row))*.5 for row in zip(*part)]
                    ground = path.at(x+delta_x, z+delta_z, y-1.1, y+.45)
                    if ground and y-ground[0] > .015:
                        drop = y-ground[0] + .01
                        part = [(a, b-drop, c) for a, b, c in part]
                        stats["settled"] += 1
                    tris.extend(closed_rock(part))
                else:
                    tris.extend(zip(*[iter(part)]*3))
                    continue
                stats[kind] += 1
                modified = True
            if name == "Ridge07_10_11" and i == 3:
                # Recess the bearing wall behind the giant's shoulders. Its
                # projecting brow supports the overhanging row of capstones.
                rings = []
                for y, radius in [(0, .84), (10.5, .89), (12.64, .99), (14.48, .94)]:
                    rings.append([(5.6-delta_x + 8.1*radius*cos(j*tau/13),
                                   y+.31*sin(2.4*j), 34.3-delta_z + 4.45*radius*sin(j*tau/13))
                                  for j in range(13)])
                prism(tris, rings)
                modified = True
            if modified:
                replace_stream(doc, views, prim, tris)
                changed = True
    if not changed:
        return None
    return encode(doc, views), _geometry(doc, views)


def run(apply):
    scene = json.loads((ASSETS / "scenes/hollow-mountains.json").read_bytes())
    origins = {e["name"]: e["transform"]["position"] for e in scene["entities"]}
    game = Path("gameplay/areas/hollow-mountains/mountain_map.rs").read_text(encoding="utf8")
    columns = json.loads("[" + game.split("pub const COLUMNS:")[1].split("= &[")[1]
                         .split("];")[0].strip().rstrip(",") + "]")
    trail = Ground()
    trail.add("models/hollow-mountains/Ridge01_10_10.glb", lambda name: name in (
        "Ridge01_10_101", "Ridge01_10_102"), origins["Ridge01_10_10"])
    for name, center in origins.items():
        if name.startswith("Ridge03"):
            trail.add(f"models/hollow-mountains/{name}.glb", lambda label: label == name+"1", center)
    sources = {"tower": template("Ridge07_10_11", 0, 100),
               "cap": template("Ridge07_10_11", 1, 100),
               "slab": template("Ridge09_11_8", 2, 28),
               "post": template("Ridge09_10_8", 0, 219)}
    catalog = CATALOG.read_bytes()
    records = {r["path"]: r for r in json.loads(catalog)["assets"]}
    patches, changes, backups, stats = [], {}, {}, Counter()

    def block(record):
        newline = "\r\n" if b"\r\n" in catalog else "\n"
        return json.dumps(record, indent=2, ensure_ascii=False).replace("\n", newline+"    ").encode()

    for file in sorted(MODELS.glob("*.glb")):
        name = file.stem
        if not (name.startswith(("Column", "Ghost")) or name.startswith(("Ridge01_", "Ridge02_", "Ridge07_", "Ridge09_"))
                and name in origins and name != "Ridge02_10_10"):
            continue
        original = baseline(file)
        require(not decode(original)[0]["asset"].get("extras", {}).get(STAMP), f"missing original {name}")
        repaired = repair(name, original, origins.get(name, (0, 0, 0)), columns, trail, sources, stats)
        if repaired is None:
            continue
        new, digest = repaired
        old = file.read_bytes()
        record = records[file.relative_to(ASSETS).as_posix()]
        mesh, = record["meshes"]
        require(record["fingerprint"] == sha256(old).hexdigest() and len(old) == record["bytes"]
                and mesh["identity"]["geometry_sha256"] == _geometry(*decode(old)), f"catalog mismatch {name}")
        if old == new:
            continue
        require(old == original or decode(old)[0]["asset"].get("extras", {}).get(STAMP), f"unexpected bake {name}")
        saved = BACKUP / file.name
        if not saved.exists():
            backups[saved] = original
        previous = block(record)
        record.update(fingerprint=sha256(new).hexdigest(), bytes=len(new), revision=record["revision"]+1)
        mesh["identity"]["geometry_sha256"] = digest
        patches.append((previous, block(record)))
        changes[file] = old, new

    print(dict(stats), len(changes), "models changed")
    require(stats["decks"] == stats["previews"] == 14 and stats["post"] == 16
            and stats["settled"] >= 3, "unexpected source")
    if changes:
        # Start with the latest book and preserve unrelated concurrent changes byte-for-byte.
        before = after = CATALOG.read_bytes()
        for old, new in patches:
            require(after.count(old) == 1, "catalog entry changed while baking")
            after = after.replace(old, new)
        if apply:
            changes[CATALOG] = before, after
            install(backups, changes)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--install", action="store_true")
    run(parser.parse_args().install)

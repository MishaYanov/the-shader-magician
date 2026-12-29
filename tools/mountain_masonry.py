"""Seal the mine and summit shards, restore Wildlands pines and dress the trail.

Run at the game root. Default is a dry run. --install checks the current catalog
and preserves the source art for a repeatable pass after mountain_restoration.
"""
from collections import Counter
from functools import cache
from hashlib import sha256
from math import cos, sin, hypot, tau
from pathlib import Path
import argparse
import base64
import subprocess
import zlib
import json
import struct

from art_pass import cross, sub, unit
from keeper_import import install, require
from landscape_heights import Ground, route
from landscape_meadow import _geometry, _rows, FORMATS
from mountain_restoration import (ASSETS, CATALOG, MODELS, closed_rock, decode, dot,
                                  encode, parts, template)
from texture_ground import TILES, tile

BACKUPS = Path("authoring/art-pass/originals/mountain-masonry")
STAMP = "mountainMasonry"
TILES["shale"] = (TILES["rock"][0], 2.3, 512)
TILES["trunk"] = ("nature/trees/wildlands/T_Bark_Trunk_BaseColor.png", 1., 128)


def positions(doc, views, p):
    return list(_rows(doc, views, p["attributes"]["POSITION"]))


def streams(doc, views, p, vertices, *, indexed=False):
    """Retain primitive order and existing mesh IDs, including mixed path/stone surfaces."""
    if indexed:
        # Only identical position/normal/UV triples may share an index.
        slots = {}
        indices = [(slots.setdefault(row, len(slots)),) for row in vertices]
        vertices = list(slots)
    else:
        vertices = list(vertices)
        indices = [(i,) for i in range(len(vertices))]
    xyz, normals, uv = zip(*vertices)
    a = p["attributes"]
    for idx, rows in zip([a["POSITION"], a["NORMAL"], a["TEXCOORD_0"], p["indices"]],
                         [xyz, normals, uv, indices], strict=True):
        acc = doc["accessors"][idx]
        pack = struct.Struct(FORMATS[acc["type"]]).pack
        views[acc["bufferView"]] = b"".join(pack(*row) for row in rows)
        acc["count"] = len(rows)
        if "min" in acc:
            cols = list(zip(*_rows(doc, views, idx)))
            acc.update(min=list(map(min, cols)), max=list(map(max, cols)))


def texture(doc, views, label, png):
    textures = doc.setdefault("textures", [])
    images = doc.setdefault("images", [])
    doc.setdefault("samplers", [dict(wrapS=10497, wrapT=10497, magFilter=9729, minFilter=9987)])
    textures.append(dict(sampler=0, source=len(images)))
    images.append(dict(name=label, bufferView=len(views), mimeType="image/png"))
    doc["bufferViews"].append(dict(buffer=0, byteOffset=0, byteLength=len(png)))
    views.append(png)
    return {"index": len(textures)-1}


@cache
def pine_texture():
    """Use the Wildlands foliage atlas and its matching packed branch coverage.
    Luminance thresholding the albedo drops dim needles and fills empty gaps.
    """
    script = r"""
      $ErrorActionPreference = 'Stop'
      Add-Type -AssemblyName System.Drawing
      foreach ($suffix in @('_BaseColor','OcclusionRoughness_SSS')) {
          $src = [Drawing.Bitmap]::FromFile((Resolve-Path "assets/library/textures/nature/trees/wildlands/T_Pine_Leaves_2$suffix.png"))
          $b = [Drawing.Bitmap]::new($src,512,512)
          $d = $b.LockBits([Drawing.Rectangle]::new(0,0,512,512),'ReadOnly','Format32bppArgb')
          $buf = [byte[]]::new(512*512*4)
          [Runtime.InteropServices.Marshal]::Copy($d.Scan0,$buf,0,$buf.Length)
          $b.UnlockBits($d)
          $b.Dispose()
          $src.Dispose()
          [Convert]::ToBase64String($buf)
      }
    """
    raw, packed = [base64.b64decode(line) for line in
                   subprocess.check_output(["pwsh","-NoProfile","-Command",script]).splitlines()]
    require(len(raw) == len(packed) == 512*512*4, "pine atlas size")
    scan = bytearray()
    for i,(b,g,r,_) in enumerate(struct.iter_unpack("4B",raw)):
        if i%512==0:
            scan.append(0)
        # Alpha test has only two outcomes. Store the 512px silhouettes
        # exactly at the material cutoff. Quantize visible needle tones
        # as a group, reserving a gutter for filtering at the edges.
        alpha = 255 if packed[4*i+2] >= 34 else 0
        if not alpha:
            scan.extend((68,88,54,0))
        else:
            scan.extend((min(255,8*round(r*.91/8)),min(255,8*round(g*1.19/8)),
                         min(255,8*round(b*1.65/8)),alpha))

    def chunk(name, data):
        return struct.pack(">I",len(data))+name+data+struct.pack(">I",zlib.crc32(name+data))

    header = struct.pack(">IIBBBBB",512,512,8,6,0,0,0)
    return (b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",header)+chunk(b"IDAT",zlib.compress(scan,9))
            +chunk(b"IEND",b""))


def pine_source(size, x, z):
    # Pick by shortest distance from any playable floor, not from district
    # origin. The compact bake does not support per-tree LOD switches.
    nearest = float("inf")
    for a,b,w,d,_,angle,_ in floors():
        c, s = cos(angle), sin(angle)
        dx,dz = x-a,z-b
        gap = hypot(max(0.,abs(c*dx-s*dz)-w), max(0.,abs(s*dx+c*dz)-d))
        nearest = min(gap, nearest)
    detail = "" if nearest < 3.5 else "LOD1" if nearest < 14. else "LOD2"
    return f"models/forestwalk/WoodSMPine{size}1001{detail}.glb"


@cache
def pine(source):
    """Use the imported branches, bark, normals and texture coordinates."""
    data = (ASSETS / source).read_bytes()
    n = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20:20+n])

    def raw(idx):
        v = doc["bufferViews"][idx]
        start = 28+n+v.get("byteOffset", 0)
        return data[start:start+v["byteLength"]]

    def rows(i):
        a = doc["accessors"][i]
        fmt = "<H" if a["componentType"] == 5123 else FORMATS[a["type"]]
        return list(struct.iter_unpack(fmt, raw(a["bufferView"])))

    bark, needles = [], []
    for prim in doc["meshes"][0]["primitives"]:
        m = doc["materials"][prim["material"]]
        foliage = m.get("alphaMode") == "MASK"
        vertices = list(zip(*(rows(prim["attributes"][key]) for key in
                              ("POSITION", "NORMAL", "TEXCOORD_0")), strict=True))
        (needles if foliage else bark).extend(vertices[i] for i, in rows(prim["indices"]))
    lo = min(p[1] for p, _, _ in bark)
    hi = max(p[1] for p, _, _ in needles)
    foot = [p for p, _, _ in bark if p[1] <= lo+.12*(hi-lo)]
    center = tuple((min(c)+max(c))/2 for c in zip(*foot))
    return bark, needles, center[0], lo, center[2], hi-lo


def planting_site(terrain, x, y, z):
    """Check the trunk footprint on the finished rock, including near a lip."""
    for radius in (0., .25, .5):
        options = []
        for i in range(24 if radius else 1):
            u, v = x + radius*cos(i*tau/24), z + radius*sin(i*tau/24)
            hit = terrain.at(u, v, y-6., y+4.)
            if hit and all(terrain.at(u+dx, v+dz, hit[0]-.29, hit[0]+.29)
                           for dx,dz in ((.16,0),(-.16,0),(0,.16),(0,-.16))):
                options.append((u, hit[0], v))
        if options:
            return min(options, key=lambda site: abs(site[1]-y))
    raise ValueError(f"unrooted pine at {x},{y},{z}")


def forest(doc, views, prims, i, origin, terrain, stats):
    layers = prims[i:i+3]
    branches, trunks, frost = [positions(doc, views, p) for p in layers]
    count = len(branches)//111
    require([len(x) for x in (branches, trunks, frost)] == [111*count, 192*count, 219*count],
            "unrecognized tree template")
    canopy, wood, tips = [], [], []
    for k in range(count):
        stem = trunks[k*192:(k+1)*192]
        x, y, z = min(stem, key=lambda v: v[1])
        height = max(v[1] for v in stem)-y
        a, b = origin[0]+x, origin[2]+z
        # Two old trees at the quarry mouth hung outside the trail apron.
        if abs(a+30.85)<.1 and abs(b-12.1)<.1:
            x += .75
            z -= 1.2
        if abs(a+22.78)<.1 and abs(b-19.03)<.1:
            z += 2.1
        site = planting_site(terrain, x+origin[0], y+origin[1], z+origin[2])
        doc["asset"].setdefault("extras",{}).setdefault("pineRoots",[]).append(site)
        x, soil, z = sub(site, origin)
        source = pine_source("Small" if k%3 or height < 4.5 else "Medium", x+origin[0], z+origin[2])
        doc["asset"].setdefault("extras",{}).setdefault("pineSources",[]).append(source)
        bark, leaves, u, low, v, h = pine(source)
        scale = height/h
        angle = a*2.41+b*.89
        c, s = cos(angle), sin(angle)

        def place(vertex):
            (px, py, pz), (nx, ny, nz), uv = vertex
            dx, dz = px-u, pz-v
            return ((x+scale*(dx*c-dz*s), soil-.2+scale*(py-low), z+scale*(dx*s+dz*c)),
                    (nx*c-nz*s, ny, nx*s+nz*c), uv)

        wood.extend(map(place, bark))
        # Use a cooler tint for crowns. Keep each triangle and its source UVs intact.
        for j in range(0, len(leaves), 3):
            tri = leaves[j:j+3]
            layer = tips if sum(pt[0][1] for pt in tri)/3 > low+.63*h else canopy
            layer.extend(map(place, tri))
        stats["pines"] += 1
    leaf = texture(doc, views, "Wildlands pine needles", pine_texture())
    trunk = texture(doc, views, "Wildlands bark", tile("trunk"))
    for p, rows, tint in zip(layers, [canopy, wood, tips],
                             [(.56,.74,.79), (.22,.115,.065), (.79,.91,1.)], strict=True):
        streams(doc, views, p, rows, indexed=True)
        material = doc["materials"][p["material"]]
        if rows is not wood:
            material.update(alphaMode="MASK", alphaCutoff=.4, doubleSided=True)
        material["pbrMetallicRoughness"].update(baseColorFactor=[*tint, 1.],
                                                baseColorTexture=trunk if rows is wood else leaf)


def check_lane(hull, origin, floors):
    # Intersect the convex skin against vertical body segments on both routes.
    planes = []
    for a, b, c in hull:
        n = unit(cross(sub(b, a), sub(c, a)))
        planes.append((*n, dot(n,a)))
    limits = [(min(v)+offset,max(v)+offset) for offset,v in zip(origin,zip(*(p for t in hull for p in t)))]
    for x,z,w,d,y,angle,slope in floors:
        if any(a < lo-w-d-2 or a > hi+w+d+2 for a,(lo,hi) in zip((x,y,z),limits)):
            continue
        c,s = cos(angle),sin(angle)
        for side in [-1.,-.75,-.5,-.25,0.,.25,.5,.75,1.]:
            u = min(w,1.38)*side
            for v in [-d,0.,d]:
                px,pz = x+c*u+s*v-origin[0],z-s*u+c*v-origin[2]
                lo,hi = y+.16+slope*v,y+2.12+slope*v
                for nx,ny,nz,h in planes:
                    p = h-nx*px-nz*pz
                    if ny>1e-8:
                        hi = min(hi,p/ny)
                    elif ny< -1e-8:
                        lo = max(lo,p/ny)
                    elif p<0:
                        break
                    if lo>hi:
                        break
                else:
                    raise ValueError(f"rock enters walking lane at {x}, {z}")


def outcrop(points, origin, mine):
    """Fit two interlocking Wildlands rocks to a non-walkable buttress."""
    from mountain_fixtures import ROCK, place
    from random import Random
    bounds = [(min(c),max(c)) for c in zip(*points)]
    (x0,x1),(y0,y1),(z0,z1) = bounds
    x,z = (x0+x1)*.5,(z0+z1)*.5
    # Vary the exposed crown. The tall back row carries five mine caps,
    # so its top must still meet the authored overhang.
    rng = Random(str((round(x+origin[0],2),round(z+origin[2],2))))
    front = mine and z+origin[2] > 0
    if abs(x+origin[0]+12.785)<.08 and abs(z+origin[2]-6.71)<.08:
        z -= .5
    h = y1-y0
    upper = y1 + (rng.uniform(-2.1,.36) if front else .37 if mine else rng.uniform(-2.9,.4))
    # The foot disappears into the chasm. Sink the upper rock well below
    # the shoulder of the lower one so the seam cannot open from below.
    for k,(base,top,width) in enumerate(((y0,y0+h*.78,.92),(y0+h*.44,upper,.93))):
        variant = 2 if k==0 or not mine else 1
        pitch,yaw = rng.uniform(-16.,17.),rng.randrange(360)
        shape = list(place(ROCK.format(variant),(0.,)*3,(0.,)*3,(1.,)*3,pitch,yaw))
        extents = [(min(c),max(c)) for c in zip(*(p for p,_,_ in shape))]
        for shrink in (1.,.89,.76,.64):
            scale = [(limit*factor)/(hi-lo) for (lo,hi),limit,factor in zip(
                extents, (x1-x0,top-base,z1-z0), (width*shrink,1.,width*shrink))]
            target = (x,(base+top)*.5,z)
            shift = [q-(lo+hi)*s*.5 for q,(lo,hi),s in zip(target,extents,scale)]
            rows = [(tuple(b+a*t for a,b,t in zip(p,shift,scale)),
                     unit(tuple(a/t for a,t in zip(n,scale))),uv) for p,n,uv in shape]
            try:
                if mine:
                    check_lane(closed_rock([p for p,_,_ in rows]),origin,floors())
            except ValueError as error:
                if "walking lane" not in str(error) or shrink == .64:
                    raise
                continue
            yield from rows
            break


def skin(points, origin, kind, stats):
    x, y, z = [(min(c)+max(c))/2 + offset for c, offset in zip(zip(*points),origin)]
    if kind == "tower" and abs(x+12.785)<.08 and abs(z-6.71)<.08:
        # Leave the west bank's outside shoulder clear.
        points = [(a,b,c-.5) for a,b,c in points]
    hull = closed_rock(points)
    if kind != "slab":
        check_lane(hull, origin, floors())
    stats[kind] += 1
    for a,b,c in hull:
        n = unit(cross(sub(b,a),sub(c,a)))
        omit = max(range(3),key=lambda i:abs(n[i]))
        for p in (a,b,c):
            yield p,n,tuple((q+origin[i])/2.65 for i,q in enumerate(p) if i != omit)


floors = cache(route)


def texture_cliffs(doc, views, prims):
    # Two slate colours missed the original terrain palette. Reuse that
    # bake's atlas and the UVs from the closed hull, never the flat valley
    # floor that shares their tint. Do not touch trim or other materials.
    label = Path(TILES["rock"][0]).name
    image = next((i for i, item in enumerate(doc.get("textures", []))
                  if doc["images"][item["source"]].get("name") == label), None)
    changed = False
    for part in prims:
        pbr = doc["materials"][part["material"]]["pbrMetallicRoughness"]
        if "baseColorTexture" in pbr:
            continue
        tint = tuple(round(c, 3) for c in pbr["baseColorFactor"][:3])
        if tint not in {(.037, .062, .087), (.220, .263, .289)}:
            continue
        pos = doc["accessors"][part["attributes"]["POSITION"]]
        if pos["max"][1] - pos["min"][1] <= 4:
            continue
        if image is None:
            image = texture(doc, views, label, tile("rock"))["index"]
        pbr["baseColorTexture"] = {"index": image}
        changed = True
    return changed


def repair(name, data, origin, patterns, stats):
    doc, views = decode(data)
    prims = doc["meshes"][0]["primitives"]
    modified = False
    if name == "Ridge01_10_10":
        # Keep the actual trail ribbons. Use the pack's dirt detail in the
        # worn center with a cooler, finer shale margin and continuous UVs.
        shale = texture(doc, views, "Ancient rock", tile("shale"))
        dirt = texture(doc, views, "Trail dust", tile("dirt"))
        for p, tex, tint, span in [(prims[1], shale, (.39,.34,.31), 2.3),
                                   (prims[2], dirt, (.58,.43,.285), 2.8)]:
            pbr = doc["materials"][p["material"]]["pbrMetallicRoughness"]
            pbr.update(baseColorFactor=[*tint,1.],baseColorTexture=tex)
            uv = doc["accessors"][p["attributes"]["TEXCOORD_0"]]
            views[uv["bufferView"]] = b"".join(struct.pack("<ff", (x+origin[0])/span, (z+origin[2])/span)
                                                 for x,_,z in positions(doc, views, p))
        modified = True

    rock_atlas = None
    for i, p in enumerate(prims):
        if not name.startswith(("Ridge04_", "Ridge05_", "Ridge06_")) and not (name=="Ridge01_10_10" and i<2):
            continue
        m = doc["materials"][p["material"]]["pbrMetallicRoughness"]
        pts = positions(doc, views, p)
        if len(pts)<84:
            continue
        replacements = []
        cursor = 0
        for kind, part in parts(pts, patterns):
            # Exclude the walkable summit platform, bridge foundations and
            # cave. Only these two reviewed sets are free-standing cliffs.
            if kind == "tower" and (name.startswith("Ridge06_") or
                                    name.startswith("Ridge04_") and name != "Ridge04_11_8"):
                from mountain_fixtures import ROCK, prop_atlas, supplied
                if rock_atlas is None:
                    rock_atlas = texture(doc,views,supplied(ROCK.format(1))[1],prop_atlas(ROCK.format(1)))
                m.update(baseColorTexture=rock_atlas,baseColorFactor=[.55,.63,.71,1.])
                stats[kind] += 1
                stats["outcrops"] += 1
                extras = doc["asset"].setdefault("extras",{})
                extras.setdefault("outcrops",[]).append(i)
                replacements.append((cursor,len(part),list(outcrop(part,origin,name.startswith("Ridge06_")))))
            elif kind:
                replacements.append((cursor, len(part), list(skin(part, origin, kind, stats))))
            cursor += len(part)
        if replacements:
            require(all(j==n for j,(n,) in enumerate(_rows(doc, views, p["indices"]))), "indexed source")
            rows = list(zip(pts, *(_rows(doc, views, p["attributes"][key])
                                  for key in ("NORMAL","TEXCOORD_0")), strict=True))
            for start,count,new in reversed(replacements):
                rows[start:start+count] = new
            streams(doc, views, p, rows)
            modified = True
    if not texture_cliffs(doc, views, prims) and not modified:
        return
    doc["asset"].setdefault("extras",{})[STAMP] = 1
    return encode(doc, views), _geometry(doc, views)


def run(apply):
    from mountain_fixtures import NAMES, fixture
    from mountain_lights import SUMMIT, summit_lights
    scene = json.loads((ASSETS/"scenes/hollow-mountains.json").read_bytes())
    files = {ASSETS / c["data"]["model_path"]: e["transform"]["position"]
             for e in scene["entities"] for c in e["components"]
             if c["data"].get("model_path", "").startswith("models/hollow-mountains/Ridge")}
    originals = {p: (BACKUPS/p.name if (BACKUPS/p.name).exists() else p).read_bytes() for p in files}
    patterns = {"tower":template("Ridge07_10_11",0,100), "cap":template("Ridge07_10_11",1,100),
                "slab":template("Ridge09_11_8",2,28)}
    # Finish all neighboring rock districts before fitting any tree roots.
    terrain, stats, stone, trees = Ground(), Counter(), {}, {}
    for p, offset in files.items():
        if p.stem == "Ridge02_10_10":
            continue
        result = repair(p.stem, originals[p], offset, patterns, stats)
        if p.stem in NAMES:
            # Install the same supplied furniture on every repeat bake, even
            # for blocks with no pine or masonry repairs.
            raw = fixture(p, result[0] if result else originals[p])
            result = raw, _geometry(*decode(raw))
        if p.stem == SUMMIT:
            raw = summit_lights(p, result[0] if result else originals[p])
            result = raw, _geometry(*decode(raw))
        stone[p] = result
        data = result[0] if result else originals[p]
        doc, _ = decode(data)
        prims = doc["meshes"][0]["primitives"]
        trees[p] = [i for i, part in enumerate(prims)
                    if tuple(round(c,3) for c in doc["materials"][part["material"]]
                             ["pbrMetallicRoughness"]["baseColorFactor"][:3]) == (.013,.08,.085)]
        branches = {doc["materials"][layer["material"]]["name"]
                    for i in trees[p] for layer in prims[i:i+3]}
        terrain.add_mesh(data, lambda name: name not in branches, offset)
    old_catalog = new_catalog = CATALOG.read_bytes()
    records = {a["path"]:a for a in json.loads(old_catalog)["assets"]}
    changes, backups = {}, {}

    def block(record):
        newline = b"\r\n" if b"\r\n" in old_catalog else b"\n"
        return json.dumps(record,indent=2,ensure_ascii=False).encode().replace(b"\n", newline+b"    ")

    for p, offset in files.items():
        if p.stem == "Ridge02_10_10":
            continue
        require(STAMP not in decode(originals[p])[0]["asset"].get("extras",{}), f"missing original {p}")
        result = stone[p]
        if trees[p]:
            doc, views = decode(result[0] if result else originals[p])
            for i in trees[p]:
                forest(doc, views, doc["meshes"][0]["primitives"], i, offset, terrain, stats)
            doc["asset"].setdefault("extras",{})[STAMP] = 1
            result = encode(doc, views), _geometry(doc, views)
        if not result:
            continue
        new, digest = result
        old = p.read_bytes()
        rec = records[p.relative_to(ASSETS).as_posix()]
        mesh, = rec["meshes"]
        require(rec["fingerprint"] == sha256(old).hexdigest() and len(old) == rec["bytes"]
                and mesh["identity"]["geometry_sha256"] == _geometry(*decode(old)), f"catalog mismatch {p}")
        if old == new:
            continue
        stamps = decode(old)[0]["asset"].get("extras",{})
        require(old==originals[p] or stamps.get(STAMP) or stamps.get("mountainFixtures"), f"edited {p}")
        if not (BACKUPS/p.name).exists():
            backups[BACKUPS/p.name] = old
        previous = block(rec)
        rec.update(fingerprint=sha256(new).hexdigest(), bytes=len(new), revision=rec["revision"]+1)
        mesh["identity"]["geometry_sha256"] = digest
        require(new_catalog.count(previous)==1, f"catalog formatting {p}")
        new_catalog = new_catalog.replace(previous, block(rec))
        changes[p] = old, new
    print(dict(stats), len(changes), "models changed")
    require(stats == Counter(tower=37, cap=5, slab=13, pines=84, outcrops=27), "unexpected source topology")
    if apply and changes:
        changes[CATALOG] = old_catalog, new_catalog
        install(backups, changes)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--install", action="store_true")
    run(parser.parse_args().install)

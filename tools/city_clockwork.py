"""Build the City's hinged plates, bellows and rigid bull joints from the First Light bake.

Run at game root. Stage under target/clock-city, pass --install to replace the five GLBs.
Catalog metadata goes to the scratch folder for the project asset intake step.
"""
from collections import defaultdict
from base64 import b64encode, b64decode
from hashlib import sha256
from math import cos, sin, tau
from pathlib import Path
import json
import struct
import zlib
import sys

from art_pass import Mesh
from null_cloud import imported_normal

STAGE = Path("target/clock-city")



def unpack(raw):
    length = struct.unpack_from("<I", raw, 12)[0]
    return json.loads(raw[20:20 + length]), bytearray(raw[28 + length:])


def pack(g, b):
    g["buffers"][0]["byteLength"] = len(b)
    h = json.dumps(g, separators=(",", ":"), allow_nan=False).encode()
    h += b" " * (-len(h) % 4)
    return (struct.pack("<4sIII4s", b"glTF", 2, 28 + len(h) + len(b), len(h), b"JSON")
            + h + struct.pack("<I4s", len(b), b"BIN\0") + b)


def rows(g, b, i):
    a = g["accessors"][i]
    w = g["bufferViews"][a["bufferView"]]
    fmt = "<" + {"VEC3": "3f", "VEC2": "2f", "SCALAR": "I"}[a["type"]]
    begin = w.get("byteOffset", 0) + a.get("byteOffset", 0)
    step = w.get("byteStride", struct.calcsize(fmt))
    return [struct.unpack_from(fmt, b, begin + j * step) for j in range(a["count"])]


def geometry(g, data):
    prim = g["meshes"][0]["primitives"]
    digest = sha256(b"engine-mesh-geometry-v1" + struct.pack("<Q", len(prim)))
    for p in prim:
        pos, uv, normal = [rows(g, data, p["attributes"][k])
                           for k in ("POSITION", "TEXCOORD_0", "NORMAL")]
        assert len(pos) == len(uv) == len(normal)
        digest.update(struct.pack("<Q", len(pos)))
        for xyz, st, n in zip(pos, uv, normal):
            digest.update(struct.pack("<8f", *xyz, *st, *imported_normal(n)))
        indices = [i for (i,) in rows(g, data, p["indices"])]
        assert max(indices) < len(pos) and len(indices) % 3 == 0
        digest.update(struct.pack("<Q", len(indices)) + struct.pack(f"<{len(indices)}I", *indices))
    return digest.hexdigest()


def joint(material, x, y, z, span):
    # Connected shells from the original Blender file, including split
    # normals. Each upper leg ends just inside the matching hoof cuff.
    corner = (0 if x > 0 else 2) + (0 if z > 0 else 1)
    if material == "Iron":
        if y < 1. and abs(z) > 0.45:
            return 3 + corner
        if x > 1.5:
            return 2
        if x > 0.4 and span > 1.8:
            return 1
    if material == "Violet":
        if y < 0.4:
            return 7 + corner
        if x > 1.3 and y > 1.45 and span > 0.75:
            return 2
    if material == "Carbon":
        if y < 0.4:
            return 7 + corner
        if x > 1.9:
            return 2
        if x > 1.:
            return 1
    if material in ("Eye", "Porcelain") or (material == "Brass" and x > 1.4):
        return 2
    return 0


def partition(g, b, sign=False):
    groups = defaultdict(list)
    for p in g["meshes"][0]["primitives"]:
        vertices = rows(g, b, p["attributes"]["POSITION"])
        pos = [tuple(round(v, 3) for v in q) for q in vertices]
        ix = [v for (v,) in rows(g, b, p["indices"])]
        material = g["materials"][p["material"]]["name"]
        parts = {}
        for j in range(0, len(ix), 3):
            xyz = {pos[i] for i in ix[j:j + 3]}
            merged = xyz.union(*(parts.get(k, ()) for k in xyz))
            for k in merged:
                parts[k] = merged
        buckets = defaultdict(list)
        for j in range(0, len(ix), 3):
            dims = list(zip(*parts[pos[ix[j]]]))
            x, y, z = [(max(q) + min(q)) / 2 for q in dims]
            span = max(max(q) - min(q) for q in dims)
            key = int(y > 1.32) if sign else joint(material, x, y, z, span)
            buckets[key].extend(ix[j:j + 3])
        for key, ids in buckets.items():
            view = dict(buffer=0, byteOffset=len(b), byteLength=4 * len(ids), target=34963)
            b.extend(struct.pack(f"<{len(ids)}I", *ids))
            a = dict(bufferView=len(g["bufferViews"]), count=len(ids), type="SCALAR", componentType=5125)
            g["bufferViews"].append(view)
            groups[key].append(dict(p, indices=len(g["accessors"]), extras=dict(joint=key)))
            g["accessors"].append(a)
    g["meshes"][0]["primitives"] = [p for key in sorted(groups) for p in groups[key]]
    print("Draw joints", [p["extras"]["joint"] for p in g["meshes"][0]["primitives"]])


def blank():
    m = Mesh.__new__(Mesh)
    m.doc = {"meshes": [{}]}
    m.materials, m.tris = {}, []
    return m


def attach(g, b, m):
    extra, block = unpack(m.encode()[0])
    views, accessors, materials = (len(g[x]) for x in ("bufferViews", "accessors", "materials"))
    for v in extra["bufferViews"]:
        v["byteOffset"] += len(b)
    for a in extra["accessors"]:
        a["bufferView"] += views
    for p in extra["meshes"][0]["primitives"]:
        p["material"] += materials
        p["indices"] += accessors
        for k in p["attributes"]:
            p["attributes"][k] += accessors
        g["meshes"][0]["primitives"].append(p)
    for k in ("materials", "bufferViews", "accessors"):
        g[k].extend(extra[k])
    b.extend(block)


def bellows(g, b):
    partition(g, b, True)
    m = blank()
    leather = m.mat("Folded oxhide", (.35, .076, .043))
    crease = m.mat("Gussets", (.094, .018, .012))
    wood = m.mat("Riveted ash boards", (.34, .15, .056))
    brass = m.mat("Horn fittings", (.69, .38, .09), .28)
    for i, z in enumerate((-.54, .54)):
        # Broad oval ribs taper into a narrow spout. A lash binds each
        # folded skin to its two wooden end plates.
        for j in range(12):
            x = 1.24 + j * .113
            r = .51 if not j % 2 else .37
            m.tube(leather if j % 2 else crease, (x, .63, z), (x+.113, .63, z), r, .88-r, 10)
        for x in (1.25, 2.59):
            m.tube(wood, (x-.081,.63,z), (x+.081,.63,z), .55,.55,10)
            m.tube(brass, (x-.028,.63,z), (x+.028,.63,z), .575,.575,10)
        m.tube(brass, (2.64,.63,z), (3.09,.74,z), .26,.13,9)
        m.tube(crease, (3.085,.74,z), (3.103,.74,z), .101,.101,9)
    attach(g, b, m)


def shutters(g, b):
    m = blank()
    gold = m.mat("Engraved workshop badges", (.92, .57, .14), .47)
    works = [(0.,6.46),(-19.,3.48),(19.,3.48),(-19.,-4.61),(19.,-4.35),(0.,-6.19)]
    for i, (x,z) in enumerate(works):
        for side in (-1, 1):
            label = f"{i+1} {side:+d}"
            iron = m.mat("Shutter "+label, (.056, .096, .15))
            rim = m.mat("Copper "+label, (.60, .23, .059), .17)
            def at(theta,r,h):
                return (x+side*(.022+r*cos(theta)),h,z+r*sin(theta))
            for j in range(12):
                a,beta = (j-6)*tau/24,(j-5)*tau/24
                m.face(iron, (x+side*.022,1.685,z),at(a,.96,1.685),at(beta,.96,1.685))
                m.face(iron, at(a,.96,1.685),at(beta,.96,1.685),at(beta,.96,1.54),at(a,.96,1.54))
                m.face(rim,at(a,.92,1.694),at(beta,.92,1.694),at(beta,.85,1.694),at(a,.85,1.694))
            for dz in (-.47,0,.47):
                m.tube(rim, (x+side*.045,1.684,z+dz),(x+side*.72,1.684,z+dz),.025,.025,6)
                m.gem(rim, (x+side*.59,1.701,z+dz),(.065,.057,.065),6)
            m.tube(rim, (x+side*.92,1.615,z-.36), (x+side*.92,1.615,z+.36),.105,.105,9)
        # One large insignia on the front of the rim identifies the trade.
        # The pair of closed lids covers its top until the first ignition.
        center = (x, 1.43, z+.82)
        m.ring(gold,center,(0,1,0),.47,.065,18)
        if i in (3,5):
            for vx,vz in ((.0,-.31),(.23,.09)):
                m.tube(gold,center,(x+vx,1.43,z+.82+vz),.05,.041,6)
        else:
            sides = [4,6,3,0,8][i]
            for j in range(sides):
                a = tau*j/sides
                start = (x+.10*sin(a),1.43,z+.82-.10*cos(a))
                end = (x+.30*sin(a),1.43,z+.82-.30*cos(a))
                m.tube(gold,start,end,.088,.04,6)
    m.tris.sort(key=lambda tri: tri[0] == gold)
    attach(g, b, m)


def guards(g, b):
    # Overlapping roof scales over both shoulders. The turned copper edge
    # lets the rise of the outside shoulder read from the overhead camera.
    m = blank()
    iron = m.mat("Blued roof scales", (.065, .026, .13))
    copper = m.mat("Worn gilt seams", (.78, .37, .13), .23)
    for side in (-1, 1):
        for j in range(3):
            x = .94 - j * .22
            y = 2.52 - j * .09
            left = (x-.28, y, side*.41)
            right = (x+.13, y-.046, side*.41)
            crown = (x+.21, y-.32, side*.94)
            tip = (x+.13, y-.77, side*1.22)
            back = (x-.24, y-.67, side*1.17)
            mid = (x-.29, y-.23, side*.86)
            m.face(iron, left,right,crown,mid)
            m.face(iron, mid,crown,tip,back)
            for a, c in ((right,crown),(crown,tip),(tip,back)):
                m.tube(copper,a,c,.032,.029,6)
            m.gem(copper,(x-.06,y-.23,side*.815),(.067,.074,.072),6)
    attach(g,b,m)


def charge(g):
    mat = g["materials"][0]
    mat["pbrMetallicRoughness"]["baseColorFactor"] = [.86, .006, .022, 1.]
    mat["emissiveFactor"] = [.97, .012, .046]


def main():
    records = {}
    STAGE.mkdir(exist_ok=True, parents=True)
    for name in ("city/bull","null_animals/bull","city/sign","city/hearths","city/charge"):
        path = Path("assets/models") / (name+".glb")
        # Never overwrite the vendor source. Our added geometry is append-only.
        # Retain the original JSON chunk and byte count for iterative rebakes.
        raw = path.read_bytes()
        g,b = unpack(raw)
        if "cityBase" in g.get("extras", {}):
            head = zlib.decompress(b64decode(g["extras"]["cityBase"]))
            g = json.loads(head)
            del b[g["buffers"][0]["byteLength"]:]
        else:
            head = json.dumps(g,separators=(",", ":")).encode()
        g.setdefault("extras", {})["cityBase"] = b64encode(zlib.compress(head, 9)).decode()
        if name.endswith("/bull"):
            partition(g,b)
            guards(g,b)
        elif name == "city/sign":
            bellows(g,b)
        elif name == "city/hearths":
            shutters(g,b)
        else:
            charge(g)
        new = pack(g,b)
        assert path.read_bytes() == raw, f"Changed independently: {path}"
        records[path.relative_to("assets").as_posix()] = dict(bytes=len(new),
            fingerprint=sha256(new).hexdigest(), primitives=len(g["meshes"][0]["primitives"]),
            geometry_sha256=geometry(g,b))
        print(name,records[path.relative_to("assets").as_posix()])
        stage = STAGE / (name+".glb")
        stage.parent.mkdir(exist_ok=True,parents=True)
        stage.write_bytes(new)
        if "--install" in sys.argv:
            path.write_bytes(new)
    (STAGE/"catalog.json").write_text(json.dumps(records,indent=2),encoding="utf8")


if __name__ == "__main__":
    main()

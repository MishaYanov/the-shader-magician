"""Derive two small game-owned skeletons without changing source meshes."""
import hashlib
import json
import math
from pathlib import Path
import struct
import uuid

ROOT = Path(__file__).resolve().parents[1] / "assets"


def uid(name):
    return str(uuid.uuid5(uuid.NAMESPACE_URL, "shader-magician/encounters/" + name))


def rig(raw, goat):
    end = 20 + struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20:end])
    buf = bytearray(raw[end + 8:])
    assert doc["nodes"] == [{"mesh": 0}]
    angle = math.radians(70) if goat else 0
    c, s = math.cos(angle), math.sin(angle)

    def accessor(rows, fmt, kind):
        data = b"".join(struct.pack("<" + fmt, *row) for row in rows)
        views = doc["bufferViews"]
        views.append(dict(buffer=0, byteOffset=len(buf), byteLength=len(data)))
        buf.extend(data)
        a = dict(bufferView=len(views)-1, componentType=5123 if fmt.endswith("H") else 5126,
                 count=len(rows), type=kind)
        if kind == "SCALAR":
            a.update(min=[0], max=[1])
        doc["accessors"].append(a)
        return len(doc["accessors"])-1

    # The goat's baked forward vector is 70 degrees clockwise from +Z.
    # Keep positions, normals and UVs unchanged. Define joints in that same space.
    shoulder, hip, fore, hind = (.78, .78, .22, -.58) if goat else (1.13, 1.18, .32, -.78)
    pivots = [("Body", 0, .85 if goat else 1.25, 0),
              ("Neck", 0, 1.02 if goat else 1.33, .20 if goat else .4),
              ("Tail", 0, .98 if goat else 1.5, -.65 if goat else -1.)]
    for leg, x, y, z in [("FrontL", 1, shoulder, fore), ("FrontR", -1, shoulder, fore),
                         ("RearL", 1, hip, hind), ("RearR", -1, hip, hind)]:
        pivots.extend([(leg, x*.2, y, z), (leg+"Knee", x*.2, y*.46, z)])
    inverse = []
    nodes = doc["nodes"]
    nodes[0]["skin"] = 0
    nodes.append(dict(name="Skeleton", children=list(range(2, len(pivots)+2))))
    doc["scenes"][0]["nodes"].append(1)
    for name, x, y, z in pivots:
        x, z = c*x + s*z, -s*x + c*z
        nodes.append(dict(name=name, translation=[x, y, z]))
        inverse.append((1,0,0,0, 0,1,0,0, 0,0,1,0, -x,-y,-z,1))
    doc["skins"] = [dict(skeleton=1, joints=nodes[1]["children"],
                         inverseBindMatrices=accessor(inverse, "16f", "MAT4"))]

    def smooth(t):
        t = max(0, min(1, t))
        return t*t*(3-2*t)

    for primitive in doc["meshes"][0]["primitives"]:
        attributes = primitive["attributes"]
        a = doc["accessors"][attributes["POSITION"]]
        view = doc["bufferViews"][a["bufferView"]]
        start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        joints, weights = [], []
        for i in range(a["count"]):
            x, y, z = struct.unpack_from("<fff", buf, start + i*view.get("byteStride", 12))
            x, z = c*x-s*z, s*x+c*z
            front = z > -.15
            height = shoulder if front else hip
            leg = 3 + (0 if front else 4) + (2 if x < 0 else 0)
            if z < (-.68 if goat else -1.06) and abs(x) < .13:
                joint, w, flex = 2, smooth((-.58-z)/.27 if goat else (-1.-z)/.22), 0
            elif z > .1 and y > height:
                joint, w, flex = 1, smooth((y + z*.75 - (1.05 if goat else 1.48))/.42), 0
            else:
                joint = leg
                w = smooth((height-y)/(.25 if goat else .42))
                flex = smooth((height*.62-y)/(height*.28))
            joints.append((0, joint, joint+1, 0))
            weights.append((1-w, w*(1-flex), w*flex, 0))
        attributes["JOINTS_0"] = accessor(joints, "4H", "VEC4")
        attributes["WEIGHTS_0"] = accessor(weights, "4f", "VEC4")

    # A valid rest clip also gives the editor an idle neck motion.
    times = accessor([(0,), (.5,), (1,)], "f", "SCALAR")
    rot = accessor([(0,0,0,1), (.018*c,0,-.018*s,math.cos(.018)), (0,0,0,1)], "4f", "VEC4")
    doc["animations"] = [dict(name="Rest", samplers=[dict(input=times, output=rot)],
                              channels=[dict(sampler=0, target=dict(node=3, path="rotation"))])]
    doc["buffers"][0]["byteLength"] = len(buf)
    text = json.dumps(doc, separators=(",", ":")).encode()
    text += b" "*(-len(text)%4)
    return (struct.pack("<4sIII4s", b"glTF", 2, 28+len(text)+len(buf), len(text), b"JSON")
            + text + struct.pack("<I4s", len(buf), b"BIN\0") + buf)


def save_json(path, value):
    path.write_bytes((json.dumps(value, indent=2, ensure_ascii=False)+"\n").encode())


def main():
    path = ROOT / "asset-catalog.json"
    catalog = json.loads(path.read_bytes())
    assets = catalog["assets"]
    for region, base, actor in [("forgotten-forest","Bay","forest-horse"),
                                ("hollow-mountains","Goat","mountain-goat")]:
        src = next(a for a in assets if a["path"] == f"models/{region}/{base}.glb")
        raw = (ROOT/src["path"]).read_bytes()
        assert hashlib.sha256(raw).hexdigest() == src["fingerprint"]
        model = f"models/encounters/{base}.glb"
        graph = f"animations/{actor}.animator.json"
        (ROOT/model).parent.mkdir(exist_ok=True)
        data = rig(raw, base=="Goat")
        (ROOT/model).write_bytes(data)
        sha = hashlib.sha256(data).hexdigest()
        binding = dict(kind="imported", source=dict(asset_id=uid(model), expected_sha256=sha,
                                                   scene_index=0, mesh_node=0, skin_index=0))
        idle = dict(id="idle", name="Idle", clip=dict(**binding, clip_index=0), looping=True)
        save_json(ROOT/graph, dict(schema_version=1, entry="idle", states=[idle], parameters=[], transitions=[]))
        payload = (ROOT/graph).read_bytes()
        assets[:] = [a for a in assets if a["path"] not in (model, graph)]
        mesh = src["meshes"][0]
        identity = dict(mesh["identity"], id=uid(model+"/mesh"))
        assets.extend([dict(id=uid(model),path=model,kind="model",revision=1,fingerprint=sha,
                            bytes=len(data),meshes=[dict(mesh,identity=identity)]),
                       dict(id=uid(graph),path=graph,kind="animator_graph",revision=1,
                            fingerprint=hashlib.sha256(payload).hexdigest(),bytes=len(payload),
                            dependencies=[uid(model)])])
        scene = ROOT/f"scenes/{region}.json"
        world = json.loads(scene.read_bytes())
        entity = next(e for e in world["entities"] if e["key"] == actor)
        parts = entity["components"]
        part = next(p for p in parts if p["data"]["kind"] == "mesh_renderer")
        part["data"].update(model_path=model,asset_id=uid(model),mesh_id=identity["id"])
        parts[:] = [p for p in parts if p["id"]!="animator"]
        parts.append(dict(id="animator",schema_version=1,enabled=True,
                          data=dict(kind="animator",settings=dict(asset_id=uid(graph),binding=binding))))
        save_json(scene,world)
    save_json(path,catalog)


if __name__ == "__main__":
    main()

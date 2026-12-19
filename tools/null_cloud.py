"""Rebuild the Valley's rolling Null fog without replacing the original source meshes."""
from copy import deepcopy
from hashlib import sha256
import json
import math
from pathlib import Path
import random
import struct


MIST = "6fc8e29f-6896-5c7d-a58f-d5f5bc938440"
SHARDS = "0613f75d-7ce8-50e6-87d2-15242b159887"
MODEL = "models/null/GardenFog.glb"
ASSET = "840a4099-b20e-44c7-93a6-22cfa6363e14"
MESH = "503967c1-a1db-427c-94f0-725a2c831319"


def imported_normal(n):
    # Catalog geometry uses the runtime's normalized f32 vertices.
    def single(f):
        return struct.unpack("<f", struct.pack("<f", f))[0]

    x, y, z = [single(v) for v in n]
    length2 = single(single(single(x*x) + single(y*y)) + single(z*z))
    inv = single(1 / single(math.sqrt(length2)))
    return x*inv, y*inv, z*inv


def fog():
    """Closed, overlapping low-poly smoke lobes, dark at the core and violet at the rim."""
    rng = random.Random(0xC10D)
    buf = bytearray()
    views, accessors, primitives, materials = [], [], [], []
    layers = [
        ("Umbra", [.014, .002, .034, .55], 9, .49),
        ("Aubergine", [.045, .004, .103, .35], 14, .37),
        ("Amethyst", [.136, .01, .285, .19], 19, .235),
    ]
    digest = sha256(b"engine-mesh-geometry-v1" + struct.pack("<Q", len(layers)))

    def accessor(rows, size, indices=False):
        payload = b"".join(struct.pack("<" + ("I" if indices else "f") * size, *r) for r in rows)
        views.append(dict(buffer=0, byteLength=len(payload), byteOffset=len(buf),
                          target=34963 if indices else 34962))
        buf.extend(payload)
        acc = dict(bufferView=len(views)-1, componentType=5125 if indices else 5126,
                   count=len(rows), type="SCALAR" if indices else f"VEC{size}")
        if size == 3:
            acc.update(min=list(map(min, zip(*rows))), max=list(map(max, zip(*rows))))
        accessors.append(acc)
        return len(accessors)-1

    for layer, (name, color, count, radius) in enumerate(layers):
        materials.append(dict(name=name, alphaMode="BLEND",
                              emissiveFactor=[c*.23 for c in color[:3]],
                              pbrMetallicRoughness=dict(baseColorFactor=color, metallicFactor=0,
                                                        roughnessFactor=1)))
        pos, norm, indices = [], [], []
        for i in range(count):
            angle = math.tau*i/count + layer
            reach = .37 + layer*.18
            center = [math.sin(angle)*reach*.82, rng.uniform(-.44, .46),
                      math.cos(angle)*(reach+.18)]
            r = radius*rng.uniform(.82, 1.24)
            start = len(pos)
            for j in range(6):
                lat = math.pi*(j/5-.5)
                for k in range(8):
                    az = math.tau*k/8 + angle
                    n = (math.cos(lat)*math.cos(az), math.sin(lat), math.cos(lat)*math.sin(az))
                    bump = 1 if j in (0, 5) else rng.uniform(.87, 1.12)
                    pos.append(tuple(c + u*r*bump for c, u in zip(center, n)))
                    norm.append(n)
                    if j < 5:
                        a, b = start+8*j+k, start+8*j+(k+1)%8
                        if j:
                            indices.extend((a, a+8, b))
                        if j < 4:
                            indices.extend((b, a+8, b+8))
        # A continuous curl across each closed lobe. Offset neighboring lobes so
        # the shared shader pulses in pockets instead of horizontal stripes.
        uv = []
        for index, (nx, ny, nz) in enumerate(norm):
            seed = (index // 48) * 2.39996 + layer
            curl = nx*math.cos(seed) + nz*math.sin(seed)
            u = .5 + .26*math.sin(3*seed) + .17*curl + .12*ny*curl
            uv.append((u, .5 + .5*ny))
        attributes = dict(POSITION=accessor(pos, 3), NORMAL=accessor(norm, 3),
                          TEXCOORD_0=accessor(uv, 2))
        primitives.append(dict(material=layer, attributes=attributes,
                               indices=accessor([(i,) for i in indices], 1, True)))
        digest.update(struct.pack("<Q", len(pos)))
        for p, t, n in zip(pos, uv, norm):
            digest.update(struct.pack("<8f", *p, *t, *imported_normal(n)))
        digest.update(struct.pack("<Q", len(indices)))
        digest.update(struct.pack(f"<{len(indices)}I", *indices))
    doc = dict(asset=dict(version="2.0"), scene=0, scenes=[dict(nodes=[0])],
               nodes=[dict(mesh=0)], meshes=[dict(name="Garden Fog", primitives=primitives)],
               accessors=accessors, bufferViews=views, buffers=[dict(byteLength=len(buf))],
               materials=materials)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    data = (struct.pack("<4sIII4s", b"glTF", 2, 28+len(header)+len(buf), len(header), b"JSON")
            + header + struct.pack("<I4s", len(buf), b"BIN\0") + buf)
    return data, digest.hexdigest()


MATERIAL = "materials/null-corruption.material.json"
MATERIAL_ID = "9281c554-9471-4262-b513-98b3f28228ab"


def bind_corruption(assets, entries, entities):
    """Keep Editor edits to the shared graph and existing instance overrides."""
    data = (assets/MATERIAL).read_bytes()
    digest = sha256(data).hexdigest()
    entry = next((a for a in entries if a["id"] == MATERIAL_ID), None)
    if entry is None:
        entry = dict(id=MATERIAL_ID, path=MATERIAL, kind="material", revision=1)
        entries.append(entry)
    elif entry["path"] != MATERIAL:
        raise ValueError("Null material ID collision")
    elif entry["fingerprint"] != digest:
        entry["revision"] += 1
    entry.update(fingerprint=digest, bytes=len(data))
    # Five overlapping fog shells and three fragment swarms share one graph.
    # Opposing drift and different frequencies break up matching wave fronts.
    profiles = {
        MIST: {}, "cloud-coil": {"flow_speed": 1.2, "frequency": 4.7},
        "cloud-wake": {"flow_speed": -2.1, "distortion": 4.2},
        "cloud-thin": {"glow": [.045, .004, .11, 1]},
        "cloud-trace": {"glow": [.018, .001, .046, 1]},
    }
    for key, strength in [(SHARDS, 1.), ("cloud-thin-shards", .65), ("cloud-trace-shards", .3)]:
        profiles[key] = dict(core=[.008, .001, .021, 1], frequency=14., flow_speed=-3.,
                             glow=[.36*strength, .055*strength, .88*strength, 1])
    for entity in entities:
        if entity["key"] not in profiles:
            continue
        mesh = next(c["data"] for c in entity["components"] if c["id"] == "mesh")
        mat = mesh.setdefault("material", {"base_color_factor": [1, 1, 1, 1]})
        overrides = {k: dict(type="color" if isinstance(v, list) else "float", value=v)
                     for k, v in profiles[entity["key"]].items()}
        mat.setdefault("binding", dict(asset_id=MATERIAL_ID, overrides=overrides))


def install(root):
    assets = root/"assets"
    catalog = assets/"asset-catalog.json"
    scene = assets/"scenes/colorless-valley.json"
    project = root/"project.json"
    catalog_data, scene_data, manifest = [json.loads(path.read_bytes()) for path in (catalog, scene, project)]
    data, digest = fog()
    model = assets/MODEL
    model.parent.mkdir(exist_ok=True)
    model.write_bytes(data)
    entries = catalog_data["assets"]
    entry = next((a for a in entries if a["id"] == ASSET), None)
    fingerprint = sha256(data).hexdigest()
    if not entry:
        entry = dict(id=ASSET, path=MODEL, kind="model", revision=1)
        entries.append(entry)
    elif fingerprint != entry["fingerprint"]:
        entry["revision"] += 1
    entry.update(fingerprint=fingerprint, bytes=len(data), meshes=[dict(
        name="Garden Fog", index=0, primitives=3, identity=dict(id=MESH, geometry_sha256=digest))])
    entities = scene_data["entities"]
    by_key = {e["key"]: e for e in entities}
    for key in (MIST, SHARDS, "cloud-thin", "cloud-trace"):
        e = by_key[key]
        # Corruption retains its own hue before the Valley regains saturation.
        e["components"] = [c for c in e["components"] if c["id"] != "native_behavior"]
        if key != SHARDS:
            mesh = next(c["data"] for c in e["components"] if c["id"] == "mesh")
            mesh.update(model_path=MODEL, asset_id=ASSET, mesh_id=MESH)
    keys = manifest["gameplay_settings"]["objects"]
    for key, size in [("cloud-coil", .72), ("cloud-wake", .54)]:
        scene_data["organization"]["root_membership"][key] = "monsters"
        if key not in by_key:
            copy = deepcopy(by_key[MIST])
            copy.update(key=key, name=key)
            copy["transform"].update(scale=[size]*3, position=[0, -120, 0])
            entities.append(copy)
    for key in ("cloud-coil", "cloud-wake", "cloud-thin-shards", "cloud-trace-shards"):
        if key not in keys:
            keys.append(key)
    bind_corruption(assets, entries, entities)
    for path, obj in ((catalog, catalog_data), (scene, scene_data), (project, manifest)):
        path.write_text(json.dumps(obj, indent=2, ensure_ascii=False)+"\n", encoding="utf8", newline="\n")


if __name__ == "__main__":
    install(Path(__file__).resolve().parents[1])

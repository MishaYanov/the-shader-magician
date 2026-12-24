"""Replant the Valley's two existing garden meshes using local Wildwood assets.
Run with Blender --background --factory-startup --python tools/plant_valley.py -- OUTPUT
from the game root. Preserve the mesh name, origin, borders and Chroma bindings.
"""
import bmesh
import bpy
import math
from pathlib import Path
import random
import sys

ROOT = Path(__file__).resolve().parents[1] / "assets"
DEST = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
DEST.mkdir(parents=True, exist_ok=True)


def load(path):
    bpy.ops.object.select_all(action="DESELECT")
    bpy.ops.import_scene.gltf(filepath=str(path))
    mesh, = [obj for obj in bpy.context.selected_objects if obj.type == "MESH"]
    return mesh


def build(name):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    garden = name == "Planters"
    base = load(ROOT / f"models/stillwind/{name}.glb")
    # Identify the original pale limestone and the two paint tables.
    preserve = {"b7a896", "bd7747", "764130"}
    mesh = bmesh.new()
    mesh.from_mesh(base.data)
    remove = [f for f in mesh.faces
              if base.data.materials[f.material_index].name[:6] not in preserve]
    bmesh.ops.delete(mesh, geom=remove, context="FACES")
    assert len(mesh.faces)
    mesh.to_mesh(base.data)
    mesh.free()
    bpy.context.view_layer.objects.active = base
    bpy.ops.object.material_slot_remove_unused()
    flowers = ROOT / "library/nature/flowers/wildwood"
    greens = ROOT / "library/nature/ground-cover/wildwood"
    templates = [load(flowers / f"SM_Flowers_{color}_01.glb")
                 for color in ("White", "Pink", "Blue")]
    templates.append(load(greens / "SM_WildGreens_01.glb"))
    rng = random.Random(171 if garden else 175)
    # Two offset drifts per bed. Keep the inner rim clear at the bucket and
    # use lower, closer planting on the statue approach for visible seals.
    centers = (3.823, 6.953) if garden else (-3.825, 3.815)
    length, middle, soil = (4.20, -.785, -.219) if garden else (4.77, .008, -.127)
    steps = 12 if garden else 19
    # Leave a stone lip around a recessed-looking band of dark, textured earth.
    earth = bpy.data.materials.new("Wildwood soil")
    earth.use_nodes = True
    shader = earth.node_tree.nodes.get("Principled BSDF")
    image = earth.node_tree.nodes.new("ShaderNodeTexImage")
    image.image = bpy.data.images.load(str(ROOT / "library/textures/props/general/wildwood/T_Dirt_02_BaseColor2.png"))
    image.image.scale(256, 256)
    image.image.pack()
    earth.node_tree.links.new(image.outputs["Color"], shader.inputs["Base Color"])
    shader.inputs["Roughness"].default_value = .97
    for side, cx in enumerate(centers):
        bpy.ops.mesh.primitive_plane_add(size=1, location=(cx, -middle, soil + .011))
        bed = bpy.context.object
        bed.scale = (.81 if garden else .46, length - .14, 1.)
        bed.data.materials.append(earth)
        for uv in bed.data.uv_layers.active.data:
            uv.uv.y *= 5 if garden else 9
        for i in range(steps):
            for row in range(3):
                # Backlit whites frame small islands of color, low greens fill gaps.
                color = 3 if row == 2 else (0, 0, 1, 1, 0, 2, 2, 0)[(i + side * 3 + row) % 8]
                obj = templates[color].copy()
                bpy.context.collection.objects.link(obj)
                y = middle + length * ((i + .28 + row * .21 + rng.uniform(-.08, .08)) / steps - .5)
                x = cx + (-1, 1, 0)[row] * (.19 if garden else .103) + rng.uniform(-.04, .04)
                obj.location = x, -y, soil
                size = rng.uniform(.79, 1.12) if garden else rng.uniform(.43, .60)
                if row == 2:
                    size *= .67
                obj.scale = (size,) * 3
                obj.rotation_euler.z = rng.uniform(-math.pi, math.pi)
    for obj in templates:
        bpy.data.objects.remove(obj, do_unlink=True)
    bpy.ops.object.select_all(action="SELECT")
    bpy.context.view_layer.objects.active = base
    bpy.ops.object.join()
    while len(base.data.uv_layers) > 1:
        base.data.uv_layers.remove(base.data.uv_layers[-1])
    base.data.uv_layers.active_index = 0
    base.data.uv_layers[0].active_render = True
    bpy.ops.export_scene.gltf(filepath=str(DEST / f"{name}.glb"), export_format="GLB",
                              use_selection=True, export_yup=True)
    print(name, len(base.data.polygons), "faces")
    return base


def catalog_entries():
    from hashlib import sha256
    import json
    import struct
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from null_cloud import imported_normal

    existing = json.loads((ROOT / "asset-catalog.json").read_bytes())["assets"]
    entries = []
    for name in ("Planters", "Verge"):
        new_path = f"models/gardens/{name}.glb"
        record = next(a for a in existing if a["path"] in (new_path, f"models/stillwind/{name}.glb"))
        raw = (DEST / f"{name}.glb").read_bytes()
        size = struct.unpack_from("<I", raw, 12)[0]
        doc = json.loads(raw[20:20 + size])
        mesh, = doc["meshes"]
        assert mesh["name"] == record["meshes"][0]["name"]
        primitives = mesh["primitives"]

        def rows(index):
            acc = doc["accessors"][index]
            view = doc["bufferViews"][acc["bufferView"]]
            assert "byteStride" not in view
            fmt = "<" + {"VEC3": "3", "VEC2": "2", "SCALAR": ""}[acc["type"]]
            fmt += {5123: "H", 5125: "I", 5126: "f"}[acc["componentType"]]
            offset = 28 + size + view.get("byteOffset", 0) + acc.get("byteOffset", 0)
            return list(struct.iter_unpack(fmt, raw[offset:offset + acc["count"] * struct.calcsize(fmt)]))

        digest = sha256(b"engine-mesh-geometry-v1" + struct.pack("<Q", len(primitives)))
        for prim in primitives:
            attr = prim["attributes"]
            points, uv, normals = (rows(attr[key]) for key in ("POSITION", "TEXCOORD_0", "NORMAL"))
            digest.update(struct.pack("<Q", len(points)))
            for point, coord, normal in zip(points, uv, normals, strict=True):
                digest.update(struct.pack("<8f", *point, *coord, *imported_normal(normal)))
            indices = rows(prim["indices"])
            digest.update(struct.pack("<Q", len(indices)))
            digest.update(struct.pack(f"<{len(indices)}I", *(i for i, in indices)))
        if record["fingerprint"] != sha256(raw).hexdigest():
            record["revision"] += 1
        record.update(path=new_path, fingerprint=sha256(raw).hexdigest(), bytes=len(raw))
        record["meshes"][0]["primitives"] = len(primitives)
        record["meshes"][0]["identity"]["geometry_sha256"] = digest.hexdigest()
        entries.append(record)
    (DEST / "assets.json").write_text(json.dumps(entries, indent=2), encoding="utf-8")


if __name__ == "__main__":
    for label in ("Planters", "Verge"):
        build(label)
    catalog_entries()

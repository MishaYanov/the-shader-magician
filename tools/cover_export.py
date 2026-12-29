"""Validate campaign vegetation against the files in a staged game or source project."""
from hashlib import sha256
import json
from pathlib import Path
import struct
import zlib

import mountain_export as mountain

# A missing entity would be invisible to a scan of existing renderers alone.
BANKS = {
    "colorless-valley": (5, 9, 14, 20, 27, 34, 39),
    "forgotten-forest": range(4),
    "hollow-mountains": (0,),
    "chapel-of-light": range(3),
    "crystal-caverns": range(6),
    "mirror-lake": (0,),
    "eternal-city": (0,),
    "heart-of-creation": (0, 1),
}
TREES = ("models/forestwalk/WoodSMPine", "models/forestwalk/WoodSMGrass")
TITLE = {"models/valley/SM_Pine_Medium_1.glb"}
EXTRA = {
    "main": TITLE, "restored-title": TITLE,
    "chapel-of-light": {"models/chapel/meadow.glb", "models/chapel/SM_Pine_Medium_1_.glb"},
    "mirror-lake": {f"models/lake/{k}.glb" for k in ("shore", "gate", "island", "source-16", "source-17")},
}
SOLID = {"soil", "turf", "MI_Rocks_Medium_Small", "MI_Boulder_05", "MI_Mushroom_Yellow_02", "MI_Pot"}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def check_model(raw, bank, required, coverage):
    magic, version, length, size, tag = struct.unpack_from("<4sIII4s", raw)
    require((magic, version, length, tag) == (b"glTF", 2, len(raw), b"JSON"), "invalid GLB")
    doc = json.loads(raw[20:20 + size])
    start = 28 + size
    masks = 0
    for mesh in doc["meshes"]:
        for prim in mesh["primitives"]:
            mat = doc["materials"][prim["material"]] if "material" in prim else {}
            name = mat.get("name", "unnamed material")
            masked = mat.get("alphaMode") == "MASK"
            if bank and name not in SOLID:
                require(masked, f"{name} lost MASK")
            # A lake island combines textured plants with untextured props.
            if not (bank or masked):
                continue
            pbr = mat.get("pbrMetallicRoughness", {})
            tex = pbr.get("baseColorTexture")
            require(tex and "index" in tex, f"{name} has no baseColorTexture")
            uv = prim["attributes"].get("TEXCOORD_" + str(tex.get("texCoord", 0)))
            require(uv is not None, f"{name} has no UV channel for its base texture")
            coords = doc["accessors"][uv]
            count = doc["accessors"][prim["attributes"]["POSITION"]]["count"]
            require(coords["type"] == "VEC2" and coords["count"] == count and count > 0
                    and "bufferView" in coords, f"{name} has invalid UVs")
            view = doc["bufferViews"][coords["bufferView"]]
            size_uv = {5121: 2, 5123: 4, 5126: 8}[coords["componentType"]]
            stride = view.get("byteStride", size_uv)
            offset = coords.get("byteOffset", 0)
            size = offset + stride * (count - 1) + size_uv
            require(size <= view["byteLength"] and start + view.get("byteOffset", 0) + size <= len(raw),
                    f"{name} UVs run outside their vertex buffer")
            image = doc["images"][doc["textures"][tex["index"]]["source"]]
            view = doc["bufferViews"][image["bufferView"]]
            pos = start + view.get("byteOffset", 0)
            png = raw[pos:pos + view["byteLength"]]
            require(len(png) == view["byteLength"] and png.startswith(b"\x89PNG\r\n\x1a\n"),
                    f"{name} has no embedded PNG")
            if masked:
                masks += 1
                require(mat.get("doubleSided"), f"{name} is single sided")
                opacity = pbr.get("baseColorFactor", [1.] * 4)[3]
                require(opacity > 0, f"{name} is invisible")
                cutoff = mat.get("alphaCutoff", .5) / opacity
                key = sha256(png).digest(), cutoff
                if key not in coverage:
                    coverage[key] = mountain.coverage(png, cutoff)
                require(.01 < coverage[key] < .95,
                        f"{name} has {coverage[key]:.2%} coverage at cutoff {cutoff:g}")
    require(masks or not required, "no cutout foliage remains")
    return masks


def check(package):
    """Audit the selected scenes and their compiled models before package promotion."""
    assets = package / "assets"
    project = json.loads((package / "project.json").read_bytes())
    catalog = json.loads((assets / "asset-catalog.json").read_bytes())["assets"]
    records = {item["path"]: item for item in catalog}
    retired = sorted(p for p in records if p.startswith("models/landscape/"))
    require(not retired, f"{len(retired)} retired scenery paths in catalog, including {retired[:2]}")
    banks, required, candidates, levels = set(), set(), set(), set()
    for entry in project["scenes"]:
        name = Path(entry["asset_path"]).stem
        scene = json.loads((assets / entry["asset_path"]).read_bytes())
        expected = {f"bank-{name}-{i}" for i in BANKS.get(name, ())}
        if name in BANKS:
            levels.add(name)
        if name == "heart-of-creation":
            expected.add("bank-reunion-0")
        active = set()
        for obj in scene["entities"]:
            key = obj["key"]
            renderers = [c["data"] for c in obj["components"]
                         if c.get("enabled", True) and c["data"].get("kind") == "mesh_renderer"]
            active.update(r["model_path"] for r in renderers)
            if not key.startswith("bank-"):
                continue
            require(key in expected and len(renderers) == 1, f"{name}: invalid or duplicate {key}")
            expected.remove(key)
            dest = mountain.MODEL if key == mountain.KEY else f"models/gardens/{key[5:]}.glb"
            r = renderers[0]
            require(r["model_path"] == dest, f"{key}: expected {dest}, got {r['model_path']}")
            asset = records[dest]
            require(r["asset_id"] == asset["id"] and r["mesh_id"] == asset["meshes"][0]["identity"]["id"],
                    f"{key}: scene/catalog mismatch")
            banks.add(dest)
        require(not expected, f"{name}: missing {sorted(expected)}")
        require(not any(p.startswith("models/landscape/") for p in active), f"{name}: retired scenery")
        required.update(p for p in active if p.startswith(TREES))
        if name in EXTRA:
            require(EXTRA[name] <= active, f"{name}: missing {sorted(EXTRA[name] - active)}")
            required.update(EXTRA[name])
            candidates.update(p for p in active if p.endswith(".glb"))
    require(levels, "no campaign scenes")
    require(required <= records.keys(), f"missing catalog models {sorted(required - records.keys())}")
    # The packaged catalog includes only the LODs reachable from selected chapters.
    lods = {lod["base"]["model"]: lod["variants"] for lod in project.get("visibility", {}).get("mesh_lods", [])}
    trees = {p for p in records if p.startswith(TREES)}
    for p in trees:
        if "LOD" not in p:
            variants = {v["source"]["model"] for v in lods.get(records[p]["id"], [])}
            for level in (1, 2):
                variant = f"{p[:-4]}LOD{level}.glb"
                require(variant in trees and records[variant]["id"] in variants, f"{p}: missing {variant}")
    required.update(trees | banks)
    coverage, masks = {}, 0
    for model in sorted(candidates | required):
        try:
            raw = (assets / model).read_bytes()
            count = check_model(raw, model in banks, model in required, coverage)
            if count or model in required:
                record = records[model]
                require(len(raw) == record["bytes"] and sha256(raw).hexdigest() == record["fingerprint"],
                        "does not match its catalog fingerprint")
            masks += count
        except (ValueError, OSError, KeyError, IndexError, TypeError, struct.error, zlib.error) as exc:
            raise ValueError(f"{model}: {exc}") from exc
    print(f"{assets}: {len(levels)} maps, {len(banks)} plant banks, {len(trees)} pine/grass models "
          f"including LODs, {masks} masked primitives, {len(coverage)} distinct texture/cutoff pairs")

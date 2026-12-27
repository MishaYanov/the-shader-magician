"""Reapply the Wildwood leaf silhouette after a forestwalk GLB export.

Keep all original geometry, UVs and mesh IDs. Only the grouped grove meshes
carry the processed T_Leaf_04 opacity map. Copy that same PNG to the matching
individual shrubs and their two LODs. Dry foliage requires glTF MASK.
"""
from hashlib import sha256
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[1] / "assets"
MODELS = ROOT / "models/forestwalk"
FILES = ["GroveSM_Bush_01East", "GroveSM_Bush_01West",
         "WoodSMBush01", "WoodSMBush01LOD1", "WoodSMBush01LOD2"]


def chunks(raw):
    size, kind = struct.unpack_from("<I4s", raw, 12)
    assert kind == b"JSON" and raw[24 + size:28 + size] == b"BIN\0"
    return json.loads(raw[20:20 + size]), raw[28 + size:]


def png(doc, data):
    image = doc["images"][0]
    assert image["name"] == "T_Leaf_04"
    view = doc["bufferViews"][image["bufferView"]]
    start = view["byteOffset"]
    raw = data[start:start + view["byteLength"]]
    assert raw[:8] == b"\x89PNG\r\n\x1a\n" and raw[25] == 6  # RGBA
    return raw


def masked(raw, leaf):
    doc, data = chunks(raw)
    material, = doc["materials"]
    assert material["name"].startswith("MI_Bush_01")
    pbr = material["pbrMetallicRoughness"]
    if "images" not in doc:
        doc["images"] = [dict(bufferView=len(doc["bufferViews"]),
                              mimeType="image/png", name="T_Leaf_04")]
        doc["bufferViews"].append(dict(buffer=0, byteOffset=len(data), byteLength=len(leaf)))
        data += leaf
        doc["buffers"][0]["byteLength"] = len(data)
        data += b"\0" * (-len(data) % 4)
        doc["textures"] = [dict(source=0)]
        pbr["baseColorTexture"] = dict(index=0)
        pbr["baseColorFactor"] = [0.085, 0.22, 0.044, 1]
    assert png(doc, data) == leaf and pbr["baseColorTexture"]["index"] == 0
    material.update(alphaMode="MASK", alphaCutoff=0.45, doubleSided=True)
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    return (struct.pack("<4sIII4s", b"glTF", 2, 28 + len(header) + len(data), len(header), b"JSON")
            + header + struct.pack("<I4s", len(data), b"BIN\0") + data)


def main():
    path = ROOT / "asset-catalog.json"
    catalog = json.loads(path.read_bytes())
    entries = {a["path"]: a for a in catalog["assets"]}
    leaf = png(*chunks((MODELS / (FILES[0] + ".glb")).read_bytes()))
    changes = {}
    for stem in FILES:
        model = MODELS / (stem + ".glb")
        entry = entries[model.relative_to(ROOT).as_posix()]
        raw = model.read_bytes()
        assert entry["fingerprint"] == sha256(raw).hexdigest(), model
        fixed = masked(raw, leaf)
        if raw != fixed:
            changes[model] = fixed
            entry.update(bytes=len(fixed), revision=entry["revision"] + 1,
                         fingerprint=sha256(fixed).hexdigest())
    if changes:
        for model, data in changes.items():
            model.write_bytes(data)
        path.write_text(json.dumps(catalog, indent=2, ensure_ascii=False) + "\n",
                        encoding="utf8", newline="\n")
    print(f"Wildwood leaf materials verified, {len(changes)} updated")


if __name__ == "__main__":
    main()

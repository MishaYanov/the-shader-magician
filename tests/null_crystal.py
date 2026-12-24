"""Verify the shared Null material, geometry and gameplay-free scene bindings."""
import hashlib
import json
from pathlib import Path
import struct

root = Path(__file__).resolve().parents[1] / "assets"
assets = {e["path"]: e for e in json.loads((root / "asset-catalog.json").read_bytes())["assets"]}
model = "models/null/Bismuth.glb"
shader = "materials/null-bismuth.material.json"
for path in (model, shader):
    data = (root / path).read_bytes()
    assert assets[path]["fingerprint"] == hashlib.sha256(data).hexdigest()
    assert assets[path]["bytes"] == len(data)
graph = json.loads(data)["shader_graph"]
assert len(graph["nodes"]) <= 16
assert {"time", "u", "v", "sine"} <= {node["op"] for node in graph["nodes"]}
data = (root / model).read_bytes()
size = struct.unpack_from("<I", data, 12)[0]
doc = json.loads(data[20:20+size])
primitive, = doc["meshes"][0]["primitives"]
assert doc["accessors"][primitive["indices"]]["count"] <= 2400
print("Archived Bismuth prototype assets verified")

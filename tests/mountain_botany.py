"""Check staged or installed Hollow Mountains ground cover from the game root.

python -B tests/mountain_botany.py [candidate-folder]
"""
from collections import defaultdict
from hashlib import sha256
import json
from math import hypot, isfinite
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from landscape import bundles
from landscape_heights import mountains, mountain_ground, route
from landscape_meadow import _geometry, _rows
from mountain_botany import SOURCES, source
from mountain_restoration import decode
from mountain_export import KEY, MODEL, coverage


def check(folder=None):
    if folder:
        record = json.loads((folder/"asset-record.json").read_bytes())
        raw = (folder/MODEL).read_bytes()
    else:
        records = json.loads(Path("assets/asset-catalog.json").read_bytes())["assets"]
        record, = [r for r in records if r["path"] == MODEL]
        assert sum(r["id"] == record["id"] for r in records) == 1
        raw = Path("assets", MODEL).read_bytes()
    assert record["path"] == MODEL
    scene = json.loads(Path("assets/scenes/hollow-mountains.json").read_bytes())
    obj, = [o for o in scene["entities"] if o["key"] == KEY]
    mesh, = record["meshes"]
    component, = obj["components"]
    assert component["data"]["asset_id"] == record["id"]
    assert component["data"]["mesh_id"] == mesh["identity"]["id"]
    if not folder:
        assert component["data"]["model_path"] == MODEL
    assert len(raw) == record["bytes"] and sha256(raw).hexdigest() == record["fingerprint"]
    doc, views = decode(raw)
    assert _geometry(doc, views) == mesh["identity"]["geometry_sha256"]
    prims = doc["meshes"][0]["primitives"]
    assert len(prims) == mesh["primitives"] <= 8
    (bank, tag), = bundles("hollow-mountains", mountains)
    assert tag == 0 and bank.name == mesh["name"]
    assert bank.encode()[0] == raw
    assert set(p[0] for p in bank.plants) == set(SOURCES)
    ground = mountain_ground()
    ground.add("models/hollow-mountains/Ridge07_10_12.glb",
               lambda mat: mat == "Ridge07_10_122", (9., 0., 45.))
    spine = [(x, z, y) for x, z, w, _, y, _, _ in route() if 1.73 <= w <= 1.89]
    cave, arrivals, batches = set(), set(), defaultdict(list)
    for kind, x, y, z, _, _ in bank.plants:
        assert ground.at(x, z, y+.024, y+.026), (kind, x, y, z)
        assert all(hypot(x-u, z-v) >= 1.3 or abs(h-y-.025) >= .75 for u, v, h in spine)
        assert hypot(x-8, z-44) > .8
        if 1.8 < x < 9 and 40 < z < 44.8:
            assert abs(x-5.6) > 1.6
            cave.add(kind)
        if z > 48:
            arrivals.add(kind)
        batches[source(kind)[4]].append(kind)
    assert {"grass", "fern", "white"} <= cave
    assert {"grass", "fern"} <= arrivals

    masks = {}
    for prim in prims:
        mat = doc["materials"][prim["material"]]
        kinds = batches.pop(mat["name"])
        positions, uv, normals = (list(_rows(doc, views, prim["attributes"][k]))
                                  for k in ("POSITION", "TEXCOORD_0", "NORMAL"))
        indices = [i for i, in _rows(doc, views, prim["indices"])]
        assert all(isfinite(x) for p in positions for x in p)
        assert all(.95 < hypot(*n) < 1.05 for n in normals)
        tex = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
        img = doc["images"][doc["textures"][tex]["source"]]
        embedded = bytes(views[img["bufferView"]])
        start, first = 0, 0
        for kind in kinds:
            verts, ids, texture, _, _, mask, _ = source(kind)
            assert uv[start:start+len(verts)] == [t for _, _, t in verts]
            assert indices[first:first+len(ids)] == [i+start for i in ids]
            assert embedded == texture
            if mask:
                assert mat["alphaMode"] == "MASK" and mat["doubleSided"]
                if img["name"] not in masks:
                    fraction = coverage(embedded, mat["alphaCutoff"])
                    assert .05 < fraction < .8
                    masks[img["name"]] = round(fraction, 4)
            start += len(verts)
            first += len(ids)
        assert start == len(uv) == len(positions) == len(normals)
        assert first == len(indices)
    assert not batches and len(masks) == 3
    print(json.dumps(dict(instances=len(bank.plants), batches=len(prims), masks=masks,
                          sha256=record["fingerprint"], terrain="grounded", uv="source match")))


if __name__ == "__main__":
    check(Path(sys.argv[1]) if len(sys.argv) > 1 else None)

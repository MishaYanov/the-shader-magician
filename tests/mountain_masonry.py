"""Check the actual Hollow Mountains meshes, independent of a gameplay replay."""
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import sys
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from mountain_restoration import CATALOG, MODELS, decode, parts, template
from landscape_heights import Ground
from landscape_meadow import _geometry, _rows


def check():
    scene = json.loads(Path("assets/scenes/hollow-mountains.json").read_bytes())
    paths = {c["data"]["model_path"] for obj in scene["entities"] for c in obj["components"]
             if c["data"].get("model_path", "").startswith("models/hollow-mountains/Ridge")}
    records = {r["path"]: r for r in json.loads(CATALOG.read_bytes())["assets"]}
    templates = {"tower": template("Ridge07_10_11", 0, 100), "cap": template("Ridge07_10_11", 1, 100)}
    broken = Counter()
    trees = 0
    outcrops = 0
    cliffs = 0
    sources = Counter()
    checked = set()
    terrain, roots = Ground(), []
    offsets = {c["data"]["model_path"]: obj["transform"]["position"]
               for obj in scene["entities"] for c in obj["components"]
               if c["data"].get("model_path") in paths}
    for path in sorted(paths):
        file = MODELS / Path(path).name
        raw = file.read_bytes()
        doc, views = decode(raw)
        if file.stem != "Ridge02_10_10":
            # A tree may span a district boundary. Test against finished geometry,
            # excluding the branch and trunk surfaces of the trees themselves.
            wood = {m["name"] for m in doc["materials"] if m.get("alphaMode") == "MASK"
                    or tuple(round(v,3) for v in m["pbrMetallicRoughness"]["baseColorFactor"][:3])
                    == (.22, .115, .065)}
            terrain.add_mesh(raw, lambda name: name not in wood, offsets[path])
            roots.extend(doc["asset"].get("extras", {}).get("pineRoots", []))
        sources.update(doc["asset"].get("extras",{}).get("pineSources",[]))
        record = records[path]
        assert record["fingerprint"] == sha256(raw).hexdigest() and record["bytes"] == len(raw), path
        mesh, = record["meshes"]
        assert mesh["identity"]["geometry_sha256"] == _geometry(doc, views), path
        rocks = doc["asset"].get("extras",{}).get("outcrops",[])
        outcrops += len(rocks)
        for slot,prim in enumerate(doc["meshes"][0]["primitives"]):
            pts = list(_rows(doc, views, prim["attributes"]["POSITION"]))
            mat = doc["materials"][prim["material"]]
            pbr = mat["pbrMetallicRoughness"]
            # The two missing slate tints also occur on the scenery floor
            # below the chasms. Test the vertical cliff faces only.
            tint = tuple(round(v, 3) for v in pbr["baseColorFactor"][:3])
            if (file.stem != "Ridge02_10_10"
                    and tint in {(.037, .062, .087), (.220, .263, .289)}
                    and max(q[1] for q in pts) - min(q[1] for q in pts) > 4):
                cliffs += 1
                assert "baseColorTexture" in pbr, f"Untextured cliff: {path} {mat['name']}"
                image = doc["textures"][pbr["baseColorTexture"]["index"]]["source"]
                assert doc["images"][image]["name"] == "T_Ancienrock_basecolor.png", path
                uv = _rows(doc, views, prim["attributes"]["TEXCOORD_0"])
                for (x, y), (a, b), (c, d) in zip(uv, uv, uv, strict=True):
                    assert abs((a-x)*(d-y)-(b-y)*(c-x)) > 1e-11, f"Collapsed cliff UVs: {path}"
            if mat.get("alphaMode") == "MASK":
                assert mat.get("doubleSided") and "baseColorTexture" in pbr, path
                image = doc["textures"][pbr["baseColorTexture"]["index"]]["source"]
                png = bytes(views[doc["images"][image]["bufferView"]])
                if png not in checked:
                    # The original atlas says MASK but has no alpha channel.
                    assert png[24:26] == bytes((8, 6)), path
                    rows = zlib.decompress(png[41:41+int.from_bytes(png[33:37], "big")])
                    assert int.from_bytes(png[16:20],"big") == 512
                    assert len(rows) == 512*2049
                    alpha = [a for i in range(0, len(rows), 2049) for a in rows[i+4:i+2049:4]]
                    coverage = sum(a >= 102 for a in alpha) / len(alpha)
                    assert .2 < coverage < .9, (path, coverage)
                    checked.add(png)
                trees += 1
            if slot in rocks:
                assert "baseColorTexture" in pbr
                triangles = 362 + (1078 if file.stem.startswith("Ridge06_") else 362)
                assert len(pts) == rocks.count(slot)*triangles*3
                if tuple(round(v,3) for v in pbr["baseColorFactor"][:3]) != (.55,.63,.71):
                    raise ValueError("Wrong rock material")
                edges = Counter(tuple(sorted(pair)) for i in range(0,len(pts),3)
                                for pair in ((pts[i],pts[i+1]),(pts[i+1],pts[i+2]),(pts[i+2],pts[i])))
                assert set(edges.values()) == {2}, f"Open mine stone in {path}"
            if len(pts) < 300 or file.stem == "Ridge02_10_10":
                continue
            broken.update(k for k, _ in parts(pts, templates) if k)
    assert len(roots) == 84, len(roots)
    for x, y, z in roots:
        assert terrain.at(x, z, y-.005, y+.005), f"Floating pine at {x}, {y}, {z}"
        for dx, dz in ((.16, 0), (-.16, 0), (0, .16), (0, -.16)):
            assert terrain.at(x+dx, z+dz, y-.29, y+.29), f"Pine overhang at {x}, {y}, {z}"
    assert sum(sources.values()) == 84 and any("LOD" not in path for path in sources)
    assert all((Path("assets") / path).exists() for path in sources)
    print(dict(sources))
    assert not broken, f"Fractured rock templates remain: {dict(broken)}"
    assert outcrops == 27
    assert cliffs == 53, f"Unexpected cliff count: {cliffs}"
    assert trees == 84, f"Expected two masked needle layers in each of 42 districts, found {trees}"
    print(f"Verified {len(paths)} ridge assets, all geometry and file hashes, masks and rock replacements.")


if __name__ == "__main__":
    check()

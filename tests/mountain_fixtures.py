"""Check the Hollow Mountains furnishings, staged or installed, from the game root."""
from argparse import ArgumentParser
from hashlib import sha256
import json
from math import sin, cos
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from landscape_meadow import _geometry, _rows
from landscape_heights import Ground, route
from mountain_restoration import MODELS, CATALOG, decode

LANDINGS = ("Ridge031_9_11", "Ridge031_10_11", "Ridge032_9_10",
            "Ridge032_10_10", "Ridge033_8_8", "Ridge033_11_8")


def check(folder):
    source = Path("gameplay/areas/hollow-mountains/mountain_map.rs").read_text()
    coords = source.split("pub const RESET:", 1)[1].split("= [", 1)[1].split("];", 1)[0]
    reset = dict(zip(LANDINGS, (json.loads(line.strip().rstrip(","))
                               for line in coords.splitlines() if line.strip()), strict=True))
    scene = json.loads(Path("assets/scenes/hollow-mountains.json").read_bytes())
    offsets = {e["key"]: e["transform"]["position"] for e in scene["entities"]}
    records = {r["path"]: r for r in json.loads(CATALOG.read_bytes())["assets"]}
    manifest = None if folder == MODELS else json.loads((folder / "manifest.json").read_bytes())
    rocks = {"Ridge06_9_10": (1078, 1345, 362), "Ridge06_9_9": (1078, 1345)}
    lamps = {"Ridge09_8_9": (0, -18.60, 11.84), "Ridge09_9_9": (2, -15.17, 11.13)}
    mine = Ground()
    for ridge in ("Ridge06_9_9", "Ridge06_10_9"):
        mine.add((MODELS / (ridge + ".glb")).resolve(),
                 lambda layer: layer in ("Ridge06_9_90", "Ridge06_10_92"), offsets[ridge.lower()])
    for name in (*LANDINGS, "Ridge07_10_12", "Ridge07_9_12", "Ridge09_10_12", *lamps, *rocks):
        path = f"models/hollow-mountains/{name}.glb"
        staged = manifest is not None and path in manifest
        data = ((folder if staged else MODELS) / Path(path).name).read_bytes()
        doc, views = decode(data)
        mesh, = doc["meshes"]
        live, = records[path]["meshes"]
        parts = mesh["primitives"]
        assert len(parts) == live["primitives"]
        record = records[path] if not staged else manifest[path]
        assert record["bytes"] == len(data) and record["fingerprint"] == sha256(data).hexdigest()
        geometry = _geometry(doc, views)
        assert geometry == (live["identity"] if not staged else record)["geometry_sha256"]

        def world(i):
            p = parts[i]
            offset = offsets[name.lower()]
            return [tuple(a+b for a, b in zip(v, offset))
                    for v in _rows(doc, views, p["attributes"]["POSITION"])]

        def supplied(i, albedo, triangles):
            mat = doc["materials"][parts[i]["material"]]
            base = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
            img = doc["images"][doc["textures"][base]["source"]]
            assert img["name"] == albedo and bytes(views[img["bufferView"]][:8]) == b"\x89PNG\r\n\x1a\n"
            assert doc["accessors"][parts[i]["indices"]]["count"] == 3 * triangles

        if name in reset:
            x, y, z = reset[name]
            # Entire supplied shrine and both original deck strips. No crystal tuft.
            supplied(2, "T_Toro_shrine_base_colour", 770)
            supplied(3, "T_Toro_shrine_base_colour", 674)
            shrine = world(2) + world(3)
            assert len(shrine) == 3*1444
            assert all(abs(a-x) <= .46 and abs(c-z) < .43 for a, _, c in shrine)
            assert y-.025 < min(b for _, b, _ in shrine) <= y+.002
            assert y+1.14 < max(b for _, b, _ in shrine) < y+1.3
            assert sum(b < y+.045 for _, b, _ in world(4)) == 168
            arrows = {"Ridge031_9_11": 504, "Ridge031_10_11": 224}
            assert len(world(4)) == 168 + 3*arrows.get(name, 364)
            assert max(b for _, b, _ in world(4)) < y+.45
        elif name == "Ridge07_10_12":
            supplied(10, "T_Stylized_Table_BaseColor", 430)
            table = world(10)
            assert 2.01 < min(y for _, y, _ in table) < 2.04
            assert max(x for x, _, _ in table) < 1.34   # clear of the giant's fingers
            assert 3.08 < max(y for _, y, _ in table) < 3.12
        elif name == "Ridge07_9_12":
            supplied(1, "T_Hammer_C", 620)
            hammer = world(1)
            assert all(-.75 < x < .105 and 42.09 < z < 43 for x, _, z in hammer)
            assert abs(min(y for _, y, _ in hammer)-max(y for _, y, _ in table)) < .017
        elif name in lamps:
            i, x0, y0 = lamps[name]
            supplied(i, "T_Toro_lantern_colour", 1532)
            supplied(i+1, "T_Toro_lantern_colour", 4656)
            lantern = world(i) + world(i+1)
            assert all(abs(x-x0) < .21 and abs(z+14.34) < .21 for x, _, z in lantern)
            assert y0-.04 < min(y for _, y, _ in lantern) < y0
        elif name in rocks:
            for i, n in enumerate(rocks[name], start=5):
                supplied(i, "T_Big_Rocks_BaseColor", n)
                cap = set(world(i))
                # The actual lower buttress must extend into the imported rock.
                foot = min(y for _, y, _ in cap)
                overlap = [p for p in cap if mine.at(p[0], p[2], p[1]+.05, 16.)]
                assert len(overlap) >= 8, (name, i, len(overlap))
                # Every nearby travel strip clears the cap by at least head height.
                for x,z,w,d,h,yaw,grade in route():
                    if h+abs(grade)*d+2.12 < foot:
                        continue
                    c, s = cos(yaw), sin(yaw)
                    assert all(abs((a-x)*c-(b-z)*s)>w+.2 or abs((a-x)*s+(b-z)*c)>d+.15
                               or y>h+abs(grade)*d+2.12 for a,y,b in cap), (name, i, x, z)
        else:
            supplied(2, "T_Toro_lantern_colour", 2*6188)
            pair = world(2)
            assert all(abs(x-5.6) > .92 and 42.45 < z < 43.01 for x, _, z in pair)
            assert 2.35 < min(y for _, y, _ in pair) < 2.38
    print("Verified 13 mountain files, 6 stations, 4 lanterns, 5 seated crags and the sculptor's table and hammer.")


if __name__ == "__main__":
    args = ArgumentParser()
    args.add_argument("folder", nargs="?", type=Path, default=MODELS)
    check(args.parse_args().folder)

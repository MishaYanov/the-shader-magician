"""Run python -B tests/mountain_export_test.py [path-to-staged-game]."""
from copy import deepcopy
import json
from pathlib import Path
import struct
import sys
import unittest
import zlib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from chapter_selection import BuildPlan
from city_clockwork import pack, unpack
from mountain_export import KEY, MODEL, SCENE, check

PACKAGE = ROOT


class MountainExport(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        assets = PACKAGE / "assets"
        cls.scene = json.loads((assets / SCENE).read_bytes())
        cls.entries = json.loads((assets / "asset-catalog.json").read_bytes())["assets"]
        cls.raw = (assets / MODEL).read_bytes()

    def test_bank(self):
        check(self.scene, self.entries, lambda path: self.raw)

    def test_old_bank_or_missing_reference(self):
        old = deepcopy(self.scene)
        bank = next(e for e in old["entities"] if e["key"] == KEY)
        bank["components"][0]["data"]["model_path"] = "models/landscape/hollow-mountains-0.glb"
        with self.assertRaisesRegex(ValueError, "old procedural bank"):
            check(old, self.entries, None)
        old["entities"].remove(bank)
        with self.assertRaisesRegex(ValueError, KEY):
            check(old, self.entries, None)
        with self.assertRaisesRegex(ValueError, "catalog record"):
            check(self.scene, [], None)

        def missing(path):
            raise FileNotFoundError(path)

        with self.assertRaisesRegex(ValueError, "Understory.glb.*Restore"):
            check(self.scene, self.entries, missing)

    def test_material_damage(self):
        for damage, error in (("texture", "no base color texture"), ("uv", "UV coordinates"),
                              ("mode", "MASK material"), ("rgb", "RGBA"),
                              ("opaque", "leaf cutout")):
            with self.subTest(damage=damage):
                doc, binary = unpack(self.raw)
                prim = next(p for p in doc["meshes"][0]["primitives"]
                            if doc["materials"][p["material"]]["name"] == "MI_Overgrowth_Fern1")
                mat = doc["materials"][prim["material"]]
                pbr = mat["pbrMetallicRoughness"]
                if damage == "texture":
                    del pbr["baseColorTexture"]
                elif damage == "uv":
                    del prim["attributes"]["TEXCOORD_0"]
                elif damage == "mode":
                    mat["alphaMode"] = "OPAQUE"
                elif damage == "rgb":
                    pbr["baseColorTexture"] = next(m["pbrMetallicRoughness"]["baseColorTexture"]
                                                    for m in doc["materials"]
                                                    if m["name"] == "MI_Rocks_Medium_Small")
                else:
                    # A valid RGBA PNG with a completely opaque alpha channel.
                    def chunk(key, data):
                        return struct.pack(">I", len(data))+key+data+struct.pack(">I", zlib.crc32(key+data))

                    png = (b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 6, 0, 0, 0))
                           + chunk(b"IDAT", zlib.compress(b"\x00\xff\xff\xff\xff"))+chunk(b"IEND", b""))
                    image = doc["images"][doc["textures"][pbr["baseColorTexture"]["index"]]["source"]]
                    view = doc["bufferViews"][image["bufferView"]]
                    start = view.get("byteOffset", 0)
                    view["byteLength"] = len(png)
                    binary[start:start+len(png)] = png
                with self.assertRaisesRegex(ValueError, error):
                    check(self.scene, self.entries, lambda _: pack(doc, binary))


if __name__ == "__main__":
    if len(sys.argv) == 2 and not sys.argv[1].startswith("-"):
        PACKAGE = Path(sys.argv.pop()).resolve(strict=True)
        BuildPlan(ROOT / "project.json").verify(PACKAGE)
    unittest.main()

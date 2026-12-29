"""Run with python -B tests/chapter_selection_test.py."""
import json
from pathlib import Path
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from chapter_selection import BuildPlan, CHAPTERS, encode
from export_forestwalk import isolate
from sync_gameplay import sync
from atmosphere import MASKS


class CampaignArt(unittest.TestCase):
    def test_staged_scenery_preserves_every_triangle(self):
        from compact_scenery import compact
        from city_clockwork import unpack
        from city_lamplight import geometry

        for name in ("heart/city.glb", "lake/shore.glb"):
            with self.subTest(name=name):
                raw = (ROOT / "assets/models" / name).read_bytes()
                staged = compact(raw)
                self.assertLessEqual(len(staged), len(raw))
                self.assertEqual(compact(staged), staged)
                original, first = unpack(raw)
                packed, second = unpack(staged)
                self.assertEqual(original["meshes"], packed["meshes"])
                for mesh in original["meshes"]:
                    self.assertEqual(geometry(original, first, mesh),
                                     geometry(packed, second, mesh))

    def test_export_shares_images_without_changing_any_view(self):
        from compact_scenery import share_images
        from city_clockwork import unpack
        raw = (ROOT / 'assets/models/stillwind/Cottage.glb').read_bytes()
        staged = share_images(raw)
        self.assertLess(len(staged),len(raw))
        self.assertEqual(share_images(staged),staged)
        def content(raw):
            doc, data = unpack(raw)
            doc["buffers"][0].pop("byteLength")
            buffers = []
            for v in doc["bufferViews"]:
                at = v.pop("byteOffset",0)
                buffers.append(data[at:at+v["byteLength"]])
            return doc, buffers
        self.assertEqual(content(raw),content(staged))

    def test_particle_masks_in_every_chapter(self):
        for name, (region, _) in CHAPTERS.items():
            with self.subTest(chapter=name):
                scene = json.loads((ROOT / "assets/scenes" / (region + ".json")).read_bytes())
                active = {c["data"]["settings"].get("sprite_asset_id")
                          for e in scene["entities"] for c in e.get("components", [])
                          if c.get("data", {}).get("kind") == "particle_emitter"}
                self.assertTrue(set(MASKS.values()) <= active,
                                "Refresh the scene templates using tools/atmosphere.py")


class Chapters(unittest.TestCase):
    def test_script_sources_and_editor_must_match(self):
        (self.scripts / "main.rs").write_text("changed")
        with self.assertRaisesRegex(ValueError, "out of sync"):
            BuildPlan(self.manifest)
        self.assertEqual(sync(self.root, write=True), 1)
        self.assertEqual(sync(self.root), 0)
        self.assertEqual((self.assets / "gameplay/main.rs").read_text(), "changed")

    def test_conflicting_scripts_never_overwrite(self):
        (self.root / "gameplay/main.rs").touch()
        with self.assertRaisesRegex(ValueError, "Duplicate gameplay module"):
            sync(self.root, write=True)

    def test_unknown_scripts_are_preserved(self):
        (self.assets / "gameplay/extra.rs").write_text("preserve")
        with self.assertRaisesRegex(ValueError, "unowned"):
            sync(self.root, write=True)
        self.assertEqual((self.assets / "gameplay/extra.rs").read_text(), "preserve")

    def setUp(self):
        parent = ROOT / "target"
        parent.mkdir(exist_ok=True)
        tmp = tempfile.TemporaryDirectory(dir=parent)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.assets = assets = self.root / "assets"
        (assets / "scenes").mkdir(parents=True)
        self.scripts = self.root / "gameplay/campaign"
        self.scripts.mkdir(parents=True)
        (self.scripts / "main.rs").touch()
        (self.scripts / "chapters.rs").write_text("original")
        (assets / "gameplay").mkdir()
        (assets / "gameplay/main.rs").touch()
        (assets / "gameplay/chapters.rs").write_text("original")
        scenes = []
        ids = {k: v[0] for k, v in CHAPTERS.items()}
        models = []
        lods = []
        for name in ["main", "restored-title", "credits"] + [s for pair in CHAPTERS.values() for s in pair if s]:
            path = f"scenes/{name}.json"
            scenes.append(dict(id=name, asset_path=path))
            scene = {}
            if name in ids.values():
                scene = dict(asset_id=name, model_path=name+".glb")
                lods.append(dict(base=dict(model=name), variants=[dict(source=dict(model=name+"-lod"))]))
                for suffix in ("", "-lod"):
                    source = name + suffix
                    models.append(dict(id=source, path=source+".glb"))
                    (assets / (source+".glb")).touch()
            (assets / path).write_bytes(encode(scene))
        self.manifest = self.root / "project.json"
        self.manifest.write_bytes(encode(dict(name="Game", scenes=scenes, startup_scene_id="main",
                                              visibility=dict(mesh_lods=lods),
                                              gameplay_settings=dict(save_id="game"))))
        (assets / "asset-catalog.json").write_bytes(encode(dict(assets=models)))
        (assets / "journey.json").write_bytes(encode(dict(title="Game", new_game=ids["valley"],
                                                         levels={v: k for k, v in ids.items()},
                                                         restored_title="restored-title", **ids)))

    def test_mountains_only(self):
        plan = BuildPlan(self.manifest, ["mountains"])
        self.assertEqual(set(plan.config["levels"]), {"hollow-mountains"})
        self.assertNotIn("forest", plan.config)
        self.assertEqual({s["id"] for s in plan.project["scenes"]},
                         {"main", "restored-title", "mountain-retry", "hollow-mountains"})
        self.assertEqual(plan.paths, {"hollow-mountains.glb", "hollow-mountains-lod.glb"})
        self.assertEqual(len(plan.project["visibility"]["mesh_lods"]), 1)
        profiles = set()
        for i in range(2):
            target = self.root / str(i)
            target.mkdir()
            staged = plan.materialize(target)
            plan.verify(target)
            self.assertIn("START: u8 = 2", (target / "assets/gameplay/chapters.rs").read_text())
            (target / "game.exe").touch()
            isolate(target, "game")
            profiles.add(json.loads(staged.read_bytes())["gameplay_settings"]["save_id"])
        self.assertEqual(len(profiles), 2)
        self.assertEqual((self.assets / "gameplay/chapters.rs").read_text(), "original")
        self.assertEqual(json.loads(self.manifest.read_bytes())["gameplay_settings"]["save_id"], "game")

    def test_transition_and_full(self):
        pair = BuildPlan(self.manifest, ["forest", "mountains"])
        self.assertEqual(pair.config["new_game"], "forgotten-forest")
        self.assertEqual(len(pair.config["levels"]), 2)
        full = BuildPlan(self.manifest, release=True)
        self.assertEqual(len(full.project["scenes"]), 15)
        self.assertEqual(full.start, "valley")
        hill = BuildPlan(self.manifest, ["chapel"])
        self.assertEqual(hill.config["new_game"], "chapel-of-light")
        self.assertNotIn("mountains", hill.config)

    def test_caverns_entry(self):
        caves = BuildPlan(self.manifest, ["caverns"])
        self.assertEqual(caves.config["new_game"], "crystal-caverns")
        self.assertEqual({s["id"] for s in caves.project["scenes"]},
                         {"main", "restored-title", "crystal-caverns"})
        self.assertNotIn("chapel", caves.config)
        target = self.root / "standalone"
        target.mkdir()
        caves.materialize(target)
        caves.verify(target)
        self.assertIn("START: u8 = 4", (target / "assets/gameplay/chapters.rs").read_text())
        quick = BuildPlan(self.manifest, start="caverns")
        self.assertIn("chapel", quick.config)
        self.assertEqual(quick.config["new_game"], quick.config["caverns"])

    def test_lake_entry_and_paired_exit(self):
        lake = BuildPlan(self.manifest, ["lake"])
        self.assertEqual(lake.config["new_game"], "mirror-lake")
        self.assertEqual(set(lake.config["levels"]), {"mirror-lake"})
        self.assertNotIn("caverns", lake.config)
        target = self.root / "lake-only"
        target.mkdir()
        lake.materialize(target)
        lake.verify(target)
        flags = (target / "assets/gameplay/chapters.rs").read_text()
        self.assertIn("START: u8 = 5", flags)
        self.assertIn("LAKE: bool = true", flags)
        self.assertIn("CAVERNS: bool = false", flags)
        pair = BuildPlan(self.manifest, ["lake", "caverns"])
        self.assertEqual(pair.start, "caverns")
        self.assertEqual(set(pair.config["levels"]), {"crystal-caverns", "mirror-lake"})

    def test_heart_is_optional_and_keeps_the_city_ordinal(self):
        solo = BuildPlan(self.manifest, ["heart"])
        self.assertEqual(solo.config["new_game"], "heart-of-creation")
        self.assertNotIn("city", solo.config)
        target = self.root / "heart-only"
        target.mkdir()
        solo.materialize(target)
        solo.verify(target)
        flags = (target / "assets/gameplay/chapters.rs").read_text()
        self.assertIn("START: u8 = 7", flags)
        self.assertIn("HEART: bool = true", flags)
        self.assertIn("CITY: bool = false", flags)
        pair = BuildPlan(self.manifest, ["heart", "city"])
        self.assertEqual(pair.start, "city")
        self.assertEqual(set(pair.config["levels"]), {"eternal-city", "heart-of-creation"})

    def test_city_can_follow_lake_or_start_alone(self):
        solo = BuildPlan(self.manifest, ["city"])
        self.assertEqual(solo.config["new_game"], "eternal-city")
        self.assertNotIn("lake", solo.config)
        target = self.root / "city-only"
        target.mkdir()
        solo.materialize(target)
        solo.verify(target)
        flags = (target / "assets/gameplay/chapters.rs").read_text()
        self.assertIn("START: u8 = 6", flags)
        self.assertIn("CITY: bool = true", flags)
        self.assertIn("LAKE: bool = false", flags)
        pair = BuildPlan(self.manifest, ["city", "lake"])
        self.assertEqual(pair.start, "lake")
        self.assertEqual(set(pair.config["levels"]), {"mirror-lake", "eternal-city"})

    def test_invalid_inputs(self):
        with self.assertRaises(ValueError):
            BuildPlan(self.manifest, ["forest"], "mountains")
        with self.assertRaises(ValueError):
            BuildPlan(self.manifest, ["forest"], release=True)
        with self.assertRaises(ValueError):
            BuildPlan(self.manifest, start="forest", release=True)
        (self.assets / "hollow-mountains-lod.glb").unlink()
        with self.assertRaises(FileNotFoundError):
            BuildPlan(self.manifest, ["mountains"])
        BuildPlan(self.manifest, ["forest"])


if __name__ == "__main__":
    unittest.main()

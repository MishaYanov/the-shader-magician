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


class Chapters(unittest.TestCase):
    def setUp(self):
        parent = ROOT / "target"
        parent.mkdir(exist_ok=True)
        tmp = tempfile.TemporaryDirectory(dir=parent)
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.assets = assets = self.root / "assets"
        (assets / "scenes").mkdir(parents=True)
        (assets / "gameplay").mkdir()
        (assets / "gameplay/main.rs").touch()
        (assets / "gameplay/chapters.rs").write_text("original")
        scenes = []
        ids = {k: v[0] for k, v in CHAPTERS.items()}
        models = []
        lods = []
        for name in ["main", "restored-title", "credits"] + [s for pair in CHAPTERS.values() for s in pair]:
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
        self.assertEqual(len(full.project["scenes"]), 9)
        self.assertEqual(full.start, "valley")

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

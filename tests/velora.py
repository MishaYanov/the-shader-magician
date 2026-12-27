"""Mirror Lake Velora jump. Run with engine-headless, package directory and scratch directory."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from sanctuary import hold


def route(case="fresh", ticks=32):
    # The lake starts facing down the pier with Velora and Chroma unlocked.
    jump = ["KeyW", "ShiftLeft", "Space"]
    if case == "held":
        jump.append("MouseLeft")
    flight = {
        "fresh": ["KeyW", "MouseLeft"],
        "coast": ["MouseLeft"],
        "held": ["KeyW", "MouseLeft"],
        "sprint": ["KeyW", "ShiftLeft", "MouseLeft"],
    }[case]
    return hold(12) + hold(24, "KeyW", "ShiftLeft") + hold(6, *jump) + hold(ticks, *flight)


def check(engine, package, scratch):
    assets = package / "assets"
    project = json.loads((package / "project.json").read_bytes())
    project["startup_scene_id"] = json.loads((assets / "journey.json").read_bytes())["lake"]
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        manifest = Path(folder) / "project.json"
        manifest.write_text(json.dumps(project), encoding="utf-8")
        replay = Path(folder) / "input.json"
        for ticks in (1, 16, 32):
            for case in ("sprint", "fresh", "held", "coast"):
                actions = [dict(type="command", command=dict(type="start_play"))]
                actions.extend(route(case, ticks))
                replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf-8")
                report = json.loads(subprocess.check_output([
                    engine, "--project", manifest, "--asset-root", assets,
                    "--replay", replay, "--budget-ms", "60000",
                ], timeout=90))
                v = report["gameplay_values"]
                xyz = report["camera_runtime"]["pose"]["position"]
                print(case, ticks, xyz, "mana", v["player.mana"], "keys", len(v), flush=True)
                assert report["play_scene_id"] == project["startup_scene_id"]
                assert v["velora.unlocked"] == 1 and len(v) <= 128
                if case == "sprint":
                    reference = xyz
                    if ticks == 1:
                        release_x = xyz[0]
                assert all(abs(a - b) < 0.001 for a, b in zip(xyz, reference))
                assert abs(xyz[0] - release_x - (ticks - 1) * 4.8 / 60.) < 0.001
                assert (xyz[1] > 2.18) == (ticks < 32)
                assert (v.get("motor.vy", 0) != 0) == (ticks < 32)
                if ticks == 32 and case != "sprint":
                    assert v.get("motor.glide", 0) == 0
                casting = case in ("fresh", "coast")
                assert bool(v.get("stream.active")) == casting
                assert v.get("stream.clock", 0) == (ticks if casting else 0)
                assert v["player.mana"] == 100 - (ticks // 6 if casting else 0)


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))

"""Probe the entrance lip from spawn, including the unsupported gaps behind it."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from sanctuary import hold


def check(engine, package, scratch):
    assets = Path(package).resolve() / "assets"
    mountain = json.loads((assets / "journey.json").read_bytes())["mountains"]
    data = json.loads((assets.parent / "project.json").read_bytes())
    data["startup_scene_id"] = mountain
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        project = Path(tmp) / "project.json"
        project.write_text(json.dumps(data))
        replay = Path(tmp) / "route.json"
        for keys in [("KeyS",), ("KeyD",), ("KeyS", "KeyD"), ("KeyA", "KeyS")]:
            actions = [dict(type="command", command=dict(type="start_play"))]
            actions += hold(6) + hold(2, "KeyE") + hold(15) + hold(28, "ShiftLeft", *keys)
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)))
            run = subprocess.run([engine, "--project", project, "--asset-root", assets,
                                  "--replay", replay, "--budget-ms", "120000"],
                                 capture_output=True, timeout=150,
                                 env=dict(os.environ, TEMP=tmp, TMP=tmp))
            if run.returncode:
                raise RuntimeError(run.stderr[-900:])
            report = json.loads(run.stdout)
            x, y, z = report["camera_runtime"]["pose"]["position"]
            print(keys, x, y, z, flush=True)
            assert report["play_scene_id"] == mountain
            assert abs(y - 1.695) < .08 and z < 58, "Fell off the entrance trail"


if __name__ == "__main__":
    check(*sys.argv[1:])

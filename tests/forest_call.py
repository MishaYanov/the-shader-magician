"""Follow the two-note memory using player inputs from the Forest entrance."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import forgotten_forest
import horse_ai
from sanctuary import hold


def look(yaw, pitch):
    return [dict(type="camera_input", yaw_delta=yaw, pitch_delta=pitch, log_distance_delta=0.)]


def route(case="crossing"):
    if case in ("locked", "charging", "provoke", "again"):
        start = {"locked": "warn", "charging": "commit"}.get(case, "approach")
        actions = horse_ai.route(start) + hold(3, "MouseRight") + hold(2, "MouseRight", "KeyF")
        if case == "provoke":
            return actions + hold(18, "MouseLeft")
        if case == "again":
            return actions + hold(666) + hold(2, "MouseRight", "KeyF")
        return actions + hold(4)
    # Branch from the tested walkthrough at the cabin and the second crossing.
    actions = []
    ticks = 0
    for a in forgotten_forest.route("route"):
        actions.append(a)
        ticks += a.get("count", 0)
        if a["type"] != "tick":
            continue
        if ticks == 140 and case not in ("unlearned", "silent"):
            actions += look(-1.47, -.21) + hold(18) + hold(2, "KeyF") + hold(50)
            if case == "sill":
                return actions
            actions += look(1.47, .21)
        if ticks == 1087:
            if case == "silent":
                return actions + hold(9) + hold(2, "KeyF") + hold(5)
            actions += hold(12, "MouseRight") + hold(2, "MouseRight", "KeyF")
            if case == "unlearned":
                return actions + hold(25, "MouseRight")
            if case == "repeat":
                return actions + 6 * (hold(20, "MouseRight") + hold(2, "MouseRight", "KeyF"))
            if case == "expired":
                return actions + hold(302)
            actions += hold(68, "MouseRight")
    return actions


def check(case, v):
    if case == "locked":
        assert not v.get("forest.call") and v["horse.ai.mode"] == 4
    elif case == "charging":
        assert not v.get("forest.call") and v["player.hp"] == 80
        return
    elif case == "provoke":
        assert v["forest.call"] < -1 and v["horse.hp"] < 40 and v["horse.ai.aggro"] == 1
        return
    elif case == "again":
        assert v["forest.call"] > 290 and v["player.hp"] < 100
        return
    elif case == "sill":
        assert v["forest.whistle"] == 1 and v["forest.memory"] > 0
    elif case == "silent":
        assert not v.get("forest.call")
    elif case == "unlearned":
        assert not v.get("forest.whistle") and v["forest.call"] > 0
    elif case == "repeat":
        assert 155 < v["forest.call"] < 174 and v["horse.ai.mode"] == 1
    elif case == "expired":
        assert -360 < v["forest.call"] < -350
    else:
        assert v["forest.tracings"] == 7 and v["forest.call"] == -1
    assert v["horse.hp"] == 40 and v["player.hp"] == 100


def main(engine, package, scratch):
    root = Path(package)
    manifest = json.loads((root / "project.json").read_bytes())
    assets = root / "assets"
    manifest["startup_scene_id"] = json.loads((assets / "journey.json").read_bytes())["forest"]
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        local = Path(tmp) / "project.json"
        local.write_text(json.dumps(manifest), encoding="utf8")
        for case in ("sill", "silent", "unlearned", "repeat", "expired", "crossing",
                     "locked", "charging", "provoke", "again"):
            replay = Path(tmp) / "replay.json"
            actions = [dict(type="command", command=dict(type="start_play"))] + route(case)
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            result = subprocess.run([engine, "--project", local, "--asset-root", assets,
                                     "--replay", replay, "--budget-ms", "120000"],
                                    capture_output=True, timeout=150, env=dict(os.environ, TEMP=tmp, TMP=tmp))
            if result.returncode:
                raise RuntimeError((result.stderr[-900:], result.stdout[:280]))
            report = json.loads(result.stdout)
            assert report["play_scene_id"] == manifest["startup_scene_id"]
            v = report["gameplay_values"]
            print(case, v.get("forest.call"), v.get("forest.tracings"), v.get("player.hp"), flush=True)
            check(case, v)


if __name__ == "__main__":
    main(*sys.argv[1:])

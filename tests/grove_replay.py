"""Replay the two opening puzzles from their normal region starts.

Run with engine-headless, package directory and scratch directory. The action
lists are also accepted directly by the native campaign_walk recorder.
"""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

import chroma
import forgotten_forest
from sanctuary import hold, routes, turn


def valley(reject=False):
    sample = routes()["pickup"] + turn(.718) + hold(8) + hold(7, "MouseLeft")
    return chroma.solution(sample, swap_seals=reject)


def forest():
    # Hold Textura long enough to see each placement, then fix a wrong set.
    return forgotten_forest.route("route") + forgotten_forest.reconstruct("fast_retry", settle=26)


def until(actions, ticks):
    for action in actions:
        if ticks <= 0:
            break
        if action["type"] == "tick":
            action = dict(action, count=min(ticks, action["count"]))
            ticks -= action["count"]
        yield action
    assert ticks == 0


def check(engine, package, scratch):
    assets = package / "assets"
    project = json.loads((package / "project.json").read_bytes())
    journey = json.loads((assets / "journey.json").read_bytes())
    cases = [
        ("new_game", valley(True), 2268, {"valley.reject": 20, "valley_solved": 0}),
        ("new_game", valley(), 2281, {"valley_solved": 1, "deer.dead": 0}),
        # The camera returns over the hidden middle seal. Its collider must
        # neither display a brush nor consume the next free cast.
        ("new_game", valley() + hold(12, "MouseLeft"), 2542, {
            "valley_solved": 1, "valley.gate": 1, "chroma.aim": 0, "hud.aim": 0,
            "stream.active": 1, "stream.hit": 0, "fps.pose": 14, "player.mana": 98,
        }),
        ("forest", forest(), 2961, {"forest.middle": 1, "forest.fit": 44}),
        ("forest", forest(), 3077, {"forest.reject": 84, "forest.solved": 0}),
        ("forest", forest(), 3255, {"forest.solved": 1, "forest.reject": 0, "forest.root": 35}),
    ]
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        manifest = Path(folder) / "project.json"
        replay = Path(folder) / "input.json"
        for region, actions, ticks, expected in cases:
            project["startup_scene_id"] = journey[region]
            manifest.write_text(json.dumps(project), encoding="utf-8")
            commands = [dict(type="command", command=dict(type="start_play"))]
            commands.extend(until(actions, ticks))
            replay.write_text(json.dumps(dict(schema_version=5, actions=commands)), encoding="utf-8")
            report = json.loads(subprocess.check_output([
                engine, "--project", manifest, "--asset-root", assets,
                "--replay", replay, "--budget-ms", "180000",
            ], timeout=210))
            values = report["gameplay_values"]
            actual = {k: values.get(k, 0) for k in expected}
            print(region, ticks, actual, "keys", len(values), flush=True)
            assert report["play_scene_id"] == journey[region]
            assert actual == expected, (values, expected)


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))

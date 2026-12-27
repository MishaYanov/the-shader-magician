"""Run real dual-button casts against an exported project, using ordinary input."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import chapel_route
import horse_ai
import landscape_routes
import mountain_route
from sanctuary import hold


def routes():
    guard = "MouseRight"
    attack = "MouseLeft"
    both = (guard, attack)
    ward = {"forest.defend": 1}
    channel = {**ward, "fps.pose": 14, "stream.active": 1}
    free = {"player.mana": 100, "stream.active": 0}
    # Hidden carvings, reveal and holding a harmless stroke cannot start a paid beam.
    trunk = landscape_routes.forest()
    yield "fork", "forest", trunk + hold(55, *both), {
        **free, **ward, "forest.read": 1, "forest.tracings": 0, "horse.hp": 40,
        "forest.marked": 17,
    }
    yield "hidden", "forest", trunk[:-2] + hold(30, attack), {
        **free, "forest.marked": 0,
    }
    approach = horse_ai.route("chase_radius")
    yield "together", "forest", approach + hold(12, *both), channel
    yield "continuous", "forest", approach + hold(6, attack) + hold(8, *both), channel
    # Keep the shield up through the charge, then fire without dropping RMB.
    counter = horse_ai.route("armor") + hold(42, *both)
    yield "counter", "forest", counter, {
        **channel, "player.hp": 92, "horse.hp": 33, "horse.ai.mode": 6,
        "player.mana": 78, "stream.hit": 1,
    }
    yield "let_go", "forest", counter + hold(6, guard), {
        **ward, "fps.pose": 19, "stream.active": 0, "horse.hp": 33,
    }
    blocked = approach + hold(6, *both, "ShiftLeft") + hold(9, *both)
    yield "sprint", "forest", blocked, {**free, "forest.defend": 0}
    yield "rearm", "forest", blocked + hold(2) + hold(12, *both), channel
    yield "journal", "forest", approach + hold(2, "KeyQ", *both) + hold(55, *both), {
        **free, "fps.pose": 8, "forest.defend": 0,
    }
    # Reuse the aimed Terra shove, replacing its final button press and rest.
    shove = mountain_route.route("push")
    assert shove[-4:] == hold(2, attack) + hold(5)
    yield "shove", "mountains", shove[:-4] + hold(2, *both) + hold(5, guard), {
        **ward, "fps.pose": 15, "player.mana": 80, "goat.ai.mode": 9, "goat.hp": 50,
    }
    goat = mountain_route.route("armor") + hold(2, guard, "KeyZ") + hold(12, guard)
    yield "swap", "mountains", goat + hold(36, *both), {
        **channel, "player.hp": 90, "goat.hp": 44, "player.mana": 79,
    }
    base = chapel_route.route("pickup") + hold(2, "KeyZ") + hold(5)
    yield "concentrate", "chapel", base + hold(15, *both), {
        **free, "forest.defend": 0, "fps.pose": 17, "lumina.mode": 1,
    }
    yield "cancel_stream", "chapel", base + hold(6, attack) + hold(10, *both), {
        "fps.pose": 17, "stream.active": 0, "forest.defend": 0,
    }


def run(engine, package, scratch, cases):
    assets = package / "assets"
    journey = json.loads((assets / "journey.json").read_bytes())
    project = json.loads((package / "project.json").read_bytes())
    failures = []
    with tempfile.TemporaryDirectory(dir=scratch) as temp:
        manifest = Path(temp) / "project.json"
        trace = Path(temp) / "route.json"
        for name, area, inputs, expected in routes():
            if cases and name not in cases:
                continue
            project["startup_scene_id"] = journey[area]
            manifest.write_text(json.dumps(project))
            start = {"type": "command", "command": {"type": "start_play"}}
            trace.write_text(json.dumps({"schema_version": 5, "actions": [start, *inputs]}))
            result = subprocess.run(
                [engine, "--project", manifest, "--asset-root", assets,
                 "--replay", trace, "--budget-ms", "120000"],
                capture_output=True, env=dict(os.environ, TEMP=temp, TMP=temp), timeout=150,
            )
            if result.returncode:
                raise RuntimeError((name, result.stderr[-800:], result.stdout[-200:]))
            report = json.loads(result.stdout)
            assert report["play_scene_id"] == journey[area]
            values = report["gameplay_values"]
            diff = {k: (values.get(k, 0), want) for k, want in expected.items()
                    if values.get(k, 0) != want}
            print(name, len(values), diff or "ok", flush=True)
            if diff:
                failures.append(name)
    assert not failures, failures


if __name__ == "__main__":
    run(sys.argv[1], Path(sys.argv[2]).resolve(), sys.argv[3], sys.argv[4:])

"""Check the Forest encounter using ordinary keys from the staged entrance."""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from sanctuary import hold, turn


def route(case):
    actions = hold(5) + hold(2, "KeyE") + hold(12) + hold(2, "KeyF") + hold(10)
    x, z, yaw = -4.5, 39.35, 0.
    for a, b in [
        (-3.25,38), (-3.25,34), (-2.5,31.7), (.8,27.3), (1.52,24.6),
        (1.1,21.3), (-.2,19.4), (-2,18), (-3.2,15.9), (-6,14.7),
        (-16,13.2), (-20.4,11.6), (-22.4,9.4), (-23.8,5), (-23.5,3. if case == "chase_radius" else .2),
    ]:
        heading = math.atan2(a-x,z-b)
        ticks = round(math.hypot(a-x,b-z)*60/3.2)
        actions += turn(math.remainder(heading-yaw,math.tau)) + hold(ticks, "KeyW")
        yaw = heading
        x += math.sin(yaw)*ticks*3.2/60
        z -= math.cos(yaw)*ticks*3.2/60
    actions += turn(-yaw) + hold(8)
    # Move right just before the last half-second, then break left.
    # The horse must aim ahead but finish on the line it showed.
    lead = hold(70) + hold(11, "KeyD")
    variants = {
        "lead": lead,
        "feint": lead + hold(28, "KeyA", "ShiftLeft") + hold(44),
        "chase_radius": [],
        "approach": hold(4),
        "warn": hold(78),
        "commit": hold(124),
        "jump": hold(108)+hold(2,"Space")+hold(18),
        "hit": hold(155),
        "armor": hold(155,"MouseRight"),
        "stream": hold(18,"MouseLeft"),
        # A direct hit brakes in front of the player. Hold the original line.
        "lethal": hold(312, "MouseLeft"),
        "retreat": hold(113,"ShiftLeft","KeyS") + hold(480),
        "death": hold(1900),
    }
    return actions + variants[case]


def check(case, report):
    v = report["gameplay_values"]
    x, y, z = report["camera_runtime"]["pose"]["position"]
    print(case, round(x,2), round(z,2), {k:n for k,n in v.items()
                                        if k.startswith(("horse.","player."))}, flush=True)
    if case in ("lead", "feint"):
        assert v["horse.hp"] == 40 and v["player.hp"] == 100
        # The horse leads by 0.31 s, about a metre at walking speed.
        # From this crossing that is an 18 degree turn along a 6 m rush.
        # The feint after the last hoof plant must leave that line intact.
        assert -21790 < v["horse.ai.target_x"] < -21490
        assert 290 < v["horse.ai.yaw"] < 340
        if case == "lead":
            assert v["horse.ai.mode"] == 4 and v["horse.ai.timer"] == 30
            assert -23.4 < x < -23.1
        else:
            assert x < -23.8 and v["horse.ai.mode"] == 6
            assert not v.get("horse.hit")
    elif case == "chase_radius":
        assert v["horse.ai.contacts"] == v["horse.ai.sense"] == 2
        assert not v.get("horse.ai.aggro") and v["player.hp"] == 100
    elif case == "approach":
        assert v["horse.ai.sense"] == v["horse.ai.contacts"] == 3
        assert v["horse.ai.mode"] == 2 and v["player.hp"] == 100
    elif case == "warn":
        assert v["horse.ai.mode"] == 4 and v["player.hp"] == 100
    elif case == "commit":
        assert v["horse.ai.mode"] == 5 and v["player.hp"] == 100
    elif case == "jump":
        assert y > 2.44 and v["player.hp"] == 100
    elif case in ("hit","armor"):
        assert v["player.hp"] == (80 if case == "hit" else 92)
        assert v["horse.hp"] == 40
    elif case == "stream":
        assert v["horse.hp"] == 37 and v["player.mana"] == 97
        assert v["horse.ai.mode"] == 3 and v["horse.ai.aggro"] == 1
    elif case == "lethal":
        assert v["horse.dead"] == 1 and v["horse.hp"] == 0
        assert v["horse.ai.enabled"] == -1 and not v.get("horse.ai.sense")
        assert -24651 <= v["horse.fell_x"] <= -22349
        assert -7901 <= v["horse.fell"] <= 2201
    elif case == "retreat":
        assert z > 7 and v["horse.ai.mode"] in (0,1,8)
    elif case == "death":
        assert z > 38 and v["player.hp"] == 100 and v["horse.hp"] == 40
        assert not v.get("textura_unlocked") and not v.get("forest.intro")


def main(engine, package, scratch, *cases):
    pkg = Path(package).resolve()
    assets = pkg / "assets"
    manifest = json.loads((pkg / "project.json").read_bytes())
    manifest["startup_scene_id"] = json.loads((assets / "journey.json").read_bytes())["forest"]
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        local = Path(tmp) / "project.json"
        local.write_text(json.dumps(manifest), encoding="utf8")
        for name in cases or ("chase_radius","approach","warn","commit","lead","feint","jump","hit","armor","stream","lethal","retreat","death"):
            actions = [dict(type="command",command=dict(type="start_play"))] + route(name)
            replay = Path(tmp) / "replay.json"
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            proc = subprocess.run([engine, "--project", local, "--asset-root", assets,
                                   "--replay", replay, "--budget-ms", "120000"],
                                  capture_output=True, timeout=150, env=dict(os.environ,TEMP=tmp,TMP=tmp))
            if proc.returncode:
                raise RuntimeError((proc.stderr[-900:],proc.stdout[:280]))
            report = json.loads(proc.stdout)
            assert report["play_scene_id"] == manifest["startup_scene_id"]
            check(name,report)


if __name__ == "__main__":
    main(*sys.argv[1:])

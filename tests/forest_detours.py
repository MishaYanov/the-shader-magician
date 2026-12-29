"""Probe optional forest trails using normal player controls from the cabin."""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import forgotten_forest

from sanctuary import hold


class Walk:
    def __init__(self):
        self.x, self.z, self.yaw, self.pitch = -4.5, 39.35, 0., -.085
        self.actions = hold(5) + hold(2, "KeyE") + hold(12) + hold(2, "KeyF") + hold(10)

    def look(self, x, z, pitch=-.085):
        yaw = math.atan2(x - self.x, self.z - z)
        self.actions.append(dict(type="camera_input", yaw_delta=math.remainder(yaw-self.yaw, math.tau),
                                 pitch_delta=pitch-self.pitch, log_distance_delta=0.))
        self.yaw, self.pitch = yaw, pitch

    def follow(self, *points, guard=False):
        for x, z in points:
            self.look(x, z)
            ticks = round(math.hypot(x-self.x, z-self.z)*60/3.2)
            self.actions += hold(ticks, "KeyW", *(("MouseRight",) if guard else ()))
            self.x += math.sin(self.yaw)*ticks*3.2/60
            self.z -= math.cos(self.yaw)*ticks*3.2/60


def route(case="bench"):
    w = Walk()
    w.follow((-3.25,38), (-3.25,34), (-2.5,31.7), (.8,27.3), (1.52,24.6))
    if case in ("bench", "journey"):
        w.follow((6.4,24.6), (8,24), (9.5,22.3), (9.98,20.15))
        w.actions += hold(12)
        w.look(12.6,20.,-.135)
        w.actions += hold(30) + hold(93,"MouseRight") + hold(25)
        if case == "bench":
            return w.actions
        w.follow((9.5,22.3),(8,24),(6.4,24.6),(1.52,24.6))
    w.follow((1.1,21.3), (-.2,19.4), (-2,18), guard=True)
    w.follow((-3.2,15.9), (-6,14.7), (-16,13.2), (-20.4,11.6), (-22.4,9.4), (-23.8,5.))
    if case in ("rail", "crossing", "journey"):
        w.follow((-23.8,1.75), (-27.7,2.), (-30.5,.7), (-31.45,-1.93))
        w.actions += hold(12)
        w.look(-29.4,-2.35,-.21)
        w.actions += hold(22) + hold(36,"MouseRight") + hold(2,"MouseRight","KeyF")
        if case == "rail":
            return w.actions + hold(87, "MouseRight")
        if case == "journey":
            w.actions += hold(58, "MouseRight")
        w.follow((-31,-3.9), (-29,-5.95), (-26.75,-6.9), (-24.,-6.41), (-22.6,-4.15))
        w.actions += hold(9)
        w.look(-21.55,-5.23)
        w.actions += hold(17,"MouseRight")
        w.follow((-20.3,-5.6), (-19.5,-7.9), (-16.,-9.1), guard=True)
        if case == "crossing":
            return w.actions + hold(12)
    else:
        w.follow((-23.8,1), (-22.3,-3.7), (-20.3,-5.6), (-19.5,-7.9), (-16,-9.1), guard=True)
    w.follow((-5,-8.3), (-1,-8.8), (2,-10.7), (9.5,-20), (13.5,-22), (16.37,-22.78))
    if case in ("pond", "journey"):
        w.follow((18,-18), (20.8,-15.36), (24,-15), (26,-16), (27.94,-19.38), (27.45,-22.13),
                 (28.7,-24.42))
        w.actions += hold(12)
        w.look(33.1,-28.1,-.09)
        w.actions += hold(30) + hold(107,"MouseRight") + hold(25)
        if case == "pond":
            return w.actions
        w.follow((27.45,-22.13),(27.94,-19.38),(26,-16),(24,-15),(20.8,-15.36),(18,-18),(16.37,-22.78))
        w.follow((18.9,-22.9),(19,-24.7),(20,-26.7),guard=True)
        w.follow((19,-29.6), (16,-32.5), (9,-36.5), (4,-42), (.1,-43.3), (-3.8,-42.5),
                 (-4.5,-39.4), (-6.7,-38.15), (-7.43,-37.08))
        w.actions += hold(20)
        w.look(w.x,w.z-1)
        return w.actions + hold(12,"MouseRight") + forgotten_forest.reconstruct("normal")
    raise ValueError(case)


def check(engine, package, scratch):
    manifest = json.loads((package / "project.json").read_bytes())
    assets = package / "assets"
    manifest["startup_scene_id"] = json.loads((assets / "journey.json").read_bytes())["forest"]
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        local = Path(tmp) / "project.json"
        local.write_text(json.dumps(manifest), encoding="utf8")
        for case in ("bench", "rail", "crossing", "pond", "journey"):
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
            x, _, z = report["camera_runtime"]["pose"]["position"]
            print(case, round(x, 2), round(z, 2), "ticks", v.get("forest.tick"), "tracings", v.get("forest.tracings",0),
                  "potion mask", v.get("forest.taken"), "hp", v["player.hp"], "horse", v["horse.hp"], flush=True)
            assert v["horse.hp"] == 40 and not v.get("horse.dead")
            if case == "bench":
                assert math.hypot(x-10, z-20) < .5
                assert v.get("forest.taken", 0) & 1 and v["inventory.health"] == 1
                assert not v.get("forest.tracings")
            elif case == "rail":
                assert v.get("forest.call",0) > 200 and v["forest.tracings"] == 1
            elif case == "crossing":
                assert v["forest.tracings"] == 3 and v["player.hp"] == 100 and v["horse.hp"] == 40
            elif case == "pond":
                assert math.hypot(x-28.7,z+24.42) < .5 and v["forest.tracings"] == 3
            elif case == "journey":
                assert v["forest.solved"] == 1 and v["forest.tracings"] == 7
                assert v["forest.taken"] == 3 and v["player.hp"] == 100


if __name__ == "__main__":
    check(*map(Path, sys.argv[1:]))

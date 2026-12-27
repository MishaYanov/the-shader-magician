"""FPS hands, pickup and full mouse-driven Chroma puzzle replay."""
import json
import math
import subprocess
import sys
import tempfile
from pathlib import Path

from sanctuary import valley_project, hold, routes, turn


def solution(first_shot, swap_seals=False):
    def aim(yaw, pitch):
        return [dict(type="camera_input", yaw_delta=yaw, pitch_delta=pitch, log_distance_delta=0.)]

    def leg(n, key):
        return hold(n, key, "ShiftLeft") + hold(24)

    def shoot(x, y, z):
        yaw = math.atan2(x, -z)
        pitch = math.atan2(y, math.hypot(x, z))
        return aim(yaw, pitch) + (hold(60,"KeyC") + hold(20) if yaw>2.9 else []) + hold(9) + hold(2, "MouseLeft") + hold(44) + aim(-yaw, -pitch)

    # Exit left of the bench. Aim while stationary to catch stale camera contacts.
    path = first_shot + aim(-.718, .265) + hold(46)
    # Exchange the first two targets to exercise the whole-set rejection.
    offset = 1.23 if swap_seals else 0.
    path += leg(29, "KeyA") + leg(134, "KeyW") + shoot(1.05 + offset, .49, -3.175)
    path += leg(43, "KeyA") + leg(33, "KeyS") + shoot(-.63, -.48, 3.7)
    path += leg(33, "KeyW") + leg(74, "KeyD") + shoot(-offset, .49, -3.02)
    path += leg(74, "KeyD") + leg(33, "KeyS") + shoot(.46, -.72, 2.86)
    return path + leg(33, "KeyW") + leg(74, "KeyA") + shoot(1.2, .49, -3.02) + hold(240)


def main(engine, project, scratch, *selected):
    cases = routes()
    cases["read"] = hold(2) + hold(49, "KeyQ")
    cases["page"] = cases["read"] + hold(10, "KeyD")
    cases["previous"] = cases["page"] + hold(55) + hold(10, "KeyA")
    cases["close"] = cases["read"] + hold(5) + hold(10, "KeyQ")
    cases["cast"] = cases["pickup"] + turn(.718) + hold(8) + hold(7, "MouseLeft")
    cases["solve"] = solution(cases["cast"])
    cases["leap"] = cases["jump"]
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        launch = valley_project(project, folder)
        replay = Path(folder) / "hands.json"
        for name in selected or ("walk", "sprint", "leap", "read", "page", "previous", "close",
                                 "bench", "cast", "solve"):
            actions = [dict(type="command", command=dict(type="start_play"))] + cases[name]
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            report = json.loads(subprocess.check_output([
                engine, *launch, "--replay", replay, "--budget-ms", "120000"]))
            values = report["gameplay_values"]
            state = next(a["state"] for a in report["native_components"]["animators"]
                         if a["key"] == "2803b04b-7407-583a-b9eb-a1a3983672e6")
            print(name, state, flush=True)
            assert bool(values.get("valley_solved")) == (name == "solve")
            if name == "bench":
                assert "chroma.pulse" in values and not values.get("chroma_unlocked")
            elif name == "solve":
                assert all(m["saturation"] > .99 for m in report["native_components"]["materials"])
            else:
                assert state == name
            if name == "cast":
                assert values["chroma.sample"] == 1
            if name in ("page", "previous"):
                assert values.get("fps.page", 0) == int(name == "page")
                x, _, z = report["camera_runtime"]["pose"]["position"]
                assert abs(x - .57) < .02 and abs(z - 68.93) < .02, "Page turn moved player"
            assert values["player.mana"] == 100, "Free interactions consumed mana"


if __name__ == "__main__":
    main(*sys.argv[1:])

"""Three replay takes, starting at the Lake shore and City gate."""
import math

import city_replay
import lake_replay
from sanctuary import hold


def lake():
    # Approach the paired crossing as usual, stop two steps earlier to
    # show the first palm raised before the guard reaches its target.
    actions = lake_replay.route("pair")
    final = max(i for i, a in enumerate(actions) if "KeyW" in a.get("keys", ()))
    actions = actions[:final + 2]
    actions[-1]["count"] -= 28
    x, z, yaw, pitch = -8., 0., math.pi / 2., 0.
    keys = []
    for a in actions:
        if a["type"] == "camera_input":
            yaw += a["yaw_delta"]
            pitch += a["pitch_delta"]
        elif a["type"] == "keyboard_input":
            keys = a["keys"]
        elif a["type"] == "tick" and "KeyW" in keys:
            # route("pair") keeps W held during a separate non-walking shot.
            if a["count"] == lake_replay.INTRO:
                continue
            x += math.sin(yaw) * a["count"] * 3.2 / 60.
            z -= math.cos(yaw) * a["count"] * 3.2 / 60.
    actions.extend(hold(3))

    def turn(u, v, frames):
        nonlocal yaw, pitch
        a = math.atan2(u - x, z - v)
        p = math.atan2(.23, math.hypot(u - x, v - z))
        for _ in range(frames):
            actions.append(dict(type="camera_input", yaw_delta=math.remainder(a - yaw, math.tau) / frames,
                                pitch_delta=(p - pitch) / frames, log_distance_delta=0.))
            actions.extend(hold(1, "MouseRight"))
        yaw, pitch = a, p

    turn(24., -8., 5)
    actions.extend(hold(16, "MouseRight"))
    turn(25., -.15, 16)
    return actions + hold(195, "MouseRight") + hold(6)


def city():
    # Use the Coal and Glass solution. Draw a return shot at the old
    # position, leave it, then face the bolt from the safe arcade.
    actions = city_replay.route("pickup")
    actions += hold(42, "KeyD", "ShiftLeft") + hold(81, "KeyW", "ShiftLeft")
    keys = city_replay.pointer(-5.46, 0.)
    actions += hold(4, *keys) + hold(3, *keys, "MouseLeft") + hold(10, *keys)
    actions += hold(18, "KeyW", "ShiftLeft") + hold(86, "KeyD", "ShiftLeft")
    keys = city_replay.pointer(2.36, -.65)
    actions += hold(4, *keys) + hold(3, *keys, "MouseLeft") + hold(21, *keys)
    return actions + hold(33, "KeyW") + hold(96, *city_replay.pointer(9., 2.))

def snare():
    # Wait at the gate until the bull is crossing to the east. At the
    # arcade jump two shots, then break north once both attacks commit.
    actions = city_replay.route("pickup") + hold(180)
    actions += hold(42, "ShiftLeft", "KeyD") + hold(99, "ShiftLeft", "KeyW")
    actions += hold(86, "ShiftLeft", "KeyD") + hold(105)
    actions += hold(1, "Space") + hold(205) + hold(1, "Space") + hold(178)
    return actions + hold(25, "ShiftLeft", "KeyW") + hold(95)


def check(runner, package):
    """Check the brief decisions before their state disappears at route end."""
    import json
    from pathlib import Path
    import subprocess
    import tempfile

    root = Path(package)
    manifest = json.loads((root / "project.json").read_bytes())
    assets = root / "assets"
    scene = json.loads((assets / "journey.json").read_bytes())
    cases = [
        ("lake", lake, 1139 + lake_replay.INTRO, "lake.relay", 60),
        ("city", city, 272, "city.imprint", 1),
        ("city", snare, 980, "city.snare", 36),
    ]
    with tempfile.TemporaryDirectory() as work:
        project = Path(work) / "project.json"
        replay = Path(work) / "input.json"
        for region, route, tick, key, expected in cases:
            manifest["startup_scene_id"] = scene[region]
            project.write_text(json.dumps(manifest), encoding="utf8")
            steps = [dict(type="command", command=dict(type="start_play"))]
            remaining = tick
            for action in route():
                if action["type"] == "tick":
                    action = dict(action, count=min(action["count"], remaining))
                    remaining -= action["count"]
                steps.append(action)
                if not remaining:
                    break
            assert not remaining
            replay.write_text(json.dumps(dict(schema_version=5, actions=steps)), encoding="utf8")
            output = subprocess.run([runner, "--project", project, "--asset-root", assets,
                                     "--replay", replay, "--budget-ms", "120000"],
                                    check=True, stdout=subprocess.PIPE, timeout=150)
            result = json.loads(output.stdout)
            assert result["play_scene_id"] == scene[region]
            values = result["gameplay_values"]
            print(key, tick, values.get(key), values.get("player.hp"))
            assert values.get(key) == expected and values["player.hp"] == 100


if __name__ == "__main__":
    import sys
    check(*sys.argv[1:])

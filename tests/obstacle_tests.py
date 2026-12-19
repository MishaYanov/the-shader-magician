"""Headless ForestWalk collision probes. Use sanctuary.py from the game tests folder."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile


def cases(suite):
    hold, curve = suite.hold, suite.run_curve
    route = suite.routes()
    sprint = "ShiftLeft"
    settle = hold(14)
    # Brake on each bend, then sprint sideways for over five metres.
    east = hold(75, "KeyW", sprint) + curve([
        (30, -.24117), (40, .36227), (52, .76275), (55, .83819)]) + settle
    west = route["landed"] + curve([
        (26, -.2606), (46, -.63281), (50, -.72878), (44, -.52326),
        (25, -.16599), (50, -.7267), (68, -.99483)]) + settle
    lip = route["approach"] + hold(6, "KeyW", sprint) + settle
    return {
        "door": hold(23, "KeyA") + settle + hold(90, "KeyW", sprint),
        "east": east + hold(74, "KeyD", sprint),
        "west": west + hold(74, "KeyA", sprint),
        "lip_left": lip + hold(70, "KeyA", sprint),
        "lip_right": lip + hold(70, "KeyD", sprint),
        "stand": route["clear"] + settle,
        "reverse": route["clear"] + settle + hold(70, "KeyS", sprint),
        "bench_solid": route["bench"] + hold(70, "KeyW", sprint),
    }


def check(name, report):
    camera = report["camera_runtime"]
    x, y, z = camera["pose"]["position"]
    state = report.get("gameplay_values") or {}
    stance = state.get("motor.stance", 0)
    print(f"{name}: x={x:.3f} y={y:.3f} z={z:.3f} stance={stance}", flush=True)
    assert camera["mode"] == "first_person" and not camera["first_person"]["target_lost"]
    assert not stance and not state.get("chroma_unlocked") and not state.get("valley_solved")
    valid = {
        "door": -.9 < x < -.2 and 103.45 < z < 103.85 and abs(y-31.84) < .1,
        "east": 8.2 < x < 9.1 and 89 < z < 91,
        "west": -5.7 < x < -4.85 and 60 < z < 62,
        "lip_left": 9.79 <= x < 10.1 and 82.5 < z < 83 and abs(y-21.64) < .1,
        "lip_right": 11.9 < x <= 12.21 and 82.5 < z < 83 and abs(y-21.64) < .1,
        "stand": abs(x+11) < .4 and 50.1 < z < 51.2 and abs(y-12.64) < .1,
        "reverse": abs(x+11) < .4 and 51.32 < z < 51.46 and abs(y-12.64) < .1,
        "bench_solid": abs(x) < .4 and 4.40 < z < 4.51 and abs(y-1.64) < .1,
    }
    assert valid[name], (name, x, y, z, stance)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, required=True)
    parser.add_argument("--project", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--suite", type=Path)
    parser.add_argument("cases", nargs="*")
    args = parser.parse_args()
    project = args.project / "project.json" if args.project.is_dir() else args.project
    suite = args.suite or project.parent / "tests/sanctuary.py"
    spec = importlib.util.spec_from_file_location("sanctuary", suite)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    probes = cases(module)
    with tempfile.TemporaryDirectory(dir=args.scratch.resolve()) as work:
        launch = module.valley_project(project, work)
        replay = Path(work) / "obstacles.json"
        for name in probes if args.cases in ([], ["all"]) else args.cases:
            actions = [{"type": "command", "command": {"type": "start_play"}}] + probes[name]
            replay.write_text(json.dumps({"schema_version": 5, "actions": actions}), encoding="utf-8")
            result = subprocess.run([args.engine.resolve(), *launch,
                                     "--replay", replay, "--budget-ms", "120000"],
                                    env=dict(os.environ, TEMP=work, TMP=work),
                                    capture_output=True, timeout=150)
            if result.returncode:
                raise RuntimeError((name, result.stderr[:700], result.stdout[:700]))
            check(name, json.loads(result.stdout))


if __name__ == "__main__":
    main()

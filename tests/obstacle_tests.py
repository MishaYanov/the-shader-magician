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
        (29, -.12889), (32, .64215), (36, .80424)]) + settle
    west = route["landed"] + curve([
        (22, -.51257), (35, -.77117), (29, -.50532), (32, -.70237), (50, -1.04101)]) + settle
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
        "door": -.9 < x < -.2 and 65.45 < z < 65.85 and abs(y-19.84) < .1,
        "east": 5.45 < x < 6.0 and 56 < z < 58,
        "west": -5.35 < x < -4.75 and 39.5 < z < 41.5,
        "lip_left": 4.79 <= x < 5.1 and 52.5 < z < 53.0 and abs(y-13.64) < .1,
        "lip_right": 6.9 < x <= 7.21 and 52.5 < z < 53.0 and abs(y-13.64) < .1,
        "stand": abs(x+6.0) < .4 and 34.1 < z < 35.2 and abs(y-8.64) < .1,
        "reverse": abs(x+6.0) < .4 and 35.32 < z < 35.46 and abs(y-8.64) < .1,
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

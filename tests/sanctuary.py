"""Headless Sanctuary acceptance checks. No edits to the supplied project."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile


def hold(ticks, *keys):
    return [{"type": "keyboard_input", "keys": list(keys)},
            {"type": "tick", "count": ticks}]


def turn(delta):
    return [{"type": "camera_input", "yaw_delta": delta,
             "pitch_delta": 0., "log_distance_delta": 0.}]


def run_curve(legs):
    """Hold sprint while turning to each successive heading in radians."""
    actions, yaw = [], 0.
    for ticks, angle in legs:
        actions += turn(angle-yaw) + hold(ticks, "KeyW", "ShiftLeft")
        yaw = angle
    return actions + turn(-yaw)


def routes():
    w, c, shift = "KeyW", "KeyC", "ShiftLeft"
    # Narrow doorway, then turn east to reach the broken span.
    approach = hold(75, w, shift) + run_curve([
        (30, -.24117), (40, .36227), (52, .76275), (55, .83819),
        (51, .7382), (40, .36248), (7, -.07081)])
    miss = approach + hold(40, w) + hold(15)
    recover = miss + hold(15, "KeyS") + hold(12) + hold(18, "KeyD") + hold(12) + hold(32, w)
    launch = approach + hold(2, w, shift, "Space")
    jump = launch + hold(16, w, shift)
    landed = jump + hold(25, w, shift)
    # Two descending turns to the timber. Running into it should arrest movement.
    blocked = landed + run_curve([
        (26, -.2606), (46, -.63281), (50, -.72878), (44, -.52326),
        (25, -.16599), (50, -.7267), (68, -.99483), (68, -.98308),
        (36, -.81153), (27, -.38705), (26, 0.)])
    under = blocked + hold(28, w, c) + hold(5, w)
    clear = under + hold(19, w)
    # Swing east again, then back southwest to the unchanged village entrance.
    downhill = [
        (14, 0.), (27, .38737), (37, .83321), (70, 1.01548),
        (75, 1.0492), (65, .95185), (31, .64634), (25, .01813),
        (30, -.52539), (51, -.75248), (50, -.73264), (28, -.48964),
        (25, -.07524), (201, 0.)]
    lane = clear + run_curve(downhill[:-3])
    bench = clear + run_curve(downhill) + hold(24)
    pickup = bench + hold(3, "KeyF") + hold(24)
    settled = pickup + hold(100)
    read = hold(2, "KeyQ") + hold(52)
    return {
        "start": hold(4),
        "look": [{"type": "camera_input", "yaw_delta": 0.25,
                  "pitch_delta": 0.1, "log_distance_delta": 0.0}] + hold(4),
        "early": hold(3, "KeyF") + hold(6),
        "left": hold(22, "KeyA"),
        "right": hold(22, "KeyD"),
        "back": hold(22, "KeyS"),
        "door_book": hold(70, w),
        # Straight out of the doorway. The old rock box stopped both at z=99.4.
        "rock_walk": hold(170, w),
        "rock_sprint": hold(142, w, shift),
        "rock_return": hold(178, w) + hold(85, "KeyS"),
        "walk": hold(35, w),
        "sprint": hold(35, w, shift),
        "wall": hold(30, "KeyA") + hold(12) + hold(95, w),
        "approach": approach,
        "landed": landed,
        "miss": miss,
        "recover": recover,
        "jump": jump,
        "blocked": blocked,
        "under": under,
        "clear": clear + hold(10, w),
        "lane": lane + hold(10),
        "running": lane,
        "bench": bench,
        "pickup": pickup,
        "repeat": settled + hold(3, "KeyF"),
        "journal": settled + read,
        "closed": settled + read + read,
        "early_read": pickup + read + read,
        "lingering": settled + hold(900),
    }


def check(name, report):
    camera = report["camera_runtime"]
    pose = camera["pose"]
    x, y, z = pose["position"]
    values = report.get("gameplay_values") or {}
    materials = report["native_components"]["materials"]
    colors = sum(m["saturation"] > 0.01 for m in materials)
    stance = values.get("motor.stance", 0)
    unlocked = values.get("chroma_unlocked", 0)
    print(f"{name}: xyz={x:.3f},{y:.3f},{z:.3f} stance={stance} "
          f"Chroma={unlocked} colored={colors}/{len(materials)}", flush=True)
    assert camera["mode"] == "first_person" and not camera["first_person"]["target_lost"], camera
    assert not values.get("valley_solved"), "Movement or pickup completed the puzzle"
    assert unlocked == int(name in ("pickup", "repeat", "journal", "closed", "early_read", "lingering")), "Wrong Chroma unlock state"
    assert materials and (0 < colors < len(materials) if unlocked else colors == 0), "Color leaked"
    valid = {
        "start": abs(x-.57)<.05 and abs(y-31.84)<.08 and abs(z-106.93)<.1 and abs(pose["yaw"])<.01 and abs(pose["pitch"]+.265)<.01,
        "look": abs(pose["yaw"]-.25)<.01 and abs(pose["pitch"]+.165)<.01,
        "early": abs(z-106.93)<.1,
        "left": x<.1,
        "right": .88<x<1.05,
        "back": z>107.4,
        "rock_walk": abs(x-.57)<.05 and 98<z<98.35 and 30.87<y<31.04,
        "rock_sprint": abs(x-.57)<.05 and 95.8<z<96.3 and 29.3<y<29.7,
        "rock_return": abs(x-.57)<.05 and 100.9<z<101.3 and 31.5<y<31.75,
        "door_book": 96 < z < 104.5,
        "walk": 105.1<z<105.7,
        "sprint": 104.2<z<104.8,
        "wall": abs(x+1)<.5 and 103.3<z<104.1,
        "approach": abs(x-11)<.4 and 83.2<z<83.8,
        "miss": 81.4<z<82.5 and abs(y-20.89)<.16,
        "recover": 11.65<x<12.3 and 79.5<z<81.5 and abs(y-21.64)<.18,
        "jump": 81.5<z<82.5 and y>22.18,
        "landed": abs(x-11)<.5 and 79.6<z<80.4 and abs(y-21.64)<.14,
        "blocked": abs(x+11)<.5 and 52.4<z<52.8 and abs(y-12.64)<.1,
        "under": 51.45<z<52.45 and abs(y-12.02)<.1 and stance>900,
        "clear": 50.52<z<51.1 and y>12.4 and stance==0,
        "lane": 20 < z < 31,
        "running": 20 < z < 31,
        "bench": 3.4 < z < 5.41 and y < 1.8,
        "pickup": 3.4 < z < 5.41 and y < 1.8 and values.get("chroma.lift",0)>0,
        "journal": values.get("fps.pose") == 8,
        "closed": values.get("fps.pose") == 0,
        "early_read": values.get("fps.pose") == 0,
        "lingering": values.get("tutorial.book") == 1,
        "repeat": values.get("chroma.lift")==0 and not values.get("valley_solved"),
    }
    hints = {"door_book": 5, "start": 1, "look": 1, "early": 1, "approach": 2, "blocked": 3,
             "lane": 4, "running": 0, "walk": 0, "jump": 0, "landed": 0, "under": 0, "clear": 0, "bench": 0, "pickup": 0,
             "repeat": 5, "journal": 0, "closed": 0, "early_read": 0, "lingering": 5}
    if name in hints:
        assert values.get("hud.movement", 0) == hints[name], (name, pose, values)
    assert valid[name], (name, pose, values)


def valley_project(project, workspace):
    """Use the same packaged Valley assets without launching the Player-only menu."""
    project = Path(project).resolve()
    assets = project.parent / "assets"
    journey = assets / "journey.json"
    if not journey.exists():
        return ["--project", project]
    manifest = json.loads(project.read_bytes())
    config = json.loads(journey.read_bytes())
    assert manifest["startup_scene_id"] != config["new_game"], "Title scene must be the startup"
    assert config["new_game"] in config["levels"]
    manifest["startup_scene_id"] = config["new_game"]
    local = Path(workspace) / "valley-project.json"
    local.write_text(json.dumps(manifest), encoding="utf8")
    return ["--project", local, "--asset-root", assets]


def check_forest(project):
    """Ensure the compiled and authored scenes reference the same runnable features."""
    manifest = json.loads(project.read_bytes())
    scene_path = next(s["asset_path"] for s in manifest["scenes"]
                      if s["asset_path"] == "scenes/colorless-valley.json")
    assets = project.parent / "assets"
    scene = json.loads((assets / scene_path).read_bytes())
    by_key = {entity["key"]: entity for entity in scene["entities"]}
    held = by_key[scene["bindings"]["first_person_held"]]
    assert held["parent"] == scene["default_game_camera"], "Equipment detached from eyes"
    catalog = json.loads((assets / "asset-catalog.json").read_bytes())
    ids = {a["id"]: a for a in catalog["assets"]}
    models = {c["data"]["asset_id"] for e in by_key.values() for c in e["components"]
              if c["data"].get("model_path", "").startswith("models/forestwalk/Wood")}
    chains = {c["base"]["model"]: c for c in manifest["visibility"]["mesh_lods"]}
    assert models and models <= chains.keys(), "Missing woodland LOD"
    for model in models:
        variants = chains[model]["variants"]
        assert len(variants) >= 2
        assert variants[0]["below_height_px"] > variants[1]["below_height_px"]
        for level in variants:
            source = level["source"]
            asset = ids[source["model"]]
            assert source["mesh"] in {m["identity"]["id"] for m in asset["meshes"]}
            assert (assets / asset["path"]).is_file(), asset["path"]




def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", type=Path, required=True)
    parser.add_argument("--project", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("cases", nargs="*", help="Space separated route names, or all")
    args = parser.parse_args()
    project = args.project / "project.json" if args.project.is_dir() else args.project
    check_forest(project)
    paths = routes()
    cases = list(paths) if args.cases == ["all"] else args.cases or ["start", "pickup"]
    for case in cases:
        if case not in paths:
            parser.error("Unknown route. Choose from " + ", ".join(paths))
    with tempfile.TemporaryDirectory(dir=args.scratch) as workspace:
        launch = valley_project(project, workspace)
        replay = Path(workspace).resolve() / "tutorial.json"
        for name in cases:
            actions = [{"type": "command", "command": {"type": "start_play"}}] + paths[name]
            replay.write_text(json.dumps({"schema_version": 5, "actions": actions}), encoding="utf-8")
            result = subprocess.run([args.engine.resolve(), *launch,
                                     "--replay", replay, "--budget-ms", "120000"],
                                    env=dict(os.environ, TEMP=workspace, TMP=workspace),
                                    capture_output=True, timeout=150)
            if result.returncode:
                raise RuntimeError((name, result.stderr[:700], result.stdout[:700]))
            check(name, json.loads(result.stdout))


if __name__ == "__main__":
    main()

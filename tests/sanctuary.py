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
        (29, -.12889), (32, .64215), (36, .80424), (32, .69957), (20, .30065)])
    miss = approach + hold(40, w) + hold(15)
    recover = miss + hold(15, "KeyS") + hold(12) + hold(18, "KeyD") + hold(12) + hold(32, w)
    launch = approach + hold(2, w, shift, "Space")
    jump = launch + hold(16, w, shift)
    landed = jump + hold(25, w, shift)
    # Two descending turns to the timber. Running into it should arrest movement.
    blocked = landed + run_curve([
        (22, -.51257), (35, -.77117), (29, -.50532), (32, -.70237),
        (50, -1.04101), (42, -.92714), (19, -.17909), (15, 0.)])
    under = blocked + hold(28, w, c) + hold(5, w)
    clear = under + hold(19, w)
    # Swing east again, then back southwest to the unchanged village entrance.
    downhill = [
        (17, .16859), (27, .8109), (37, 1.0288), (39, 1.06611),
        (42, .93429), (19, .28845), (22, -.51216), (35, -.77347),
        (30, -.58645), (37, -.01616), (155, .00134)]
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
        # Straight out of the doorway. The straight now ends at the first bend near z=59.
        "rock_walk": hold(170, w),
        "rock_sprint": hold(122, w, shift),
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
        "start": abs(x-.57)<.05 and abs(y-19.84)<.08 and abs(z-68.93)<.1 and abs(pose["yaw"])<.01 and abs(pose["pitch"]+.265)<.01,
        "look": abs(pose["yaw"]-.25)<.01 and abs(pose["pitch"]+.165)<.01,
        "early": abs(z-68.93)<.1,
        "left": x<.1,
        "right": .88<x<1.05,
        "back": z>69.4,
        "rock_walk": abs(x-.57)<.05 and 60.0<z<60.35 and 18.0<y<18.37,
        "rock_sprint": abs(x-.57)<.05 and 59.4<z<59.8 and 17.5<y<18.0,
        "rock_return": abs(x-.57)<.05 and 62.9<z<63.3 and 19.5<y<19.75,
        "door_book": 58.0 < z < 66.5,
        "walk": 67.1<z<67.7,
        "sprint": 66.2<z<66.8,
        "wall": abs(x+1)<.5 and 65.3<z<66.1,
        "approach": abs(x-6.0)<.4 and 53.2<z<53.8,
        "miss": 51.4<z<52.5 and abs(y-12.89)<.16,
        "recover": 6.65<x<7.3 and 49.5<z<51.5 and abs(y-13.64)<.18,
        "jump": 51.5<z<52.5 and y>14.18,
        "landed": abs(x-6.0)<.5 and 49.6<z<50.4 and abs(y-13.64)<.14,
        "blocked": abs(x+6.0)<.5 and 36.4<z<36.8 and abs(y-8.64)<.1,
        "under": 35.45<z<36.45 and abs(y-8.02)<.1 and stance>900,
        "clear": 34.52<z<35.1 and y>8.4 and stance==0,
        "lane": 18 < z < 26,
        "running": 18 < z < 26,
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

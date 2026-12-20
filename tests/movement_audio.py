"""Run with engine-headless, packaged project directory and temporary parent."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from sanctuary import hold, routes


def replay(engine, package, chapter, actions, scratch):
    config = json.loads((package / "assets/journey.json").read_bytes())
    project = json.loads((package / "project.json").read_bytes())
    project["startup_scene_id"] = config[chapter]
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        temp = Path(folder)
        manifest = temp / "project.json"
        manifest.write_text(json.dumps(project))
        route = temp / "route.json"
        route.write_text(json.dumps({"schema_version": 5, "actions": [
            {"type": "command", "command": {"type": "start_play"}}, *actions]}))
        run = subprocess.run([engine, "--project", manifest, "--asset-root",
                              package/"assets", "--replay", route, "--budget-ms", "180000"],
                             capture_output=True, timeout=210, env=dict(os.environ, TEMP=folder, TMP=folder))
        if run.returncode:
            raise RuntimeError(run.stderr[-1500:])
        report = json.loads(run.stdout)
        values = report["gameplay_values"]
        contact = values.get("audio.contact", 0)
        return (contact >> 6, contact & 7, (contact >> 3) & 3, bool(contact & 32))


def main():
    engine, package, scratch = sys.argv[1], Path(sys.argv[2]), sys.argv[3]
    cases = {
        "idle": ("valley", hold(120)),
        "air": ("valley", hold(2,"Space")+hold(14,"KeyW")),
        "land": ("valley", hold(2,"Space")+hold(60)),
        "walk": ("valley", hold(35,"KeyW")),
        "sprint": ("valley", hold(35,"KeyW","ShiftLeft")),
        "crouch": ("valley", hold(48,"KeyW","KeyC")),
        "trail": ("valley", routes()["rock_sprint"]),
        "pavement": ("valley", routes()["bench"]),
        "forest": ("forest", hold(6)+hold(2,"KeyE")+hold(15)+hold(45,"KeyW")),
        "mountains": ("mountains", hold(6)+hold(2,"KeyE")+hold(15)+hold(40,"KeyW")),
        "stopped": ("valley", hold(35,"KeyW")+hold(120)),
    }
    results = {name:replay(engine,package,chapter,actions,scratch)
                for name,(chapter,actions) in cases.items()}
    for name, value in results.items():
        print(name,value,flush=True)
    assert results["idle"][0]==0
    assert results["air"][0]==0
    assert results["land"][0]>0 and results["land"][2]==3
    assert results["walk"][0]>0 and results["walk"][2]==1
    assert results["sprint"][0]>0 and results["sprint"][2]==2 and not results["sprint"][3]
    assert results["crouch"][0]>0 and results["crouch"][2]==0 and not results["crouch"][3]
    assert results["trail"][1] in (1,3)
    assert results["pavement"][1]==2
    assert results["forest"][0]>0 and results["forest"][1] in (0,1)
    assert results["mountains"][0]>0 and results["mountains"][1]==5
    # Releasing movement may complete the last accelerated step. It must not
    # produce repeated new events while the character stands still.
    assert results["stopped"][0] <= results["walk"][0]+1


if __name__ == "__main__":
    main()

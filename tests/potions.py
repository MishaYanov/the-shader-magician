"""Replay the peaceful route to a mana bottle, then cast and drink."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from sanctuary import valley_project, hold, routes


def run(engine, project, scratch):
    actions = [dict(type="command", command=dict(type="start_play"))]
    actions += routes()["pickup"] + hold(40)
    actions += hold(26,"KeyA","ShiftLeft") + hold(24)
    actions += hold(46,"KeyW","ShiftLeft") + hold(24)
    actions += hold(24,"MouseLeft") + hold(2) + hold(2,"Digit2") + hold(3)
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        launch = valley_project(project, folder)
        replay = Path(folder) / "inventory.json"
        replay.write_text(json.dumps(dict(schema_version=5,actions=actions)))
        result = json.loads(subprocess.check_output([
            engine, *launch, "--replay", replay, "--budget-ms", "120000"]))
        v = result["gameplay_values"]
        print(result["camera_runtime"]["pose"]["position"], v)
        assert v.get("valley.taken",0)&2
        assert v["inventory.mana"]==0 and v["player.mana"]==100
        assert v["inventory.notice"]==2 and v["inventory.ticks"]>50
        assert v["stream.clock"]>=20 and not v.get("deer.dead",0)


if __name__=="__main__":
    run(*sys.argv[1:])

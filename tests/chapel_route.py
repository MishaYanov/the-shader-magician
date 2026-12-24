"""Play the hill from a clean chapter entrance using real movement and mouse bindings."""
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from sanctuary import hold

MAP = (Path(__file__).resolve().parents[1] / "gameplay/areas/chapel-of-light/chapel_map.rs").read_text()
RODS = json.loads(MAP.split("pub const RODS:", 1)[1].split("=", 1)[1].split(";", 1)[0])
GRID = json.loads(MAP.split("const HEIGHTS:", 1)[1].split("=", 1)[1].split(";", 1)[0].replace(",\n]", "\n]"))


def floor(x, z):
    u, v = x+21, 16-z
    i, j = int(u), int(v)
    def row(n):
        return GRID[n][i] + (u-i)*(GRID[n][i+1]-GRID[n][i])
    return (row(j) + (v-j)*(row(j+1)-row(j))) * .001


def route(case):
    actions = hold(6) + hold(2, "KeyE") + hold(10)
    x, z, yaw, pitch = .9, 12., 0., .12

    def look(a, p):
        nonlocal yaw, pitch
        actions.append(dict(type="camera_input", yaw_delta=math.remainder(a-yaw, math.tau),
                            pitch_delta=p-pitch, log_distance_delta=0.))
        yaw, pitch = a, p

    def walk(a, b):
        nonlocal x, z
        look(math.atan2(a-x, z-b), .1)
        n = round(math.hypot(a-x, b-z)/.08)
        actions.extend(hold(n, "KeyW", "ShiftLeft") + hold(18, "ShiftLeft") + hold(4))
        x += n*.08*math.sin(yaw)
        z -= n*.08*math.cos(yaw)

    def cast(index):
        a, y, b = RODS[index]
        look(math.atan2(a-x, z-b), math.atan2(y-1.64-floor(x,z), math.hypot(a-x,b-z)))
        actions.extend(hold(10) + hold(2, "MouseRight") + hold(8))

    walk(-2.2, 5.4)
    actions += hold(2, "KeyF") + hold(8)
    if case == "pickup":
        return actions
    if case == "switch":
        actions += hold(2, "KeyB") + hold(5)
        walk(-10,-5)
        cast(1)
        actions += hold(2, "KeyV") + hold(5)
        cast(1)
        return actions
    if case == "invalid":
        cast(0)
        return actions
    if case == "far":
        cast(1)
        return actions
    if case == "fade":
        walk(1.4, 5.4)
        for a,b,i in [(1.4,-7,2),(1.4,-14,6),(1.4,-23,9),(-1.2,-30,10),(-1.2,-40,13),(0,-49,15)]:
            walk(a,b)
            cast(i)
        return actions
    for a,b,i in [(-10,-5,1),(-10,-16,5),(-14,-27,8),(-12,-37,12),(-2,-49,15)]:
        walk(a,b)
        cast(i)
        if case == "first":
            return actions
    actions += hold(125)
    walk(0,-50)
    walk(0,-53.8)
    actions += hold(2,"KeyF") + hold(5)
    walk(0,-57)
    if case=="atlas":
        actions += hold(2,"KeyQ") + hold(52)
        for _ in range(2):
            actions += hold(2,"KeyA") + hold(60)
        actions += hold(2,"ArrowUp") + hold(5) + hold(2,"Enter") + hold(120)
    return actions


def play(engine, pkg, tmp, case):
    assets = pkg/"assets"
    data = json.loads((pkg/"project.json").read_bytes())
    data["startup_scene_id"] = next(s["id"] for s in data["scenes"]
                                    if s["asset_path"] == "scenes/chapel-of-light.json")
    local = Path(tmp)/"project.json"
    local.write_text(json.dumps(data))
    replay = Path(tmp)/"route.json"
    actions = [dict(type="command",command=dict(type="start_play"))]+route(case)
    replay.write_text(json.dumps(dict(schema_version=5,actions=actions)))
    proc = subprocess.run([engine,"--project",local,"--asset-root",assets,"--replay",replay,"--budget-ms","180000"],
                          capture_output=True,timeout=210,env=dict(os.environ,TEMP=tmp,TMP=tmp))
    if proc.returncode:
        raise RuntimeError((proc.stderr[-950:],proc.stdout[:280]))
    report = json.loads(proc.stdout)
    values = report["gameplay_values"]
    x,y,z = report["camera_runtime"]["pose"]["position"]
    print(case,(x,y,z),{k:v for k,v in values.items() if v and k.startswith(
          ("chapel","lumina","hud","player"))},flush=True)
    if case=="atlas":
        valley = next(s["id"] for s in data["scenes"] if s["asset_path"]=="scenes/colorless-valley.json")
        assert report["play_scene_id"]==valley, (report["play_scene_id"],values.get("fps.page"),values.get("atlas.target"))
        assert values["lumina_unlocked"]==values["chapel.solved"]==1
        return
    assert report["play_scene_id"] == data["startup_scene_id"]
    assert values["lumina_unlocked"] == values["lumina.equipped"] == 1
    assert values["player.mana"] == 100
    rod,rays = {"solve":(15,1),"first":(1,5),"switch":(1,5)}.get(case,(0,6))
    assert values.get("chapel.rod",0)==rod and values["chapel.rays"]==rays
    assert values.get("chapel.solved",0)==int(case=="solve")
    if case=="solve":
        assert z < -56 and not values.get("chapel.dawn") and values["chapel.chisel"]==1
    elif case=="fade":
        assert z < -47 and values["chapel.fade"]>0
    elif case in ("invalid","far"):
        assert values["chapel.reject"]>0 and values["chapel.aim"]==(2 if case=="invalid" else 3)


if __name__=="__main__":
    for case in sys.argv[3:] or ("pickup","invalid","far","first","switch","fade","solve"):
        with tempfile.TemporaryDirectory() as tmp:
            play(sys.argv[1], Path(sys.argv[2]).resolve(), tmp, case)

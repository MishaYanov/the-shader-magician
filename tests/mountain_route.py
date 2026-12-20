"""Real camera/input routes from the authored entrance, against a staged package."""
import itertools
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
from sanctuary import hold


def route(case):
    actions = hold(6) + hold(2, "KeyE") + hold(15)
    x, z, yaw, pitch = 0., 56.2, 0., -.085

    def aim(a, p):
        nonlocal yaw, pitch
        actions.append(dict(type="camera_input", yaw_delta=math.remainder(a-yaw, math.tau),
                            pitch_delta=p-pitch, log_distance_delta=0.))
        yaw, pitch = a, p

    def walk(*points):
        nonlocal x, z
        for a, b in points:
            aim(math.atan2(a-x, z-b), -.085)
            n = round(math.hypot(a-x, b-z)/.08)
            actions.extend(hold(n, "KeyW", "ShiftLeft") + hold(18, "ShiftLeft"))
            x += n*.08*math.sin(yaw)
            z -= n*.08*math.cos(yaw)
        actions.extend(hold(4))

    def cast(a, b, up, preview=False):
        aim(math.atan2(a-x, z-b), -math.atan2(1.64, math.hypot(a-x,b-z)))
        actions.extend(hold(3, "ArrowUp" if up else "ArrowDown") + hold(5))
        if not preview:
            actions.extend(hold(2, "MouseLeft") + hold(23))

    walk((-3.1,52.3),(-3.77,48.4),(-1.95,44.55),(-.81,42.92),(5.5,42.9))
    actions += hold(2, "KeyF") + hold(6)
    if case=="pickup":
        return actions
    walk((-.8,42.9),(-2.6,40.52),(-7.55,38.81),(-17.05,37.6),(-22.44,36.19),
         (-25.81,33.96),(-27.17,30.92),(-26.5,27.01),(-23.28,24.39),(-20.66,23.87),(-15.6,23.8))
    cast(-7.7,23.8,case!="invalid",case=="preview")
    if case in ("invalid","quarry","preview"):
        return actions
    if case=="reset":
        walk((-15.53,25.6))
        actions += hold(2,"KeyF")+hold(5)
        return actions
    if case=="fall":
        walk((-8,23.8),(-8,19.9))
        return actions+hold(50)
    walk((10.,23.8),(14.8,22.84),(18.24,20.99),(20.26,18.55),(20.81,15.9),
         (19.85,13.38),(17.35,11.35),(13.26,10.16),(9.25,10.))
    cast(-2.15,10.,True)
    cast(1.65,10.,False)
    if case=="mine":
        return actions
    walk((-19.2,10.))
    if case in ("cliff","goat","armor","death","push","lethal"):
        walk((-24.63,9.3),(-31.48,6.51),(-35.22,3.7))
        if case in ("armor","push","lethal"):
            walk((-36.1,2.7))
            aim(math.atan2(-37.25-x,z+.7), -.02)
            if case=="armor":
                return actions+hold(115,"MouseRight")
            if case=="push":
                return actions+hold(8)+hold(2,"MouseLeft")+hold(5)
            return actions+hold(2,"KeyE")+hold(12)+hold(360,"MouseLeft")
        walk((-37.3,.9))
        if case in ("goat","death"):
            return actions+hold(940 if case=="death" else 115)
        walk((-38.48,-3.36),(-37.,-7.3),(-33.81,-10.66),(-30,-12.46),(-25.55,-12.7),(-20.47,-11.37))
    else:
        walk((-18.2,6.2),(-15.7,3.3),(-11.8,1.4),(-6.6,.3),(-2.4,-1.2),(-.2,-3.4),
             (.1,-5.8),(-1.5,-7.9),(-5.,-9.4),(-14.8,-10.4),(-19.1,-10.8))
    walk((-22.79,-15.16),(-24.07,-18.74),(-22.87,-21.65),(-20.78,-23.2))
    casts = [(-10.85,True),(-5.35,False),(5.65,True),(11.15,False)]
    if case.startswith("order"):
        casts = list(itertools.permutations(casts))[int(case[5:])]
    for a,up in casts:
        cast(a,-23.2,up)
    if case=="bridge" or case.startswith("order"):
        return actions
    walk((21.1,-23.2),(25.49,-24.37),(26.96,-25.63),(28.4,-29.55),(28.4,-33.2))
    return actions


def play(engine, pkg, tmp, case):
    assets = pkg/"assets"
    config = json.loads((assets/"journey.json").read_bytes())
    data = json.loads((pkg/"project.json").read_bytes())
    data["startup_scene_id"] = config["mountains"]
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
          ("mountain","terra","hud","player","goat"))},flush=True)
    assert report["play_scene_id"] == config["mountains"]
    if case=="death":
        assert z>54 and values["player.hp"]==100
        return
    assert values["terra_unlocked"]==1
    if case=="preview":
        assert values["mountain.preview"]==1
    if case=="invalid":
        assert values["mountain.invalid"]==1
    if case=="fall":
        assert x<-13 and values["player.hp"]==100
    if case=="push":
        assert values["player.mana"]==80 and values["goat.hp"]==50
    if case=="lethal":
        assert values["goat.dead"]==1
    if case=="goat":
        assert values["player.hp"]==75
    if case=="armor":
        assert values["player.hp"]==90
    if case.startswith("order"):
        assert values.get("mountain.solved")==1 and values["player.mana"]==100
    if case in ("solve","bridge","cliff"):
        assert values.get("mountain.solved")==1
        if case!="bridge":
            assert values.get("mountain.exit")==1
        if case!="cliff":
            assert values["player.hp"]==100 and values["player.mana"]==100


if __name__=="__main__":
    names = sys.argv[4:] or ["solve","cliff"]
    if names == ["orders"]:
        names = [f"order{i}" for i in range(24)]
    for name in names:
        with tempfile.TemporaryDirectory(dir=sys.argv[3]) as folder:
            play(sys.argv[1],Path(sys.argv[2]),folder,name)

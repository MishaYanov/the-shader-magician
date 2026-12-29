"""Mirror Lake keyboard and mouse replay. Each case starts at the shore."""
import json
import math
import os
import struct
from pathlib import Path
import subprocess
import sys
import tempfile
from sanctuary import hold


def check_models(package):
    # Native pose ranges index the exported primitives. A flat Blender rebake
    # without the articulation step would silently remove the leaf and glove.
    root = package / "assets/models/lake"
    def materials(name):
        with (root / (name + ".glb")).open("rb") as src:
            header = src.read(20)
            data = json.loads(src.read(struct.unpack_from("<I", header, 12)[0]))
        return [data["materials"][p["material"]] for p in data["meshes"][0]["primitives"]]
    mage = materials("mage")
    assert [part["name"] for part in mage[41:]] == [
        "Silk cuff", "Offering glove", "Bronze clasp", "Moon vellum", "Midnight ink"]
    assert all(part["doubleSided"] and not any(part["emissiveFactor"]) for part in mage[-2:])
    scene = json.loads((package / "assets/scenes/mirror-lake.json").read_bytes())
    echo = next(e for e in scene["entities"] if e["key"] == "lake-echo")
    parts = {c["id"]: c["data"] for c in echo["components"] if c["enabled"]}
    assert parts["mesh"]["model_path"] == "models/magician/MagicianNull.glb"
    assert parts["animator"]["settings"]["binding"]["source"]["asset_id"] == parts["mesh"]["asset_id"]
    with (package / "assets" / parts["mesh"]["model_path"]).open("rb") as src:
        rig = json.loads(src.read(struct.unpack_from("<I", src.read(20), 12)[0]))
    assert len(rig["meshes"][0]["primitives"]) == 64
    assert {"Walk", "Sprint", "Idle", "Hit", "ChromaBolt", "SpeculaReflect"} <= {a["name"] for a in rig["animations"]}
    for stage, count in enumerate((5,5,3), 1):
        parts = materials(f"span-{stage}")
        assert len(parts) == 2 * count
        assert all("Basic" in p["name"] for p in parts[:count])
        assert all("Modular" in p["name"] for p in parts[count:])


INTRO = 450  # lake_route::INTRO. The intent plane keeps moving, the walker does not.


def route(case="solve"):
    actions = hold(12)
    x,z,yaw,pitch = -8.,0.,math.pi/2,0.

    def look(u,v,h=2.17):
        nonlocal yaw,pitch
        a=math.atan2(u-x,z-v)
        p=math.atan2(h-2.17,math.hypot(u-x,v-z))
        actions.append(dict(type="camera_input",yaw_delta=math.remainder(a-yaw,math.tau),
                            pitch_delta=p-pitch,log_distance_delta=0.))
        yaw,pitch=a,p

    def walk(u,v,*,reveal=False):
        nonlocal x,z
        look(u,v)
        ticks=round(math.hypot(u-x,v-z)*60/3.2)
        actions.extend(hold(2)+hold(ticks,"KeyW"))
        if reveal:
            actions.extend(hold(INTRO,"KeyW"))
        actions.extend(hold(3))
        x+=math.sin(yaw)*ticks*3.2/60
        z-=math.cos(yaw)*ticks*3.2/60

    def mirror(u,v,h=-1.51,t=22):
        look(u,v,h)
        actions.extend(hold(14)+hold(t,"MouseRight")+hold(15))

    if case=="float":
        walk(-5.,-1.9)
        return actions+hold(3,"KeyF")+hold(5)
    walk(-.54,0)
    if case=="level":
        return actions+hold(3,"KeyF")+hold(25)
    look(2.65,0,-1.27)
    actions+=hold(42)
    if case=="shore":
        return actions
    actions+=hold(3,"KeyF")+hold(8)
    if case=="handoff":
        # Keep watching the offered sheet after it breaks the water surface.
        return actions+hold(17)
    if case=="fall":
        walk(2.,0.)
        return actions+hold(36)
    if case=="attack":
        look(10,1.2,-1.51)
        return actions+hold(8)+hold(32,"MouseLeft")
    mirror(10,1.2)
    if case=="first":
        return actions
    if case in ("intro", "skip", "hold-through", "raise-after"):
        look(3.6,-2.48)
        actions+=hold(2)+hold(42,"KeyW")
        if case=="skip":
            return actions+hold(1,"KeyW","KeyE")
        if case=="hold-through":
            return actions+hold(INTRO+200, "MouseRight")
        if case=="raise-after":
            return actions+hold(INTRO)+hold(200, "MouseRight")
        return actions+hold(120,"KeyW","MouseRight","MouseLeft")
    if case=="reset":
        walk(2,2,reveal=True)
        return actions+hold(40)
    if case=="stagger":
        # Walk toward the ring, then interrupt the uncommitted charge with
        # thirty ticks of the ordinary paint stream before the white flash.
        look(8,-5.55,2.4)
        return actions+hold(2)+hold(46,"KeyW")+hold(INTRO,"KeyW")+hold(30,"KeyW","MouseLeft")+hold(4)
    walk(3.6,-2.48,reveal=True)
    if case!="dodge":
        if case=="slip":
            # The white charge fixes the shot just as the walk ends. Step
            # aside, then stand still and let it pass without lifting Specula.
            look(8,-5.55,2.4)
            return actions+hold(14,"KeyD")+hold(70)
        if case=="hurt":
            return actions+hold(131)
        if case=="shatter":
            look(8,-5.55,2.4)
            return actions+hold(120,"MouseRight")
        if case in ("precise", "catch", "held", "tap", "focus"):
            # The first bolt reaches the stationary walker on tick 417 + INTRO.
            # Test both edges of the 12-tick window with ordinary controls.
            look(8,-5.55,2.4)
            if case=="tap":
                return actions+hold(60)+hold(1,"MouseRight")+hold(1)
            if case=="focus":
                return actions+hold(54)+hold(7,"MouseRight","MouseLeft")
            if case in ("catch","held"):
                age=12 if case=="catch" else 13
                return actions+hold(61-age)+hold(age,"MouseRight")
            # Match the original solve route's departure time and aim.
            actions+=hold(54)+hold(112,"MouseRight")+hold(15)
        else:
            mirror(8,-5.55,2.4,152)
        if case=="return":
            return actions
    else:
        # First bolt tracks the old position, cross to the other side of the span.
        actions+=hold(9)
        walk(5.82,-2.84)
    walk(10,-6.9)
    walk(12,-7.)
    mirror(25,-13,t=29)
    if case=="blocked":
        return actions
    if case=="south":
        walk(16.,-7.)
        mirror(25,-13)
        return actions
    walk(13.,-12.)
    mirror(25,-13)
    if case=="second":
        return actions
    walk(15.,-7.)
    walk(16.,-7.)
    if case in ("flank", "interrupt", "punish"):
        # Keep the banks in frame while the second twin passes the first.
        walk(18.55,-6.19)
        if case == "flank":
            look(26.,-3.6,2.33)
            return actions+hold(33)+hold(21,"KeyD")+hold(81)
        look(23.1,-8.05,2.4)
        actions+=hold(2)+hold(20,"MouseLeft")
        if case == "interrupt":
            return actions+hold(21)
        look(23.1,-8.57,1.62)
        return actions+hold(54,"MouseLeft")+hold(12)
    if case!="dodge":
        walk(20.,-5.73)
        mirror(24,-8,2.4,156)
        mirror(25,-.15,2.4,225)
        if case=="pair":
            return actions
    if case=="seam":
        walk(25.,-4.)
        actions+=hold(24)
        mirror(1,1.6)
        return actions
    walk(27.,-3.5)
    actions+=hold(24)
    if case=="chime":
        return actions
    mirror(1,1.6)
    if case=="last":
        return actions
    walk(35.,-3.5)
    return actions+hold(42)


def play(engine,pkg,tmp,case):
    project=json.loads((pkg/"project.json").read_bytes())
    journey=json.loads((pkg/"assets/journey.json").read_bytes())
    project["startup_scene_id"]=journey["lake"]
    manifest=Path(tmp)/"project.json"
    manifest.write_text(json.dumps(project))
    trace=Path(tmp)/"input.json"
    trace.write_text(json.dumps(dict(schema_version=5,actions=[dict(type="command",command=dict(type="start_play"))]+route(case))))
    proc=subprocess.run([engine,"--project",manifest,"--asset-root",pkg/"assets","--replay",trace,"--budget-ms","150000"],capture_output=True,timeout=180)
    if proc.returncode:
        raise RuntimeError(proc.stderr[-900:])
    report=json.loads(proc.stdout)
    v=report["gameplay_values"]
    print(case,report["camera_runtime"]["pose"],{k:n for k,n in v.items() if k.startswith(("lake.","player.","specula","chapter.")) and n},flush=True)
    if case in ("solve","dodge","precise") and "city" in journey:
        assert report["play_scene_id"] == journey["city"]
        assert v["city.active"] == 1 and not v.get("lake.active")
        assert v["lake.solved"] == v["specula_unlocked"] == 1
        return v
    assert report['play_scene_id']==project['startup_scene_id']
    assert v['lake.active']==1
    for k,n in CASES[case].items():
        assert v.get(k,0)==n, (case,k,v.get(k,0),n)
    if case == "intro":
        assert 0 < v["lake.intro"] < INTRO
        assert 0.7 <= report["camera_runtime"]["pose"]["position"][0] < 0.8
    if case in ("flank", "interrupt"):
        assert 0 < v["lake.stun"] <= 78 and v["lake.bolt"] == 0
    if case == "flank":
        assert v["lake.right"] >= 6500 and not v.get("lake.h1")
    if case == "shatter":
        assert 0 < v["lake.shards"] <= 66
    if case in ('return','pair'):
        assert v['player.mana']<100 and v['player.hp']==100
    if case in ('reset','fall'):
        assert report['camera_runtime']['pose']['position'][0]<-6
    return v


FINISH={'chapter.end':1,'lake.bells':3,'lake.echo':0,'lake.solved':1,'player.hp':100}
CATCH={'lake.bells':1,'lake.echo':1,'lake.bolt':2,'player.hp':100,'player.mana':90}
CASES={
    'shore':{'lake.offer':1,'specula_unlocked':0},
    'handoff':{'lake.offer':0,'specula_unlocked':1,'lake.flash':15,'lake.bells':0},
    'level':{'lake.offer':0,'specula_unlocked':1,'lake.flash':15,'lake.bells':0},
    'float':{'lake.float':1},
    'attack':{'lake.bells':0,'lake.aim':1},
    'fall':{'specula_unlocked':1,'lake.bells':0,'player.hp':100},
    'first':{'lake.bells':1,'lake.echo':1,'player.mana':100,'lake.witnessed':0},
    'intro':{'lake.bells':1,'lake.witnessed':1,'lake.wind':0,'lake.bolt':0,'lake.guard':0,
             'stream.active':0,'lake.mirror':0,'player.hp':100,'player.mana':100},
    'skip':{'lake.witnessed':1,'lake.intro':0,'lake.sender':1,'lake.wind':72,'lake.bolt':0},
    'hold-through':{**CATCH,'lake.mirror':1,'lake.guard':0},
    'raise-after':{**CATCH,'lake.mirror':1,'lake.guard':0},
    'shatter':{'lake.witnessed':1,'lake.echo':0,'lake.broken':1,'player.hp':100},
    'reset':{'lake.bells':0,'lake.echo':0,'specula_unlocked':1},
    'hurt':{'player.hp':85},
    'slip':{'player.hp':100,'player.mana':100,'lake.echo':1,'lake.bolt':1},
    'stagger':{'player.hp':100,'player.mana':95,'lake.echo':1,'lake.h0':5,
               'lake.bolt':0,'lake.wind':0,'lake.cooldown':38},
    'catch':{**CATCH,'lake.guard':-24},
    'held':{**CATCH,'lake.guard':0},
    'tap':{**CATCH,'lake.guard':-23,'lake.mirror':0},
    'focus':{**CATCH,'lake.guard':-24,'stream.active':0,'forest.defend':0},
    'return':{'lake.echo':0,'lake.bells':1},
    'blocked':{'lake.bells':1,'lake.aim':2},
    'south':{'lake.bells':2,'lake.echo':6,'player.hp':100},
    'second':{'lake.bells':2,'lake.echo':6},
    'pair':{'lake.bells':2,'lake.echo':0},
    'flank':{'lake.bells':2,'lake.echo':6,'player.hp':100,'player.mana':100},
    'interrupt':{'lake.bells':2,'lake.echo':6,'lake.h1':3,'lake.wind':0,'player.hp':100},
    'punish':{'lake.bells':2,'lake.echo':4,'lake.broken':2,'player.hp':100},
    'chime':{'lake.bells':2,'lake.chime':1,'lake.bolt':0,'player.hp':100},
    'seam':{'lake.bells':3,'lake.solved':1,'lake.chime':0,'lake.echo':0,'player.hp':100},
    'last':{'lake.bells':3,'lake.solved':1,'lake.chime':0,'lake.echo':0,'lake.flash':18},
    'solve':FINISH,
    'precise':FINISH,
    'dodge':FINISH,
}


if __name__=="__main__":
    check_models(Path(sys.argv[2]))
    with tempfile.TemporaryDirectory() as tmp:
        for name in sys.argv[3:] or CASES:
            play(sys.argv[1],Path(sys.argv[2]),tmp,name)

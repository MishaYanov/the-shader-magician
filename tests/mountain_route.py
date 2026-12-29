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


def sprint_step(x, z):
    """Match motor.rs mountain_pace while following the original waypoints."""
    quarry = min(-4-x, max(z-28, min(-21-x, z-22)))
    mine = min(x-4, max(z-16, x-13), 28-z, z-7)
    bypass = min(x+15, 4-z, z+14)
    t = min(1., max(0., quarry, mine, bypass) / 4.)
    return .08 * (1. + .34*t*t*(3.-2.*t))


def route(case, *, stop_at_bridge=False):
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
            remaining = math.hypot(a-x, b-z)
            n = 0
            while remaining >= .5 * (step := sprint_step(x, z)):
                x += step * math.sin(yaw)
                z -= step * math.cos(yaw)
                remaining -= step
                n += 1
            actions.extend(hold(n, "KeyW", "ShiftLeft") + hold(18, "ShiftLeft"))
        actions.extend(hold(4))

    def cast(a, b, up, preview=False):
        aim(math.atan2(a-x, z-b), -math.atan2(1.64, math.hypot(a-x,b-z)))
        actions.extend(hold(8))
        if not preview:
            actions.extend(hold(2, "MouseLeft" if up else "MouseRight"))
            if case == "guardian" and a == 11.15:
                # Follow the final stroke up to the summit while the stone seats.
                aim(math.pi/2 + .045, .088)
            actions.extend(hold(23))

    walk((-3.1,52.3),(-3.77,48.4),(-1.95,44.55),(-.81,42.92),(5.5,42.9))
    actions += hold(2, "KeyF") + hold(6)
    if case=="pickup":
        return actions
    walk((-.8,42.9),(-2.6,40.52),(-7.55,38.81),(-17.05,37.6),(-22.44,36.19),
         (-25.81,33.96),(-27.17,30.92),(-26.5,27.01),(-23.28,24.39),(-20.66,23.87),(-15.6,23.8))
    if case in ("overrun","overshoot"):
        # Keep sprinting past the prompt instead of braking at the test waypoint.
        actions = actions[:-4] + hold(48 if case=="overrun" else 105,"KeyW","ShiftLeft")
        actions += hold(40) + hold(2,"MouseLeft") + hold(30)
        return actions
    if case in ("jump_down","rescue","bank_face","bank_book"):
        actions = actions[:-4]+hold(12,"KeyW","ShiftLeft")+hold(40,"KeyW","ShiftLeft","Space")+hold(30)
        if case in ("bank_face","bank_book"):
            aim(-math.pi/2, -.36)
            actions += hold(65,"KeyW")+hold(20)
            if case == "bank_book":
                actions += hold(2,"KeyQ")+hold(55)
        if case=="rescue":
            actions += hold(2,"KeyF")+hold(12)+hold(2,"MouseLeft")+hold(24)
        return actions
    if case in ("sprint_hold","sprint_release"):
        actions += hold(5,"ShiftLeft","MouseLeft")+hold(25,"MouseLeft")
        if case=="sprint_release":
            actions += hold(2)+hold(2,"MouseLeft")+hold(23)
        return actions
    if case in ("diagonal","diagonal_edge"):
        # Straight down the trail, then a separate run into its north shoulder.
        aim(-3*math.pi/4 if case=="diagonal" else -math.pi/2, 0.)
        return actions+hold(134,"KeyW","KeyD")+hold(4)
    if case=="book":
        return actions+hold(2,"KeyQ")+hold(50)+hold(3,"KeyD","MouseLeft")+hold(60)+hold(3,"KeyA","MouseRight")+hold(60)
    if case=="surface":
        aim(math.pi/2, -math.atan2(1.64+1.4, -7.7-x))
        return actions+hold(12)+hold(2,"MouseLeft")+hold(25)
    if case in ("keyboard","buttons"):
        aim(0., .1)
        actions+=hold(10)+hold(3,"KeyD")+hold(2,"MouseLeft")+hold(24)
    else:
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
    if case in ("quick_select", "buffered"):
        delay = 3 if case == "buffered" else 18
        aim(0., .1)
        return (actions+hold(10)+hold(2,"KeyD")+hold(2,"MouseLeft")+hold(4)
                +hold(2,"KeyA")+hold(delay)+hold(2,"MouseRight")+hold(30))
    if case in ("keyboard","buttons"):
        # From the east bank, raise the far three then lower the near three.
        aim(0., .1)
        actions+=hold(10)+hold(3,"KeyD")+hold(3)
        actions+=hold(2,"MouseLeft")+hold(24)+hold(3,"KeyA")
        actions+=hold(26,"MouseRight")
        if case=="keyboard":
            return actions
        actions+=hold(3)
    else:
        cast(-2.15,10.,True)
        cast(1.65,10.,False)
    if case=="mine":
        return actions
    walk((-19.2,10.))
    if case in ("cliff","dodge","goat","armor","death","push","lethal","escape","repeat","corpse","warning"):
        # Wait on the safe side of the fork until the goat is patrolling
        # the approach. Faster switchbacks reach this point 191 ticks sooner.
        # Keep the same approach phase for the hit, dodge and cast comparisons.
        elapsed = sum(a.get("count", 0) for a in actions)
        if elapsed < 2581:
            actions += hold(2581 - elapsed)
        walk((-24.63,9.3),(-31.48,6.51),(-35.22,3.7))
        if case in ("push","lethal","corpse"):
            walk((-36.1,2.7))
            aim(math.atan2(-38.35-x,z+1.3), .09)
            if case=="push":
                return actions+hold(8)+hold(2,"MouseLeft")+hold(5)
            actions += hold(2,"KeyZ")+hold(12)+hold(360,"MouseLeft")
            if case=="lethal":
                return actions
            actions += hold(2,"KeyX")+hold(15)
        walk((-37.3,.9))
        if case=="armor":
            return actions+hold(115,"MouseRight")
        if case=="dodge":
            return actions+hold(17)+hold(27,"ShiftLeft","KeyA")+hold(40)
        if case=="warning":
            return actions+hold(20)
        if case=="escape":
            walk((-35.22,3.7),(-31.48,6.51),(-24.63,9.3),(-19.2,10.))
            return actions+hold(420)
        if case=="repeat":
            return actions+hold(350)
        if case in ("goat","death"):
            return actions+hold(940 if case=="death" else 115)
        walk((-38.48,-3.36),(-37.,-7.3),(-33.81,-10.66),(-30,-12.46),(-25.55,-12.7),(-20.47,-11.37))
    else:
        walk((-18.2,6.2),(-15.7,3.3),(-11.8,1.4),(-6.6,.3),(-2.4,-1.2),(-.2,-3.4),
             (.1,-5.8),(-1.5,-7.9),(-5.,-9.4),(-14.8,-10.4),(-19.1,-10.8))
    if case == "overlook":
        # Frame the crest between the south landing's reset stone and
        # the right-hand lamp on the stair overlooking the last crossing.
        walk((-17.4,-14.34))
        aim(.29, -.57)
        return actions + hold(20)
    walk((-22.79,-15.16),(-24.07,-18.74),(-22.87,-21.65),(-20.78,-23.2))
    if case == "column_face":
        # Jump down to the first recessed stone, then walk into the
        # second stone's high west face looking down past the next trios.
        aim(math.pi/2, -.36)
        return (actions + hold(20,"KeyW","ShiftLeft")
                + hold(45,"KeyW","ShiftLeft","Space") + hold(74,"KeyW") + hold(20))
    casts = [(-10.85,True),(-5.35,False),(5.65,True),(11.15,False)]
    if case.startswith("order"):
        casts = list(itertools.permutations(casts))[int(case[5:])]
    if case=="buttons":
        # Select every trio from the bank without aiming at a column.
        aim(0., .1)
        actions+=hold(10)
        for shifts,button in [(0,"MouseLeft"),(1,"MouseRight"),(2,"MouseLeft"),(1,"MouseRight")]:
            for _ in range(shifts):
                actions+=hold(3,"KeyD")+hold(3)
            actions+=hold(2,button)+hold(23)
    else:
        for a,up in casts:
            cast(a,-23.2,up)
    if case == "guardian":
        return actions + hold(80)
    if stop_at_bridge or case=="bridge" or case.startswith("order"):
        return actions
    walk((21.1,-23.2),(25.49,-24.37),(26.96,-25.63),(28.4,-29.55),(28.4,-33.2))
    return actions


def check_remains(state, values, restored):
    assert values["goat.dead"] == 1 and values["goat.hp"] == 0
    assert not values.get("goat.ai.mode") and values["goat.ai.enabled"] == -1
    assert bool(values.get("mountain.solved")) == restored
    entities = {e["key"]: e for e in json.loads(state.read_bytes())["entities"]}

    def mesh(key, visible):
        entity = entities[key]
        renderer = next(c for c in entity["components"] if c["id"] == "mesh")
        assert renderer.get("enabled", True) == visible, key
        return entity["transform"]["position"]

    # The hidden animal retains its last position. The save and both
    # remains use millimetres, even after the wounded goat backs away.
    x, _, z = mesh("mountain-goat", False)
    fx, fy, fz = mesh("mountain-fallen", True)
    bx, by, bz = mesh("mountain-blood", restored)
    site = values["goat.x"], values["goat.z"]
    sx, sz = (n / 1000 for n in site)
    assert abs(x - sx) <= .00101 and abs(z - sz) <= .00101, (x, z, site)
    assert math.dist((fx, fz), (sx, sz)) < .001
    assert math.dist((bx, bz), (sx, sz)) < .001
    assert abs(fy - by - .36) < .002
    # On this approach the animal dies on the fixed ramp, south of the
    # quarry rocks. Check the hoof clearance corridor from goat_clear.
    assert .56 < z <= 2.2 and abs(x + 38 - .65*z) <= 1.4, (x, z)
    return site


def play(engine, pkg, tmp, case):
    assets = pkg/"assets"
    config = json.loads((assets/"journey.json").read_bytes())
    data = json.loads((pkg/"project.json").read_bytes())
    data["startup_scene_id"] = config["mountains"]
    local = Path(tmp)/"project.json"
    local.write_text(json.dumps(data))
    replay = Path(tmp)/"route.json"
    state = Path(tmp)/"scene.json"

    def run(actions, capture=False):
        actions = [dict(type="command",command=dict(type="start_play"))] + actions
        replay.write_text(json.dumps(dict(schema_version=5, actions=actions)))
        command = [engine, "--project", local, "--asset-root", assets,
                   "--replay", replay, "--budget-ms", "180000"]
        if capture:
            command.extend(["--state-output", state])
        proc = subprocess.run(command, capture_output=True, timeout=210,
                              env=dict(os.environ, TEMP=tmp, TMP=tmp))
        if proc.returncode:
            raise RuntimeError((proc.stderr[-950:], proc.stdout[:280]))
        return json.loads(proc.stdout)

    if case == "corpse":
        # Once the Chapel loads the mountain actors cannot be inspected.
        bridge = run(route(case, stop_at_bridge=True), capture=True)
        assert bridge["play_scene_id"] == config["mountains"]
        site = check_remains(state, bridge["gameplay_values"], restored=True)
    report = run(route(case), capture=case == "lethal")
    values = report["gameplay_values"]
    x,y,z = report["camera_runtime"]["pose"]["position"]
    print(case,(x,y,z),{k:v for k,v in values.items() if v and k.startswith(
          ("mountain","terra","hud","player","goat"))},flush=True)
    crossing = "chapel" in config and case in ("solve","buttons","cliff","corpse")
    assert report["play_scene_id"] == config["chapel" if crossing else "mountains"]
    if case == "lethal":
        check_remains(state, values, restored=False)
    if case == "corpse":
        assert (values["goat.x"], values["goat.z"]) == site
    if crossing:
        assert values["chapel.visited"] == 1 and values["mountain.solved"] == 1
        assert not values.get("mountain.active")
        assert bool(values.get("goat.dead")) == (case == "corpse")
        return
    if case=="death":
        assert values["goat.hp"]==50 and not values.get("goat.dead")
        assert z>54 and values["player.hp"]==100
        return
    assert values["terra_unlocked"]==1
    if case in ("surface","keyboard","mine","solve"):
        assert not any(values.get("mountain."+key) for key in ("preview","ghost","manual","invalid"))
    if case=="surface":
        assert values["mountain.near"]==1 and values["mountain.heights"]==0b010101
    if case=="jump_down":
        assert y < 5 and values.get("hud.interact")==5
    if case in ("bank_face","bank_book"):
        # Press all the way back into the high west landing from a
        # recessed column. Keep camera sway clear of the face at -13.85.
        assert -13.56 < x < -13.36 and abs(y-4.84) < .06
        assert abs(z-23.8) < .25 and not values.get("mountain.solved")
        if case == "bank_book":
            assert values["fps.pose"] == 8
        else:
            assert values["hud.interact"] == 5
    if case == "column_face":
        assert -14.06 < x < -13.87 and abs(y-12.31) < .06
        assert abs(z+23.2) < .25 and not values.get("mountain.solved")
        assert values.get("hud.interact") == 5
    if case == "overlook":
        assert abs(x+17.4) < .25 and abs(z+14.34) < .25 and abs(y-12.77) < .06
        assert not values.get("mountain.solved")
    if case in ("overrun","overshoot","sprint_release","quarry","rescue"):
        assert values.get("mountain.heights")==21 and not values.get("mountain.standing")
        assert values["player.mana"]==100 and values["player.hp"]==100
    if case in ("sprint_hold","book","reset","fall"):
        assert not values.get("mountain.heights") and not values.get("mountain.moving")
        assert values["mountain.near"]==1
    if case=="book":
        assert values["fps.pose"]==8 and not values.get("fps.page")
    if case in ("keyboard","quick_select","buffered"):
        assert not values.get("terra.queue")
        assert not values.get("forest.defend") and not values.get("ward.age")
        assert abs(x-9.25)<.2 and abs(z-10.)<.2
        assert values["mountain.near"]==2 and values["mountain.reverse"]==1
        assert values["mountain.heights"]==0b01010101 and values["player.mana"]==100
    if case=="diagonal_edge":
        assert x < -19. and z < 22.5 and not values.get("mountain.manual")
    if case=="diagonal":
        assert x < -21. and not values.get("mountain.near") and not values.get("mountain.manual")
    if case=="preview":
        assert values["mountain.preview"]==1
    if case=="invalid":
        assert values.get("mountain.moving",0)==0 and values.get("mountain.heights",0)==0 and values["mountain.preview"]==1
    if case=="fall":
        assert x<-13 and values["player.hp"]==100
    if case=="push":
        assert values["player.mana"]==80 and values["goat.hp"]==50
        assert values["goat.ai.mode"]==9 and values["goat.ai.timer"]>0
        assert values["player.hp"]==100 and values["goat.z"] < -700
    if case=="escape":
        assert values.get("goat.ai.mode", 0) in (0,1)
        assert not values.get("goat.ai.aggro") and not values.get("goat.ai.contacts")
        # A returning goat rejoins the wider circuit on the quarry deck.
        assert -38651 <= values["goat.x"] <= -37249
        assert -2851 <= values["goat.z"] <= 151
    if case=="repeat":
        assert values["player.hp"]==50
    if case=="corpse":
        assert values["mountain.solved"]==1 and values["mountain.exit"]==1
    if case=="warning":
        assert values["goat.ai.mode"]==4 and values["player.hp"]==100
        assert values["goat.ai.contacts"]==3
    if case=="dodge":
        assert values["player.hp"]==100 and values["goat.ai.mode"]==6 and not values.get("goat.hit")
    if case=="goat":
        assert values["goat.ai.mode"]==6 and values["goat.hit"]==1
        assert values["player.hp"]==75
    if case=="armor":
        assert values["player.hp"]==90 and values["player.mana"]==85
    if case.startswith("order"):
        assert values.get("mountain.solved")==1 and values["player.mana"]==100
    if case in ("bridge", "guardian"):
        assert not values.get("mountain.moving")
        if case == "bridge":
            assert 60 <= values["mountain.wake"] <= 72
        else:
            assert not values.get("mountain.wake")
    if case in ("solve","bridge","cliff","buttons","guardian"):
        assert values.get("mountain.solved")==1
        assert not values.get("goat.ai.mode") and not values.get("goat.dead")
        if case not in ("bridge", "guardian"):
            assert values.get("mountain.exit")==1
        assert values["goat.ai.enabled"]==-1 and values["goat.hp"]==50
        # Running cleanly through the cliff route beats the locked headbutt.
        assert values["player.hp"]==100 and values["player.mana"]==100


if __name__=="__main__":
    names = sys.argv[4:] or [
        "overrun", "overshoot", "jump_down", "rescue", "bank_face", "bank_book", "sprint_hold", "sprint_release",
        "quick_select", "buffered", "diagonal", "diagonal_edge", "keyboard", "book", "invalid", "reset", "fall", "column_face", "buttons", "solve", "cliff", "bridge", "guardian",
    ]
    if names == ["orders"]:
        names = [f"order{i}" for i in range(24)]
    for name in names:
        with tempfile.TemporaryDirectory(dir=sys.argv[3]) as folder:
            play(sys.argv[1],Path(sys.argv[2]),folder,name)

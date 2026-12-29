"""Headless Valley combat checks. Pass engine, project.json, scratch and optional case names."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from chroma import solution
from sanctuary import valley_project, hold, routes, turn


def tracks():
    yellow = routes()["pickup"] + turn(.718) + hold(8) + hold(7, "MouseLeft")
    puzzle = solution([])
    # The last sample turns back south toward the red bucket. Stop just before it.
    split = max(i for i, a in enumerate(puzzle) if a.get("yaw_delta", 0) > 2.9)
    garden = yellow + puzzle[:split]
    finish = puzzle[split:] + hold(350)
    # Stop at the west edge of the patrol, crouch, then shoot east.
    # The old sprint to the red bucket already triggered a rush before firing.
    apron = garden[:-8]
    aim = apron + hold(32, "KeyD", "ShiftLeft") + hold(15, "KeyC") + turn(1.57) + hold(9, "KeyC")
    resume_route = turn(-1.57) + hold(48, "KeyD", "ShiftLeft") + garden[-6:] + finish
    def stream(ticks):
        return hold(ticks, "MouseLeft", "KeyC")

    lethal = aim + stream(180)
    return {
        "alert_hit": aim + stream(6) + hold(14, "KeyC"),
        # Retreat out of the windup, leave both spheres and wait for the return.
        "escape": aim + stream(6) + hold(125, "ShiftLeft", "KeyS") + hold(260),
        "retaliate": aim + stream(6) + hold(96, "KeyC"),
        "pursuit": aim + stream(6) + hold(320, "KeyC"),
        "first": aim + stream(60),
        "second": aim + stream(120),
        "kill": lethal + hold(65),
        "held": aim + stream(90),
        "release": aim + stream(60) + hold(20, "KeyC"),
        "resume": aim + stream(60) + hold(20, "KeyC") + stream(60),
        "stealth": apron + hold(300, "KeyC"),
        "charge": garden + hold(390),
        "death": garden + hold(3300),
        # Sample red promptly and leave the locked line. Waiting in the open
        # for the first rush leaves time for a second on the way out.
        "peace": garden + finish[:1] + finish[5:],
        "linger": garden + hold(290) + finish,
        "spare": aim + stream(60) + hold(20) + resume_route,
        "body": lethal + hold(20) + resume_route,
    }


def check(name, report, entities):
    def position(key):
        return entities[key]["transform"]["position"]

    def height(key):
        return position(key)[1]

    v = report["gameplay_values"]
    solved = name in ("linger", "peace", "spare", "body")
    killed = name in ("kill", "body")
    damage = {"first": 10, "second": 20, "kill": 30, "held": 15,
              "release": 10, "resume": 20}.get(name, 0)
    active = name in ("first", "second", "held", "resume")
    print(name, {k: val for k, val in v.items() if k.startswith(("deer.", "player.", "garden."))},
          flush=True)
    assert bool(v.get("valley_solved")) == solved, v
    assert bool(v.get("deer.dead")) == killed, v
    assert bool(v.get("chroma_unlocked")) == (name != "death"), v
    # The distant crouch is safe. A shot breaks stealth. Only one hit per rush.
    if solved or killed:
        assert v["deer.ai.enabled"] == -1 and not v.get("deer.ai.sense"), v
    if name in ("alert_hit", "retaliate", "pursuit", "stealth"):
        assert v["deer.ai.contacts"] == v["deer.ai.sense"] == 3, v
    if name == "escape":
        x, _, z = position("1157fcff-355f-5dc2-98d9-b43c23e7b758")
        assert v["deer.hp"] == 29 and v["player.hp"] == 100, v
        assert not any(v.get(k) for k in ("deer.ai.contacts", "deer.ai.sense", "deer.provoked")), v
        assert 2.85 <= x <= 7.03 and -5.66 <= z <= -1.64, (x, z)
        assert v["deer.ai.mode"] in (0, 1, 8), v
        return v
    if name == "pursuit":
        assert v["deer.hp"] == 29 and v["deer.provoked"] == 1, v
        assert v["player.hp"] == 70 and v["motor.stance"] > 900, v
        return v
    expected_hp = {"alert_hit": 100, "first": 100, "stealth": 100, "death": 100, "peace": 100,
                   "charge": 70, "linger": 70, "spare": 70}
    assert v["player.hp"] == expected_hp.get(name, 85), v
    if name in ("alert_hit", "retaliate"):
        assert v["deer.hp"] == 29 and v["motor.stance"] > 900, v
        if name == "alert_hit":
            assert v["garden.pose"] == 3 and v["garden.wait"] > 0, v
        else:
            assert v["deer.struck"] == 1 and v["garden.pose"] == 0, v
        return v
    if name == "death":
        x, _, z = report["camera_runtime"]["pose"]["position"]
        assert abs(x - .57) < .1 and abs(z - 68.93) < .1, (x, z)
        assert not v.get("chroma.sample") and v["player.mana"] == 100, v
        assert v["chroma.swatches"] == 3, "Losing Chroma should keep yellow and blue discoveries"
    if killed:
        assert v["garden.pose"] == 6 and -5651 <= v["deer.z"] <= -1649, v
    mist = height("6fc8e29f-6896-5c7d-a58f-d5f5bc938440")
    shards = height("0613f75d-7ce8-50e6-87d2-15242b159887")
    thin = height("cloud-thin")
    trace = height("cloud-trace")
    if solved or damage >= 20:
        assert height("cloud-coil") < -100 and height("cloud-wake") < -100
    elif damage == 10:
        assert height("cloud-coil") > 0 and height("cloud-wake") < -100
    blood = position("deer-blood")
    deer = entities["1157fcff-355f-5dc2-98d9-b43c23e7b758"]
    mesh = next(c for c in deer["components"] if c["id"] == "mesh")
    assert mesh.get("enabled", True) == (name != "kill"), (name, mesh)
    if damage or killed:
        assert mist < -100 and shards < -100, (mist, shards)
    if name == "body":
        assert abs(blood[1] - .012) < .001 and trace < -100, (blood, trace)
        assert abs(blood[2] - .09 - v["deer.z"] / 1000) < .01, blood
        assert abs(deer["transform"]["position"][2] + .09 - blood[2]) < .01, deer
    else:
        assert blood[1] < -100, blood
    if 10 <= damage < 20:
        assert thin > 0 and trace < -100, (thin, trace)
    elif damage == 20:
        assert thin < -100 and trace > 0, (thin, trace)
    elif damage == 30:
        assert thin < -100 and -1.5 < trace < 0, (thin, trace)
    elif not solved:
        assert mist > 0 and shards > 0 and thin < -100 and trace < -100, (mist, shards, thin, trace)
    if solved:
        if killed:
            assert v["garden.pose"] == 6 and not v.get("garden.departure"), v
        else:
            assert v["garden.pose"] in (1, 2, 5) and v["garden.departure"] > 0, v
    else:
        assert v["deer.hp"] == 30 - damage, v
        assert v["player.mana"] == 100 - damage, v
    assert bool(v.get("stream.active")) == active, v
    if active:
        assert v.get("stream.hit") == 1, v
        assert any(a["state"] == "channel" for a in report["native_components"]["animators"])
    return v


def main(engine, project, scratch, *cases):
    runs = tracks()
    results = {}
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        launch = valley_project(project, folder)
        replay = Path(folder) / "combat.json"
        for name in cases or runs:
            state = Path(folder) / f"{name}.json"
            actions = [dict(type="command", command=dict(type="start_play"))] + runs[name]
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            report = json.loads(subprocess.check_output([
                engine, *launch, "--replay", replay, "--budget-ms", "120000",
                "--state-output", state]))
            entities = {e["key"]: e for e in json.loads(state.read_bytes())["entities"]}
            results[name] = check(name, report, entities)
    if "kill" in results and "body" in results:
        assert results["kill"]["deer.z"] == results["body"]["deer.z"]


if __name__ == "__main__":
    main(*sys.argv[1:])

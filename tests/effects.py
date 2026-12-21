"""Replay against the exported player package and inspect the animated scene."""
from pathlib import Path
import sys, json, subprocess, tempfile
from sanctuary import valley_project, routes, hold, turn
from chroma import solution

def main(engine, project, scratch, *cases):
    paths = routes()
    pickup = paths["pickup"]
    shot = pickup + turn(.718) + hold(8) + hold(7, "MouseLeft")
    carried = shot + hold(66)
    puzzle = solution([])
    garden = shot + puzzle[:max(i for i, a in enumerate(puzzle) if a.get("yaw_delta", 0) > 2.9)]
    away = carried + turn(-1.95) + hold(12)
    stream = away + hold(60, "MouseLeft")
    tracks = {
        "start": paths["start"],
        "bench": paths["bench"],
        "pickup": pickup,
        "stream": stream,
        "release": stream + hold(15),
        "sprint": away + hold(30, "ShiftLeft", "MouseLeft"),
        "empty": away + hold(610, "MouseLeft"),
        "garden": garden,
        "stealth": garden + hold(240, "KeyC"),
        "warn": garden + hold(36),
        "rush": garden + hold(73),
        "splash": shot + hold(12),
        "carry": carried,
        "miss": carried + turn(-1.95) + hold(12) + hold(2, "MouseLeft") + hold(50),
        "solve": solution(shot) + hold(350),
    }
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        launch = valley_project(project, folder)
        replay = Path(folder) / "effects.json"
        for name in cases or tracks:
            state = Path(folder) / (name + ".json")
            actions = [dict(type="command", command=dict(type="start_play"))] + tracks[name]
            replay.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            report = json.loads(subprocess.check_output([
                engine, *launch, "--replay", replay, "--budget-ms", "120000",
                "--state-output", state]))
            values = report["gameplay_values"]
            ents = {e['key']:e for e in json.loads(state.read_bytes())["entities"]}
            def pos(k): return ents[k]["transform"]["position"]
            tail = [pos(f"paint-tail-{i}") for i in range(5)]
            drops = [pos(f"chroma-glint-{i}") for i in range(4)]
            z = pos("1157fcff-355f-5dc2-98d9-b43c23e7b758")[2]
            hands = pos("2803b04b-7407-583a-b9eb-a1a3983672e6")
            prompt = pos("interact-prompt")
            print(name, "mana", values.get("player.mana"), "prompt", prompt,
                  "active", values.get("stream.active"), "deer", z, flush=True)
            if name == "bench":
                assert 1.35 < prompt[1] < 3.5 and abs(prompt[0]) < 1 and abs(prompt[2]-3.6) < .8
            else:
                assert prompt[1] < -100, prompt
            if name in ("start", "bench", "pickup"):
                assert bool(values.get("chroma_unlocked")) == (name == "pickup")
            elif name in ("stream", "release", "sprint", "empty"):
                assert bool(values.get("stream.active")) == (name == "stream"), values
                assert (pos("paint-stream")[2] < 1.) == (name == "stream")
                assert not values.get("stream.hit"), values
                assert values["player.mana"] == {"stream":90, "release":90, "sprint":100, "empty":0}[name]
                assert values["chroma.sample"] == 1
                assert values["deer.hp"] == 30
                if name == "stream":
                    assert any(a["state"] == "channel" for a in report["native_components"]["animators"])
            elif name in ("garden", "stealth", "warn", "rush"):
                # Investigate, patrol, telegraph, then commit the rush.
                state = {"garden": 2, "stealth": 1, "warn": 4, "rush": 5}
                poses = {"garden": (0, 1, 2), "stealth": (1, 2), "warn": (3,), "rush": (4,)}
                assert values["deer.ai.mode"] == state[name]
                assert values.get("garden.pose", 0) in poses[name]
                assert -5.66 <= z <= -1.64
            elif name == "splash":
                assert all(1.39 < p[1] < 2 for p in drops)
                assert abs(hands[1] + .024) > .001
                assert any(p[2] < -.9 for p in tail)
            elif name == "solve":
                assert values["valley_solved"] and values["garden.pose"] in (1, 2, 5)
                assert values["garden.departure"] > 0
                assert all(p[2]>0 for p in tail)
            else:
                assert all(p[1]<-100 for p in drops)
                assert values["chroma.sample"] == 1 and all(p[2]<0 for p in tail)
                assert abs(z+3.42)>.01

if __name__ == "__main__":
    main(*sys.argv[1:])

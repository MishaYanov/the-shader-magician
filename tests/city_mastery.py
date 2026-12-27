"""Run all City spell pairs against a staged game with ordinary inputs.

python -B tests/city_mastery.py <engine-headless> <game-folder> <scratch>
"""
import itertools
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from city_replay import paired, route


def main(engine, package, scratch):
    package = Path(package).resolve()
    assets = package / "assets"
    manifest = json.loads((package / "project.json").read_bytes())
    manifest["startup_scene_id"] = json.loads((assets / "journey.json").read_bytes())["city"]
    with tempfile.TemporaryDirectory(dir=scratch) as folder:
        path = Path(folder)
        config = path / "project.json"
        config.write_text(json.dumps(manifest), encoding="utf8")
        trace = path / "route.json"

        def play(name, inputs, expected, *, state=None):
            actions = [dict(type="command", command=dict(type="start_play"))] + inputs
            trace.write_text(json.dumps(dict(schema_version=5, actions=actions)), encoding="utf8")
            cmd = [engine, "--project", config, "--asset-root", assets,
                   "--replay", trace, "--budget-ms", "150000"]
            if state is not None:
                cmd.extend(["--state-output", state])
            p = subprocess.run(cmd, capture_output=True, timeout=180,
                               env=dict(os.environ, TEMP=folder, TMP=folder, ENGINE_LOG_DIR=folder))
            if p.returncode:
                raise RuntimeError((name, p.stderr[-1000:], p.stdout[:250]))
            report = json.loads(p.stdout)
            assert report["play_scene_id"] == manifest["startup_scene_id"]
            v = report["gameplay_values"]
            assert not v.get("city.deaths"), name
            for key, target in expected.items():
                assert v.get(key, 0) == target, (name, key, target, v.get(key))
            print(name, "ok", flush=True)

        # A single mana point regenerates between release and impact in these traces.
        attacks = {
            "chroma": {"city.hit1": 1, "city.cast": 4, "city.bull": 1, "player.mana": 96},
            "terra": {"city.cover": 2, "city.cast": 13},
            "ignis": {"city.hit1": 1, "city.echo": 2, "city.cast": 48,
                      "city.bull": 1, "player.mana": 76},
        }
        defenses = {"textura": 1, "lumina": 2, "specula": 3}
        blocked = {"city.cast": 0, "city.flight": 0, "city.hit1": 0, "city.echo": 0,
                   "city.cover": 0, "city.bull": 0, "player.mana": 100}
        for attack, defense in itertools.product(attacks, defenses):
            expected = dict(blocked)
            if defense == "textura":
                expected.update(attacks[attack])
            expected.update({
                "ignis.equipped": int(attack == "ignis"),
                "mountain.attack": int(attack == "terra"),
                "city.defense": defenses[defense],
                "city.ward": int(defense == "specula"),
                "player.hp": 100,
                "city.burn": 1,
            })
            state = path / f"{attack}-{defense}.json"
            play(f"{attack}/{defense}", paired(attack, defense), expected, state=state)
            # Both eastern grates are in reveal range. North is warning,
            # south is cooling, and the remote western grate is burning.
            entities = {e["key"]: e for e in json.loads(state.read_bytes())["entities"]}
            west, south, north = [
                entities[f"city-warning-{i}"]["transform"]["position"][1] for i in range(3)
            ]
            assert north == 0 and west < -100
            if defense == "textura":
                assert -1 < south < 0
            else:
                assert south < -100

        for case in ("sprint", "held"):
            play(case, paired("ignis", "textura", case=case), blocked | {"city.defense": -1})
        play("fresh", paired("ignis", "textura", case="fresh"),
             attacks["ignis"] | {"city.defense": 1})
        for defense in ("lumina", "specula"):
            play("release " + defense, paired("ignis", defense, case="release"),
                 blocked | {"city.defense": 0})
        play("grate cycle", route("mastery"),
             {"city.defense": 1, "city.echo": 2, "city.burn": 2, "player.hp": 100})
        play("all workshops under Textura", route("textura"),
             {"city.solved": 1, "city.burn": 0, "city.bull": 0, "city.old": 4,
              "city.new": 6, "player.mana": 100})


if __name__ == "__main__":
    main(*sys.argv[1:])

"""Verify the larger garden patrol and peaceful woodland departure."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from combat import tracks
from grove_replay import until, valley
from sanctuary import hold, routes, valley_project

DEER = "1157fcff-355f-5dc2-98d9-b43c23e7b758"


def run(engine, project, scratch):
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        folder = Path(tmp)
        launch = valley_project(project, folder)
        path = folder / "deer-route.json"
        state = folder / "state.json"

        def replay(actions):
            path.write_text(json.dumps({
                "schema_version": 5,
                "actions": [{"type": "command", "command": {"type": "start_play"}}] + actions,
            }), encoding="utf8")
            state.unlink(missing_ok=True)
            report = json.loads(subprocess.check_output([
                engine, *launch, "--replay", path, "--budget-ms", "120000",
                "--state-output", state,
            ]))
            deer = next(entity for entity in json.loads(state.read_bytes())["entities"]
                        if entity["key"] == DEER)
            return report["gameplay_values"], deer["transform"]["position"]

        positions = []
        for ticks in (0, 120, 260, 390, 520, 650):
            v, p = replay(routes()["pickup"] + hold(ticks+1))
            assert v["player.hp"] == 100 and not v.get("deer.ai.aggro"), v
            assert 2.85 <= p[0] <= 7.03 and -5.66 <= p[2] <= -1.64, p
            positions.append(p)
            print("patrol", ticks, p, v.get("deer.ai.patrol"), flush=True)
        assert max(p[0] for p in positions) - min(p[0] for p in positions) > 2.1, positions
        assert max(p[2] for p in positions) - min(p[2] for p in positions) > 1.5, positions

        # The last flower shot returns to a north-facing view at x=0.237.
        # See the spared deer cross it while the aperture is actually open.
        sightline = []
        for ticks in (2430, 2480):
            values, p = replay(list(until(valley(), ticks)))
            assert values["valley.gate"] == 1 and not values.get("deer.dead"), values
            assert -9.35 < p[2] < -7.0 and abs(p[0]) < 1.55, p
            sightline.append(p[0])
            print("doorway", ticks, p, flush=True)
        assert sightline[0] > .237 > sightline[1], sightline

        peace = tracks()["peace"]
        for ticks in (0, 240, 800, 1000):
            values, p = replay(peace + hold(ticks+1))
            assert values["valley_solved"] == 1 and not values.get("deer.dead"), values
            assert values["deer.ai.enabled"] == -1 and not values.get("deer.ai.sense"), values
            # The prompt red sample gets clear before the committed rush.
            # The restored deer must never deal additional damage.
            assert values["player.hp"] == 100 and values["player.mana"] == 100, values
            print("departure", ticks, p, values.get("garden.departure"), flush=True)
            if ticks == 0:
                assert 1 <= values["garden.departure"] < 9
            elif ticks == 240:
                assert p[2] < -8.55, p
            else:
                assert values["garden.departure"] == 9 and values["garden.pose"] == 5
                assert abs(p[0] + .65) < .01 and abs(p[2] + 21.1) < .01, p

        # Killing still leaves the original bloody corpse at the death site.
        values, p = replay(tracks()["body"] + hold(1000))
        assert values["deer.dead"] == 1 and values["valley_solved"] == 1
        assert not values.get("garden.departure") and values["garden.pose"] == 6
        assert abs(p[0] - values["deer.x"] / 1000.) < .01
        assert abs(p[2] - values["deer.z"] / 1000.) < .01
        print("corpse", p, flush=True)


if __name__ == "__main__":
    run(*sys.argv[1:])

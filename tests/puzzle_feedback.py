"""Record each puzzle with normal inputs, then check native standalone results.

Use the same campaign_walk environment as movement_combat.py. Recording inputs
are arrays. The game consumes the resulting release.json via --replay-playtest.
"""
import argparse
import json
from pathlib import Path

import grove_replay
import mountain_route
import lake_replay
import movement_combat
from sanctuary import hold


def routes():
    yield "valley", grove_replay.valley(), {"valley_solved": 1}
    yield "forest", grove_replay.forest(), {"forest.solved": 1}
    mountain = mountain_route.route("solve", stop_at_bridge=True)
    yield "mountains", mountain + hold(72), {"mountain.solved": 1}
    for name, actions, expected in movement_combat.routes():
        if name == "city":
            actions += hold(136)  # Follow the relighting from the tower to the iron sign.
        if name == "heart":
            # Turn the final page both ways and return to the original spread.
            for key in ("KeyD", "KeyD", "KeyA", "KeyA"):
                actions += hold(3, key) + hold(84)
            expected["painting.page"] = 0
        if name in ("chapel", "caverns", "city", "heart"):
            yield name, actions, expected
    lake = lake_replay.route("precise")
    last = max(i for i, a in enumerate(lake) if "KeyW" in a.get("keys", ()))
    yield "lake", lake[:last] + hold(48), {"lake.solved": 1}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    total = 0
    for region, actions, expected in routes():
        ticks = sum(a.get("count", 0) for a in actions)
        if args.verify:
            movement_combat.verify(args.directory / region, actions, ticks, expected)
        else:
            args.directory.mkdir(parents=True, exist_ok=True)
            (args.directory / (region + ".json")).write_text(json.dumps(actions), encoding="utf8")
        total += ticks
        print(region, ticks)
    print("Total ticks", total)

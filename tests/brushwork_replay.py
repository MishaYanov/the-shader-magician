"""Write or check the five Brushwork input replays on a clean campaign.

Use the native campaign_walk recorder and --replay-playtest as described in
movement_combat.py. The summit and fade takes start in mountains and chapel.
"""
import argparse
import json
from pathlib import Path

import cavern_route
import chapel_route
import grove_replay
import mountain_route
import movement_combat
from sanctuary import hold


def summit():
    actions = mountain_route.route("guardian")

    def look(yaw, pitch):
        actions.append(dict(type="camera_input", yaw_delta=yaw, pitch_delta=pitch,
                            log_distance_delta=0.))

    look(-.045, .009)
    actions += hold(325, "KeyW", "ShiftLeft")
    for _ in range(12):
        look(.006, .0068)
        actions += hold(10, "KeyW", "ShiftLeft")
    return actions + hold(54)


def routes():
    yield "valley", grove_replay.valley(), {"valley_solved": 1, "valley.stroke": 0}
    yield "forest", grove_replay.forest(), {"forest.solved": 1, "forest.root": 0}
    yield "summit", summit(), {"mountain.solved": 1, "mountain.wake": 0, "player.hp": 100}
    yield "fade", chapel_route.route("fade") + hold(96), {
        "chapel.rays": 6, "chapel.rod": 0, "chapel.fade": 0, "chapel.from": 15,
    }
    yield "chapel", chapel_route.route("solve"), {
        "chapel.solved": 1, "chapel.rod": 15, "chapel.rays": 1, "chapel.dawn": 0,
    }
    yield "caverns", cavern_route.route("solve"), {"caverns.solved": 1, "player.hp": 100}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    if not args.verify:
        args.directory.mkdir(exist_ok=True, parents=True)
    for region, actions, expected in routes():
        ticks = sum(a.get("count", 0) for a in actions)
        if args.verify:
            movement_combat.verify(args.directory / region, actions, ticks, expected)
        else:
            (args.directory / f"{region}.json").write_text(json.dumps(actions), encoding="utf8")
        print(region, ticks)

"""Extra standalone routes and contact checks for the three closing chapters.

Generate in the same directory as puzzle_feedback.py. For recording, use
MAGICIAN_REVIEW_REGION lake, city and mountains for gift, bellows and ram
respectively. Include the normal city and heart takes before --verify.
"""
import argparse
import json
from pathlib import Path

import city_replay
import lake_replay
import mountain_route
from movement_combat import verify
from sanctuary import hold


def routes():
    # Remain at the exit, since a per-scene recording cannot change scenes.
    lake = lake_replay.route("solve")
    last = max(i for i, action in enumerate(lake) if "KeyW" in action.get("keys", ()))
    yield "gift", lake[:last] + hold(46), {"lake.solved": 1, "lake.bells": 3}
    yield "bellows", city_replay.route("cross-bellows"), {"city.bellows": 82, "player.hp": 100}
    yield "ram", mountain_route.route("lethal"), {"goat.hp": 0, "goat.dead": 1}


def contacts(directory):
    # Each row identifies the simulation tick of contact, never the input's
    # leading edge. Duplication makes a single impact sound like two attacks.
    events = {
        "gift": [(234, "audio-ah-14562559"), (248, "audio-local-53")]
                + [(tick, "audio-local-52") for tick in (255, 262, 269, 276)],
        "bellows": [(465, "audio-ah-14662633"), (598, "audio-ah-14507004")],
        "city": [(829, "audio-dawn")],
        "heart": [(2642, "audio-local-42"), (2711, "audio-local-53"),
                  (2831, "audio-local-36"), (3662, "audio-ah-14663489"),
                  (4631, "audio-ah-14588441")],
    }
    for name, expected in events.items():
        cues = json.loads((directory / name / "cues.json").read_bytes())
        heard = [(tick, key) for tick, key, gain in cues if gain > 0]
        for contact in expected:
            assert heard.count(contact) == 1, (name, contact)
        if name == "heart":
            assert sum(k == "audio-local-22" and t < 1450 for t, k in heard) == 7
            assert [(t, k) for t, k in heard if 4361 <= t <= 4631] == [expected[-1]]
            log = (directory / name / "record.log").read_text(encoding="utf8")
            end = json.loads(next(line[4:] for line in log.splitlines() if line.startswith("End ")))
            for key, wanted in {"heart.done": 3, "heart.erased": 3, "heart.bridge": 2,
                                "time_restored": 1, "painting.page": 0}.items():
                assert end.get(key) == wanted, (key, wanted, end.get(key))
        print(name, len(expected), "contacts verified")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("directory", type=Path)
    cli.add_argument("--verify", action="store_true")
    args = cli.parse_args()
    if not args.verify:
        args.directory.mkdir(exist_ok=True, parents=True)
    for name, actions, expected in routes():
        if args.verify:
            ticks = sum(a.get("count", 0) for a in actions)
            verify(args.directory / name, actions, ticks, expected)
        else:
            (args.directory / (name + ".json")).write_text(json.dumps(actions), encoding="utf8")
    if args.verify:
        contacts(args.directory)

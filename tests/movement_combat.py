"""Create eight per-scene inputs for native campaign_walk, or check its logs.

Use one directory per region for input.json, record.log and replay.log.
Recording uses MAGICIAN_TRACE, MAGICIAN_REVIEW_REGION, MAGICIAN_REVIEW_REPLAY
and MAGICIAN_EXPORT. Run game.exe --replay-playtest with the resulting trace.
"""
import argparse
import json
from pathlib import Path

import cavern_route
import chapel_route
import city_replay
import combat
import heart_rush
import horse_ai
import lake_replay
import mountain_route
from sanctuary import hold


def routes():
    yield "valley", combat.tracks()["first"] + hold(176, "KeyC"), {
        "deer.hp": 20, "player.hp": 85,
    }
    yield "forest", horse_ai.route("armor") + hold(36, "MouseLeft") + hold(34), {
        "horse.hp": 34, "player.hp": 92, "horse.ai.mode": 6,
    }
    counter = hold(2, "KeyZ") + hold(12) + hold(36, "MouseLeft") + hold(30)
    yield "mountains", mountain_route.route("armor") + counter, {
        "goat.hp": 44, "player.hp": 90, "goat.ai.mode": 4,
    }
    yield "chapel", chapel_route.route("solve"), {"chapel.solved": 1}
    yield "caverns", cavern_route.route("solve"), {"caverns.solved": 1}
    # Stop on the restored shore. The last walk would cross into the City,
    # which only the multi-scene campaign test permits.
    lake = lake_replay.route()
    exit_walk = max(i for i, a in enumerate(lake) if "KeyW" in a.get("keys", ()))
    yield "lake", lake[:exit_walk] + hold(28), {"lake.solved": 1, "player.hp": 100}
    yield "city", city_replay.route(), {"city.solved": 1}
    yield "heart", heart_rush.route(), {"journey.complete": 1, "heart.phase": 8}


def verify(folder, actions, ticks, expected):
    assert json.loads((folder / "input.json").read_bytes()) == actions, folder
    log = (folder / "record.log").read_text(encoding="utf-8", errors="replace")
    assert f"Recorded {ticks} ticks" in log and "1 passed; 0 failed" in log, folder
    values = json.loads(next(s[4:] for s in log.splitlines() if s.startswith("End ")))
    for key, want in expected.items():
        assert values.get(key) == want, (folder, key, want, values.get(key))
    out = (folder / "replay.log").read_text(encoding="utf-8", errors="replace")
    report = json.loads(next(s for s in out.splitlines() if s.startswith('{"identity":')))
    assert report["end"] == "complete" and report["elapsed_ticks"] == ticks, folder
    assert report["identity"]["fixed_hz"] == 60 and len(report["scenes"]) == 1, folder


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    total = 0
    for region, actions, expected in routes():
        folder = args.directory / region
        ticks = sum(a.get("count", 0) for a in actions)
        if args.verify:
            verify(folder, actions, ticks, expected)
        else:
            folder.mkdir(exist_ok=True, parents=True)
            with (folder / "input.json").open("x", encoding="utf-8") as output:
                json.dump(actions, output)
        total += ticks
        print(region, ticks)
    print("Total ticks", total)

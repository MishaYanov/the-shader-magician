"""Generate and optionally record hit-by-hit checks from the shipped chapter entrances.

python -B tests/null_animals/replays.py SCRATCH [--package PACKAGE --test-bin TEST_EXE]
With a compiled native test binary, replay each output using game.exe --replay-playtest FILE.
"""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import combat
import horse_ai
import mountain_route


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scratch", type=Path)
    parser.add_argument("--package", type=Path)
    parser.add_argument("--test-bin", type=Path)
    args = parser.parse_args()
    if bool(args.package) != bool(args.test_bin):
        parser.error("provide both --package and --test-bin to record replays")
    folder = args.scratch.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    for animal, actions in [
        ("deer", combat.tracks()["kill"]),
        ("horse", horse_ai.route("lethal")),
        ("goat", mountain_route.route("lethal")),
    ]:
        trace = folder / f"{animal}.input.json"
        trace.write_text(json.dumps(actions), encoding="utf8")
        ticks = sum(a.get("count", 0) for a in actions)
        print(f"{animal} input: {ticks} ticks", flush=True)
        if args.test_bin:
            replay = folder / f"{animal}.json"
            env = dict(os.environ, MAGICIAN_EXPORT=str(args.package.resolve()),
                       MAGICIAN_TRACE=str(trace), MAGICIAN_ANIMAL=animal,
                       MAGICIAN_ANIMAL_REPLAY=str(replay))
            result = subprocess.run(
                [args.test_bin.resolve(), "--ignored", "--exact",
                 "flow::campaign_walk::campaign_walk", "--nocapture"],
                env=env, text=True, stdout=subprocess.PIPE,
            )
            (folder / f"{animal}.log").write_text(result.stdout, encoding="utf8")
            result.check_returncode()
            hits = [int(line.split()[-1]) for line in result.stdout.splitlines()
                    if line.startswith(f"{animal}.hp = ")]
            if not hits or not replay.is_file():
                raise RuntimeError(f"missing {animal} replay or hit observations")
            print(f"{animal} hits={len(hits)} first={hits[0]} mid={hits[len(hits)//2]} "
                  f"last={hits[-1]}. Replay: {replay}", flush=True)


if __name__ == "__main__":
    main()

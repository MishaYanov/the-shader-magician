"""Copy validated AudioHero WAVs by catalog ID, without overwriting existing files."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import wave

from prepare_campaign_audio import CUTS, MASTERS


def intake(mapping):
    subjects = {key[3:]: cut.subject for key, cut in CUTS.items()
                if key.startswith("ah-") and key[3:].isdigit()}
    if set(mapping) - subjects.keys():
        raise ValueError("Unexpected track ID")
    base = MASTERS / "AudioHero"
    records = {}
    for track, subject in subjects.items():
        dest = base / subject / (track + ".wav")
        if track not in mapping and not dest.exists():
            continue
        src = Path(mapping.get(track, dest))
        with wave.open(str(src)) as wav:
            width = wav.getsampwidth()
            channels = wav.getnchannels()
            frames = wav.getnframes()
            rate = wav.getframerate()
            if (width not in (2, 3) or channels not in (1, 2) or not frames
                    or len(wav.readframes(frames)) != frames * width * channels):
                raise ValueError(f"Invalid PCM for {track}")
        digest = hashlib.sha256(src.read_bytes()).hexdigest()
        if any(r["sha256"] == digest for r in records.values()):
            raise ValueError(f"Duplicate master for {track}")
        dest.parent.mkdir(parents=True, exist_ok=True)
        if not dest.exists():
            with src.open("rb") as inp, dest.open("xb") as out:
                shutil.copyfileobj(inp, out)
        if hashlib.sha256(dest.read_bytes()).hexdigest() != digest:
            raise ValueError(f"Conflicting file for {track}")
        records[track] = dict(source=f"https://download.audiohero.com/track/{track}",
                              file=dest.relative_to(base).as_posix(), sha256=digest,
                              rate=rate, channels=channels, bits=8*width, frames=frames)
    if records:
        (base / "sources.json").write_text(json.dumps(records, indent=2)+"\n", encoding="utf8")
    print(f"Verified {len(records)}/{len(subjects)} WAVs")
    print("Missing", sorted(subjects.keys() - records.keys()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mapping", type=Path, nargs="?", help="Private JSON object mapping track IDs to downloads")
    args = parser.parse_args()
    intake(json.loads(args.mapping.read_text(encoding="utf-8-sig")) if args.mapping else {})

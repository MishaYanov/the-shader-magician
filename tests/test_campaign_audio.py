"""Check a full authoring project or standalone package without opening a save.

Run python -B tests/test_campaign_audio.py <project folder>. Pass --allow-drafts
for a private mix check with temporary local stand-ins. This is not a hearing test.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import struct
import wave


# Keep the expected recordings independent of the asset generator. A clip in
# another chapter does not establish that a particular gameplay cue can play.
REQUIRED = {
    "colorless-valley": "14683903 58005895 14642341 14663489 14648400 14490258-pickup",
    "forgotten-forest": "14558218 14620520 14509218",
    "hollow-mountains": "14619712 14492124 14661962 14591755",
    "chapel-of-light": "14562559 14652757",
    "crystal-caverns": "14564915 14672735 14513833 14591755-glide 29984852-break 14591755-glide",
    "mirror-lake": "14490258 14490258-release 14562559 29984852 19899949",
    "eternal-city": "14490258 14490258-release 14683816 14662633 14507004 14520844 14582001 14543328",
    "heart-of-creation": "14683903 14588441 14639725 14652757 14584458 14685929 14633503",
}


def check_clip(root, record):
    path = root / record["path"]
    assert path.resolve().is_relative_to(root / "audio"), path
    data = path.read_bytes()
    assert record["kind"] == "audio_clip" and record["bytes"] == len(data), path
    assert sha256(data).hexdigest() == record["fingerprint"], path
    size = len(data) - 44
    assert 0 < size <= 30 * 32000 and size % 2 == 0, path
    header = struct.pack("<4sI8sIHHIIHH4sI", b"RIFF", len(data)-8, b"WAVEfmt ",
                         16, 1, 1, 16000, 32000, 2, 16, b"data", size)
    assert data[:44] == header and any(data[44:]), path


def check_project(project, allow_drafts):
    root = project.resolve() / "assets"
    score = json.loads((root / "audio/soundtrack.json").read_bytes())
    assert score == {"schema_version": 1, "music": "audio/first-light.wav"}
    with wave.open(str(root / score["music"]), "rb") as song:
        assert (song.getframerate(), song.getsampwidth(), song.getnchannels()) == (16000, 2, 1)
        assert 45 * 16000 <= song.getnframes() < 1024 * 1024
        assert any(song.readframes(song.getnframes()))
    entries = json.loads((root / "asset-catalog.json").read_bytes())["assets"]
    catalog = {a["id"]: a for a in entries if a["kind"] == "audio_clip"}
    manifest = json.loads((project / "project.json").read_bytes())
    checked, chapters, drafts = {}, set(), set()
    for scene in manifest["scenes"]:
        path = root / scene["asset_path"]
        name = path.stem
        found = set()
        for entity in json.loads(path.read_bytes())["entities"]:
            key = entity["key"]
            if not key.startswith(("audio-ah-", "audio-local-", "audio-resonance-")):
                continue
            assert key not in found, (name, key)
            found.add(key)
            if entity["name"].lower().startswith("local draft"):
                drafts.add(key)
            source, = (c for c in entity["components"] if c["data"]["kind"] == "audio_source")
            settings = source["data"]["settings"]
            assert source["enabled"] and settings["gain"] > 0, (name, key)
            assert settings["playback"] == "on_event", (name, key)
            record = catalog[settings["clip"]["asset"]]
            assert Path(record["path"]).stem == key.removeprefix("audio-resonance-"), (name, key, record["path"])
            if key in checked:
                assert checked[key] == record["id"], (name, key)
            else:
                check_clip(root, record)
                checked[key] = record["id"]
        if name in REQUIRED:
            chapters.add(name)
            required = REQUIRED[name].split() + ["30002843", "30014971", "14619571", "14619571-back"]
            extra = {"audio-resonance-arc"}
            if name == "forgotten-forest":
                extra.add("audio-resonance-whistle")
            if name in {"mirror-lake", "eternal-city", "heart-of-creation"}:
                extra.add("audio-resonance-glass")
            if name in {"crystal-caverns", "mirror-lake", "eternal-city", "heart-of-creation"}:
                extra.add("audio-resonance-rush")
            missing = ({"audio-ah-" + n for n in required} | extra) - found
            assert not missing, (name, sorted(missing))

    assert chapters == set(REQUIRED), set(REQUIRED) - chapters
    assert any(key.startswith("audio-local-") for key in checked), "Missing local sound design"
    tracks = {key.split("-")[2] for key in checked if key.startswith("audio-ah-")}
    assert len(tracks) == 34, sorted(tracks)
    if (project / "game.exe").exists():
        assert not (root / "SFX").exists(), "Do not export the source sound library"
    print(f"{len(chapters)} chapters, {len(tracks)} track IDs, {len(checked)} clips, {len(drafts)} drafts")
    if drafts and not allow_drafts:
        raise AssertionError(f"Drafts still present: {sorted(drafts)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", nargs="?", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--allow-drafts", action="store_true")
    args = parser.parse_args()
    check_project(args.project, args.allow_drafts)

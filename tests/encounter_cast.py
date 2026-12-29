"""Check the playable cast, including the unmodified original above the final track."""
from pathlib import Path
import argparse
import json
import struct

def check(project):
    root = project / "assets"
    def actors(name):
        scene = json.loads((root / "scenes" / (name+".json")).read_bytes())
        return {e["key"]: {c["id"]:c["data"] for c in e["components"] if c["enabled"]} for e in scene["entities"]}
    city = actors("eternal-city")
    heart = actors("heart-of-creation")
    objects = json.loads((project / "project.json").read_bytes())["gameplay_settings"]["objects"]
    for key in ["city-mark", *(f"city-print-{i}" for i in range(12))]:
        assert key in city and key in objects, key
    for scene, prefix, count, source in ((city, "city-echo", 2, "city-mage"), (heart, "heart-echo", 11, "heart-null")):
        for i in range(count):
            key = f"{prefix}-{i}"
            part = scene[key]["mesh"]
            assert part["model_path"] == "models/magician/MagicianNull.glb", (key,part["model_path"])
            assert scene[key]["animator"] == scene[source]["animator"], key
            assert scene[key]["animator"]["settings"]["binding"]["source"]["asset_id"] == part["asset_id"]
    assert heart["heart-original"]["mesh"]["model_path"] == "models/magician/MagicianOriginal.glb"
    for name in ("heart-null", "heart-original"):
        with (root / heart[name]["mesh"]["model_path"]).open("rb") as fp:
            rig = json.loads(fp.read(struct.unpack_from("<I",fp.read(20),12)[0]))
        assert {"Idle","Walk","Sprint","ChromaBolt","TexturaWard","TerraLift","LuminaHeal",
                "VeloraHover","SpeculaReflect","IgnisSweep"} <= {a["name"] for a in rig["animations"]}
        assert {"Cast","Book.L","Head"} <= {n.get("name") for n in rig["nodes"]}
    print("Two Afterimages, eleven Fragments and both endgame rigs verified")

def verify_replays(root):
    """Check City, imprint and snare in the City, plus Heart dodge and Ignis runs."""
    from movement_combat import verify
    import city_replay
    import echo_replay
    import heart_replay
    import heart_rush
    from sanctuary import hold

    end = {"heart.phase": 8, "heart.erased": 3, "heart.bridge": 2, "heart.done": 3,
           "time_restored": 1, "aeternum_unlocked": 1, "journey.complete": 1}
    cases = [
        ("city", city_replay.route(), {"city.solved": 1}),
        ("imprint", echo_replay.city() + hold(34), {}),
        ("snare", echo_replay.snare(), {"city.bull": 3}),
        ("heart", heart_replay.route(), end),
        ("last", heart_rush.route(), end),
    ]
    for name, actions, expected in cases:
        folder = root / name
        ticks = sum(a.get("count", 0) for a in actions)
        verify(folder, actions, ticks, {"player.hp": 100, **expected})
        cues = json.loads((folder / "cues.json").read_bytes())
        audible = [(t, key) for t, key, gain in cues if gain > 0]
        if name in ("heart", "last"):
            assert sum(k == "audio-local-21" and t < 1450 for t, k in audible) == 7
            hits = sum(k == "audio-local-22" and t < 1450 for t, k in audible)
            assert hits == (7 if name == "last" else 0), (name, hits)
            for tick in (2591, 3611, 4331):
                assert audible.count((tick, "audio-transfer")) == 1, (name, tick)
        if name == "imprint":
            for cue in [(272, "audio-resonance-glass"), (284, "audio-foot-pavement-1"),
                        (300, "audio-staff-rock-1"), (326, "audio-resonance-rush")]:
                assert audible.count(cue) == 1, cue
        if name == "snare":
            assert audible.count((980, "audio-resonance-rush")) == 1
        print(name, ticks, "ticks verified")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("project", type=Path, nargs="?", default=Path(__file__).resolve().parents[1])
    cli.add_argument("--replays", type=Path, help="Directory of five recorded and played native routes")
    args = cli.parse_args()
    check(args.project)
    if args.replays:
        verify_replays(args.replays)

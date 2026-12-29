"""Attach existing footsteps and authored chimes to the Mirror Lake bake."""
from copy import deepcopy
import json
from pathlib import Path

SCENES = Path(__file__).resolve().parents[1] / "assets/scenes"


def attach_reflection(scene):
    """Share the original rig and water recordings with the other chapters."""
    def source(level, key):
        data = json.loads((SCENES / (level + ".json")).read_bytes())
        return next(e for e in data["entities"] if e["key"] == key)

    double = next(e for e in scene["entities"] if e["key"] == "lake-echo")
    double["name"] = "Reflection | Magician"
    double["components"] = source("crystal-caverns", "cavern-hero")["components"]
    for key in ("audio-ah-14584458", "audio-ah-14642341"):
        if not any(e["key"] == key for e in scene["entities"]):
            scene["entities"].append(source("heart-of-creation", key))
        scene["organization"]["root_membership"][key] = "audio"


def attach(scene):
    attach_reflection(scene)
    chapel = json.loads((SCENES / "chapel-of-light.json").read_bytes())
    sources = {e["key"]: e for e in chapel["entities"]
               if e["key"].startswith(("audio-foot-", "audio-staff-"))
               or e["key"] in ("audio-lumina", "audio-transfer", "audio-dawn")}
    pier = deepcopy(sources["audio-dawn"])
    pier["key"] = "audio-pier"
    pier["name"] = "Bell beneath the pier"
    pier["transform"]["position"] = [1, 0.7, 1.6]
    settings = pier["components"][0]["data"]["settings"]
    settings["spatial"] = {"mode": "spatial", "near": 20, "far": 48}
    settings["gain"] = 0.45
    sources[pier["key"]] = pier
    for source in sources.values():
        scene["organization"]["root_membership"][source["key"]] = "audio"
    scene["entities"] = [e for e in scene["entities"] if e["key"] not in sources]
    scene["entities"].extend(sources.values())


if __name__ == "__main__":
    path = SCENES / "mirror-lake.json"
    lake = json.loads(path.read_bytes())
    attach(lake)
    path.write_text(json.dumps(lake, indent=2, ensure_ascii=False) + "\n", encoding="utf8", newline="\n")

"""Retire the decorative loose gravel left floating beside older crossings."""
from pathlib import Path
import json


def retire(scene):
    members = scene["organization"]["root_membership"]
    entities = scene["entities"]
    entities[:] = [e for e in entities if not e["key"].startswith("hanging-gravel-")]
    for key in list(members):
        if key.startswith("hanging-gravel-"):
            del members[key]


if __name__ == "__main__":
    path = Path(__file__).resolve().parents[1] / "assets/scenes/hollow-mountains.json"
    scene = json.loads(path.read_bytes())
    retire(scene)
    path.write_text(json.dumps(scene, indent=2, ensure_ascii=False)+"\n", encoding="utf8", newline="\n")

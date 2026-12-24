"""Dress the three gorge lips with arrested trails of real Wildwood chips."""
from pathlib import Path
import json


def populate(scene, catalog, columns):
    members = scene["organization"]["root_membership"]
    entities = scene["entities"]
    entities[:] = [e for e in entities if not e["key"].startswith("hanging-gravel-")]
    for key in list(members):
        if key.startswith("hanging-gravel-"):
            del members[key]
    # Each broken seam sheds a fan of diminishing fragments. Keep every chip
    # outside the deck and below the silhouette of the landings on approach.
    chips = [
        (-0.12, 0.36, 0.06, 0.095),
        (0.17, 0.56, 0.18, 0.064),
        (-0.38, 0.87, 0.33, 0.042),
        (0.26, 1.28, 0.63, 0.032),
        (-0.61, 1.55, 0.88, 0.023),
        (0.47, 1.74, 1.20, 0.019),
    ]
    for index, sign in [(0, -1), (2, 1), (3, 1), (6, -1), (7, 1), (10, -1), (13, -1)]:
        x, z, width, depth, h = columns[index]
        for i, (dx, dz, drop, size) in enumerate(chips):
            key = f"hanging-gravel-{index}-{i}"
            variant = 1 + (index+i) % 2
            asset = catalog[f"models/forestwalk/WoodSMRock0{variant}001LOD2.glb"]
            pos = [x+dx, h-drop-.28*(index % 3), z+sign*(depth+dz)]
            rot = [0.43*i, (index+i)*1.54, 1.21*index + 0.72*i]
            mesh = dict(kind="mesh_renderer", model_path=asset["path"], asset_id=asset["id"],
                        mesh_index=0, mesh_id=asset["meshes"][0]["identity"]["id"])
            entities.append(dict(key=key, name=f"Suspended gravel {index+1}.{i+1}",
                transform=dict(position=pos, rotation=rot, scale=[size]*3),
                components=[dict(id="mesh", enabled=True, schema_version=1, data=mesh)]))
            members[key] = "rocks"


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[1] / "assets"
    path = root / "scenes/hollow-mountains.json"
    scene = json.loads(path.read_bytes())
    assets = json.loads((root / "asset-catalog.json").read_bytes())["assets"]
    source = (root.parent / "gameplay/areas/hollow-mountains/mountain_map.rs").read_text(encoding="utf8")
    values = source.split("pub const COLUMNS:", 1)[1].split("= &[", 1)[1].split("];", 1)[0]
    columns = [json.loads(line.strip().rstrip(",")) for line in values.splitlines() if line.strip()]
    populate(scene, {asset["path"]:asset for asset in assets}, columns)
    path.write_text(json.dumps(scene, indent=2, ensure_ascii=False)+"\n", encoding="utf8", newline="\n")

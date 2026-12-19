"""Reapply ForestWalk editor hierarchy from the game root after generation."""
from pathlib import Path
from math import sin, cos
import json

BUILDINGS = {"Mill", "Barn", "OpenShop", "Gallery", "Cottage", "Merchant",
             "WestHome", "EastHome", "Arch", "Studio"}
TOWN = ["Studio", "Verge", "Verge", "Planters", "Planters", "Paint3",
        "Paint2", "Memory", "Delivery", "Lanterns", "Lanterns"]


def attach(child, owner):
    """Keep authored world pose for axis-aligned solids and signal volumes."""
    if child.get("parent"):
        return
    root = owner["transform"]
    xrot, yaw, zrot = root["rotation"]
    sx, sy, sz = root["scale"]
    assert not owner.get("parent") and not xrot and not zrot, owner['name']
    assert not yaw or abs(sx - sz) < 1e-5, owner["name"]
    t = child["transform"]
    x, y, z = (p - q for p, q in zip(t["position"], root["position"]))
    c, s = cos(yaw), sin(yaw)
    t["position"] = [(c*x - s*z)/sx, y/sy, (s*x + c*z)/sz]
    t["rotation"][1] -= yaw
    t["scale"] = [v/u for v, u in zip(t["scale"], root["scale"])]
    child["parent"] = owner["key"]


def solid_owner(label, keys, names):
    if label.startswith("prop-"):
        return keys[label[5:]]
    if label.startswith("town-"):
        return names[TOWN[int(label[5:])] + " 1"]
    if label.startswith(("bridge-side", "recovery")):
        return names["Crossing"]
    if label.startswith(("fallen-timber", "beam-post")):
        return names["Beam"]
    mapping = {"road": "Trail", "square": "Square 1", "statue": "Keeper 1",
               "facade-1": "OpenShop 1", "facade1": "Cottage 1",
               "entrance-1": "WestHome 1", "entrance1": "EastHome 1",
               "rear-corner-1": "Mill 1", "rear-corner1": "Gallery 1",
               "rear-gate": "Arch 1"}
    if label in mapping:
        return names[mapping[label]]
    if label.startswith(("sanctuary", "tread", "rear-wall", "arch-", "ruin-side", "column")):
        return names["Terrace"]
    raise ValueError(label)


def parent_solids(entities):
    keys = {e["key"]: e for e in entities}
    names = {e["name"]: e for e in entities}
    for e in entities:
        if e["key"].startswith("forest-solid-"):
            attach(e, solid_owner(e["key"].removeprefix("forest-solid-"), keys, names))


def group(name):
    if name.startswith(("Null", "Deer", "cloud-", "deer-blood")):
        return "monsters"
    if name.startswith(("Magician", "Camera-relative", "Isolated", "interact-prompt")):
        return "player"
    if name.startswith(("WoodSMTree", "WoodSMPine", "Tree_", "Pine_")):
        return "trees"
    if name.startswith(("WoodSMRock", "WoodSMBoulder", "Rock_")):
        return "rocks"
    if name.startswith(("WoodSM", "Grove", "Bush_", "Flowers_")):
        return "plants"
    if name.split()[0] in BUILDINGS:
        return "buildings"
    if name.startswith(("Chroma arc", "Chroma wave", "Restoration")):
        return "restoration"
    if name.startswith(("chroma-", "ChromaSigil", "Paint", "Seal", "Keeper", "Hints")):
        return "puzzle"
    if name.startswith(("Terrace", "Beam", "Crossing", "Trail", "Time ", "Sanctuary")):
        return "trail"
    if name.startswith(("Amber", "Village twilight", "Morning canopy", "Canvas")):
        return "lighting"
    if name.startswith(("Camera", "Wake", "Garden approach", "Studio sightline")) or "overview" in name:
        return "cameras"
    if name.startswith(("Mana", "Health", "Vitality")):
        return "pickups"
    return "world"


def clear_gallery(entities, names):
    # Gallery stairs previously started inside the east end of the gate.
    # Leave 47 cm to the arch, 14 cm to Cottage and the feet on the plaza.
    gallery = names["Gallery 1"]
    position = gallery["transform"]["position"]
    if abs(position[0] - 10.708702) < .0001 and abs(position[2] + 6.188451) < .0001:
        position[0] += 2.15
        position[2] -= .58
        # Preserve the walkable courtyard boundary and offstage Chroma sensor.
        for e in entities:
            if e.get("parent") == gallery["key"] and e["name"] in ("Collision / rear-corner1", "Reach Gallery 1"):
                e["transform"]["position"][0] -= 2.15
                e["transform"]["position"][2] += .58

        # Keep the backing grove. Move its two rows away from the balcony
        # and roof, retaining each tree's spacing, elevation, LOD and sensor.
        for e in entities:
            if not e["name"].startswith(("WoodSMTree", "WoodSMPine")):
                continue
            p = e["transform"]["position"]
            if 7 < p[0] < 20 and -16 < p[2] < 0:
                if p[2] < -10:
                    p[2] -= 5.5
                else:
                    p[0] += 7.2



    # One especially wide canopy overhangs the far corner from the cottage.
    tree = names["WoodSMTree01001 tree164"]["transform"]["position"]
    if tree[0] < 20:
        tree[0] += 7.2


def organize(scene):
    entities = scene["entities"]
    # Retire the two original set-dressing bottles and their restoration sensors.
    # Keep both interactive potion roots for inventory.rs.
    obsolete = {"ManaDrop 1", "Vitality 1", "Reach ManaDrop 1", "Reach Vitality 1"}
    for e in entities:
        if e["name"] in obsolete:
            scene.get("organization", {}).get("root_membership", {}).pop(e["key"], None)
    entities[:] = [e for e in entities if e["name"] not in obsolete]
    parent_solids(entities)
    names = {e["name"]: e for e in entities}
    if "Mill bearing" in names:
        clear_gallery(entities, names)
        attach(names["Mill bearing"], names["Mill 1"])
        attach(names["Hints 1"], names["Keeper 1"])
        # Shared and moving targets use stationary restoration volumes offstage.
        # Their triggers must never travel with the deer or animated props.
        hub = names.get("Restoration sensors")
        if not hub:
            hub = dict(key="restoration-sensors", name="Restoration sensors", components=[],
                       transform=dict(position=[0,0,0], rotation=[0,0,0], scale=[1,1,1]))
            entities.append(hub)
        for e in entities:
            n = e["name"]
            if n.startswith("Woodland wave"):
                attach(e, hub)
            elif n.startswith("Reach "):
                item = names[n[6:]]
                dynamic = item.get('parent') or item["name"].startswith(("Seagull", "Parchment", "Pumpkin", "Basket",
                                                  "Sails", "Time ", "Null", "Deer", "Seal"))
                attach(e, hub if dynamic else item)

    org = scene.setdefault("organization", {})
    roots = org.setdefault("root_membership", {})
    folders = org.setdefault("folders", [])
    existing = {f["id"] for f in folders}
    for e in entities:
        if "parent" in e:
            roots.pop(e["key"], None)
        else:
            roots.setdefault(e["key"], group(e["name"]))
    for category in ["world", "buildings", "player", "monsters", "trees", "rocks", "plants",
                     "trail", "puzzle", "restoration", "pickups", "lighting", "cameras"]:
        if category in roots.values() and category not in existing:
            folder = dict(id=category, name=category.title())
            if category not in ("world", "buildings", "player", "monsters"):
                folder["parent"] = "world"
            folders.append(folder)


if __name__ == "__main__":
    for stem in ("main", "restored-title", "colorless-valley"):
        path = Path("assets/scenes") / (stem + ".json")
        scene = json.loads(path.read_bytes())
        organize(scene)
        path.write_text(json.dumps(scene, indent=2, ensure_ascii=False)+"\n", encoding="utf8")

"""Dress the existing forest trails. Refresh only these rooted scene instances."""
from math import pi
from pathlib import Path
import json

ROOT = Path(__file__).resolve().parents[1] / "assets"
SCENE = ROOT / "scenes/forgotten-forest.json"
PREFIX = "woodland-"
WOOD = "forestwalk/WoodSM"
FLOWER = "valley/SM_Flowers_"
LAMP = "city/SM_Stylized_Lamp_A"
RAIL = "valley/SM_Stylized_Fence_01"
STUMP = "forgotten-forest/Stump"
WHEEL = "city/SM_Slylized_Wheel"


def dress(scene, assets):
    by_path = {r["path"]: r for r in assets}
    entities = scene["entities"]
    folders = scene["organization"]["root_membership"]
    previous = {e["key"] for e in entities if e["key"].startswith(PREFIX)}
    entities[:] = [e for e in entities if e["key"] not in previous]
    for key in previous:
        folders.pop(key)

    # The original boulder blocked the view of the responding horse even at
    # standing height. Retain its identity as a low ledge behind the rail.
    ledge = next(e for e in entities if e["key"] == "grove-349")
    ledge["transform"]["scale"] = [.62, .36, .62]

    def place(label, model, x, y, z, size=1, yaw=0, *, roll=0, pitch=0, folder="world"):
        key = PREFIX + label
        if key in folders:
            raise ValueError(key)
        asset = by_path["models/" + model + ".glb"]
        mesh, = asset["meshes"]
        data = dict(kind="mesh_renderer", model_path=asset["path"], asset_id=asset["id"],
                    mesh_index=0, mesh_id=mesh["identity"]["id"])
        transform = dict(position=[x, y, z], rotation=[pitch, yaw, roll], scale=[size]*3)
        component = dict(id="mesh", enabled=True, schema_version=1, data=data)
        entities.append(dict(key=key, name=label.replace("-", " ").title(), transform=transform,
                             components=[component]))
        folders[key] = folder

    def drifts(label, color, spots):
        # Flower colour survives Chroma. A trail keeps its character even before
        # Textura reveals the bark, and with all local effects switched off.
        for i, (x, z, k) in enumerate(spots):
            place(f"{label}-blossoms-{i}", FLOWER + color + "_01", x, -.025, z,
                  k, 2.4*i, folder="plants")
            if i % 2 == 0:
                place(f"{label}-fronds-{i}", WOOD+"Fern", x-.19, -.025, z+.15,
                      1.35*k, -1.72*i, folder="plants")

    # The cabin's tool marks have a source. The half-finished wheel sits on
    # the table. Its open centre comes back as a circle under Textura.
    place("wheelwright-table", "city/SM_Stylized_Table_A", 12.6, -.025, 20., 1, -pi/2)
    place("wheelwright-rim", WHEEL, 12.51, .896, 19.57, 1.34, -.14)
    place("wheelwright-mallet", "city/SM_Stylized_Hammer", 12.45, .973, 20.46, .83,
          .42, roll=-pi/2)
    place("wheelwright-pot", "city/SM_Pot3", 12.99, .896, 20.97, 1.41, .31)
    place("wheelwright-lamp", LAMP, 12.98, -.034, 18.03, 1.04, -.28)
    place("wheelwright-block", STUMP, 12.29, -.015, 21.97, .83, .3)
    place("wheelwright-basket", "stillwind/Basket11", 12.19, .229, 22.76, 1.03, -.53)
    drifts("apprentice", "Pink", [
        (3.71, 23.13, .76), (4.13, 23., .68), (7.78, 25.73, .95),
        (9.49, 24.56, .82), (10.06, 24.36, .51), (11.8, 22.35, .96),
        (12.17, 18.23, .83), (12.35, 17.96, 1.03), (11.84, 17.66, .77),
        (8.17, 14.09, .8), (5.31, 13.32, .83), (4.94, 13.18, .59),
    ])

    # A logged verge and a broken run of split rails lead to the horse.
    # Keep both shoulders free of hard props for the walker's 1.55 m radius.
    place("felled-timber", WOOD+"FALLENTree1", -9.66, -.06, 16.84, 2.29, 1.37)
    place("cut-larch", STUMP, -11.85, -.025, 16.35, .92, 1.5)
    place("cart-rim", WHEEL, -12.44, .398, 16.01, 1.11, -.24, pitch=1.36)
    place("timber-stack", "city/logs-1", -13.55, -1.424, 16.65, 1.24, -.54)
    place("horse-paddock", RAIL, -17.42, -.046, 10.44, 1.06, -.24)
    place("horse-paddock-end", RAIL, -19.45, -.08, 9.45, .94, -.66)
    place("horse-paddock-lamp", LAMP, -16.14, -.025, 10.33, .94, .36)
    place("paddock-turn", RAIL, -26.39, -.045, 7.32, 1.19, 1.34)
    place("paddock-gate", RAIL, -26.83, -.058, 4.99, .92, 1.38)
    # This side of the rail is a safe place to sound the second call.
    place("hitching-post", RAIL, -28.9, -.046, -1.69, 1., pi/2)
    place("hitching-lamp", LAMP, -28.32, -.046, -.68, .95, pi/2)
    place("hitching-wheel", WHEEL, -29.18, .384, -1.54, 1.1, .09, roll=1.42)
    place("hitching-basket", "stillwind/Basket11", -28.86, .238, -3.16, 1.05, .24)
    place("hitching-gourd", "stillwind/Pumpkin12", -28.86, .479, -3.16, 1.47, -.9)
    place("upper-paddock", RAIL, -28.03, -.055, -11.05, 1.01, .03)
    place("upper-paddock-log", WOOD+"FALLENTree1", -28.17, -.055, -10.2, 1.34, -.73)
    drifts("paddock", "White", [
        (-7.63, 16.17, .76), (-8.05, 16.09, 1.06), (-12.97, 15.64, .72),
        (-15.89, 11.04, .77), (-16.23, 11.24, .95), (-17.67, 10.93, .77),
        (-26.03, 5.59, .94), (-26., 4.96, .72), (-27.71, 3.65, 1.02),
        (-28.04, 3.78, .78), (-29.69, -.57, 1.01), (-29.43, -2.76, .59),
        (-28.06, -12.35, .77),
    ])

    # Leave the roots of the eventual shortcut untouched. Past it, the stone
    # shelf and two interrupted flights turn the eye towards the water.
    place("weathered-trunk", WOOD+"FALLENTree1", -11.33, -.056, -12.13, 1.96, .98)
    place("carvers-bench", STUMP, -10.14, -.01, -11.26, .74, 1.13)
    place("split-ledge", WOOD+"Rock03001", -1.66, -.36, -12.68, 1.08, 1.09, folder="rocks")
    place("split-ledge-heel", WOOD+"Rock01001", -2.47, -.195, -12.2, .69, -.68, folder="rocks")
    place("split-ledge-east", WOOD+"Rock03001", 3.55, -.38, -7.21, .88, -1.37, folder="rocks")
    place("split-ledge-toe", WOOD+"Rock02001", 3.18, .055, -8.02, .72, -.46, folder="rocks")
    place("flight-1", "stillwind/Seagull2", 5.66, 2.51, -14.94, 1.07, 1.09, roll=.22)
    place("flight-2", "stillwind/Seagull0", 7.57, 3.11, -15.87, .86, 1.03, roll=.28)
    place("flight-3", "stillwind/Seagull1", 15.16, 2.69, -19.31, 1.03, 1.26, roll=-.23)
    drifts("rill", "Blue", [
        (-11.08, -10.96, .81), (-10.75, -10.99, .56), (-2.09, -10.98, 1.2),
        (-1.71, -11.05, .76), (3.36, -8.24, .91), (4.04, -9.49, .81),
        (7.33, -14.47, .88), (10.71, -18.39, .77), (13.51, -20.13, .97),
        (14.02, -20.18, .82), (15.83, -18.48, 1.16), (16.33, -17.83, .9),
    ])
    # Leave the near lip open. Scatter eroded boulders along the far arc
    # to break the circular bank. Only the spell moves before Aeternum.
    for i, (x, z, k) in enumerate([
        (28.32, -26.65, .46), (28.39, -28.22, .79), (28.59, -29.48, .54),
        (30.22, -32.57, .73), (31.28, -33.06, .61), (36.86, -31.3, .59),
        (38.33, -29.88, .78), (37.33, -25.65, .48), (33.07, -23.34, .56),
        (30.33, -22.9, .39), (31.11, -23.34, .31),
    ]):
        place(f"pool-stone-{i}", WOOD+"Rock01001", x, -.22, z, k, 1.48*i, folder="rocks")
    place("pool-bird-0", "stillwind/Seagull3", 30.3, .99, -27.98, 1.13, -.38, roll=-.29)
    place("pool-bird-1", "stillwind/Seagull2", 32.7, 1.67, -26.24, 1.45, .34, roll=.15)
    place("pool-bird-2", "stillwind/Seagull0", 34.92, 2.28, -25.27, 1.08, .8, roll=-.23)
    drifts("pool", "Blue", [
        (29.78, -21.76, 1.06), (30.05, -21.66, .69), (29.65, -22.38, .8),
        (29.88, -23.21, .99), (27.6, -25.42, .87), (27.87, -25.63, .58),
        (26.83, -25.82, 1.12), (25.19, -25.59, .74), (24.71, -25.52, .96),
    ])
    # The same leaf as the eventual spring, a handspan above the water.
    # Submerge the pool insert's smaller water surface by two millimetres,
    # leaving its authored lily pads, slate, petals and reeds in view.
    place("spring-bed", "heart/pool", 31.52, -.0763, -26.86, 1.46, -.876)
    place("spring-leaf", "heart/leaf", 31.52, .409, -26.86, 1.08, -.873, roll=.6)
    place("spring-ring", "heart/ripple", 31.52, .021, -26.86, .85)
    for i, (x,z,r) in enumerate([(28.17,-25.57,.92), (27.78,-26.27,1.23),
                                  (29.63,-23.39,1.31), (30.,-23.19,.8),
                                  (28.69,-31.07,1.56), (34.94,-23.,1.6)]):
        place(f"shallows-{i}", WOOD+"Grass01", x, -.026, z, r, i*1.62, folder="plants")

    # One last root curl picks up the shape of the returning ancient tree.
    place("oak-shoulder", "forgotten-forest/Roots", 12.65, -.19, -38.42, .89, -.53, folder="trees")
    place("oak-shoulder-stone", WOOD+"Rock01001", 10.94, -.218, -39.94, .79, -.59, folder="rocks")
    drifts("oak", "White", [(13.33,-37.13,.7), (13.04,-37.06,.94), (9.39,-38.76,1.), (8.9,-38.88,.79)])

    # The radial lights are shallow enough to leave the real forks dominant.
    warm = (1., .42, .135)
    for name, pos, color, intensity, radius in [
        ("bench", (12.11, 1.9, 19.48), warm, 2.25, 3.7),
        ("track", (-16.48, 1.94, 11.31), warm, 3.1, 5.2),
        ("rail", (-29.58, 1.92, -1.25), warm, 2.22, 3.8),
        ("reeds", (31.31, 1.42, -26.35), (.25, .82, 1.), 3.25, 5.1),
    ]:
        key = PREFIX + name + "-light"
        settings = dict(kind="point", color=color, intensity=intensity, range=radius)
        data = dict(kind="light", settings=settings)
        transform = dict(position=pos, rotation=[0,0,0], scale=[1,1,1])
        entities.append(dict(key=key, name=name.title()+" Light", transform=transform,
                             components=[dict(id="light", enabled=True, schema_version=1, data=data)]))
        folders[key] = "world"
    assert len(scene["lights"]) + sum(c["data"]["kind"] == "light" for e in entities
                                     for c in e.get("components", [])) <= 16


if __name__ == "__main__":
    original = SCENE.read_bytes()
    scene = json.loads(original)
    dress(scene, json.loads((ROOT / "asset-catalog.json").read_bytes())["assets"])
    assert SCENE.read_bytes() == original
    SCENE.write_text(json.dumps(scene, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")

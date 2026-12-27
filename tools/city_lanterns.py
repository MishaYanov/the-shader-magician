"""Eternal City lamplighter's route, in world metres, from clock to arrival gate."""
from math import atan2, cos, pi, sin


# Centre of each pane and fall of its south-facing roof (metres per metre).
# The slight stand-off lets the frame bridge uneven tiles without burying the glass.
WINDOWS = (
    ("clock-west", (-4.86, 2.85, -11.), .80),
    ("clock-east", (4.86, 2.85, -11.), .80),
    ("clockmaker", (-16.11, 4.05, -7.39), .61),
    ("lamps", (19.43, 3.49, -7.31), .44),
    ("foundry", (-19.81, 4.14, 9.38), .99),
    ("kiln", (18.39, 3.99, 9.30), 1.10),
    ("oven-west", (-1.56, 3.45, 12.07), .93),
    ("oven-east", (1.68, 3.26, 11.99), .94),
)

# The lodge ridges run north to south. Use a framed pane on the outer pitch
# of each, clear of the stacks, in place of the old floating dormer lights.
ATTICS = (
    ("north-west-attic", (-10.96, 3.54, -8.50), -.98),
    ("north-east-attic", (10.96, 3.57, -8.50), .99),
    ("south-west-attic", (-11.04, 3.19, 8.21), -.875),
    ("south-east-attic", (11.04, 3.16, 8.21), .875),
)

# Glass centre and arm yaw. Both lodges sit on paving at +.053. The other
# footings rest on the street at -.045. The post is 1.65 m behind the glass.
LAMPS = tuple(
    (place + "-" + side, (sign*x, y, z), sign*yaw)
    for place, x, y, z, yaw in (
        ("north", 7.92, 2.145, -13.35, pi),
        ("lodge", 13.77, 2.243, -10.64, pi/2),
        ("market", 13.77, 2.243, 10.23, pi/2),
        ("tent", 6.78, 2.145, 16.55, 0.),
        ("gate", 3.90, 2.145, 16.83, pi),
    )
    for side, sign in (("west", -1), ("east", 1))
)

# For the native illumination sweep. Existing city-restored lights are separate.
CENTERS = tuple(p for _, p, _ in (
    WINDOWS[:2] + LAMPS[:2] + ATTICS[:2] + LAMPS[2:4] + WINDOWS[2:4]
    + ATTICS[2:] + WINDOWS[4:6] + LAMPS[4:6] + WINDOWS[6:] + LAMPS[6:]
))


def dress(scene, catalog):
    """Place only registered library meshes. Keep the playable lanes free of poles."""
    members = scene["organization"]["root_membership"]
    entities = {e["key"]: e for e in scene["entities"]}

    def fixture(label, model, position, rotation, scale):
        key = "city-lantern-" + label
        asset = catalog[f"models/city/{model}.glb"]
        mesh = dict(kind="mesh_renderer", model_path=asset["path"], asset_id=asset["id"],
                    mesh_index=0, mesh_id=asset["meshes"][0]["identity"]["id"])
        row = dict(key=key, name="Lamplighter • " + label.replace("-", " ").title(),
                   transform=dict(position=position, rotation=rotation, scale=scale),
                   components=[dict(id="mesh", enabled=True, schema_version=1, data=mesh)])
        if key in entities:
            if entities[key] != row or members.get(key) != "world":
                raise ValueError(f"Conflicting fixture {key}")
            return
        scene["entities"].append(row)
        members[key] = "world"

    width, height = 1.14, .78
    for label, (x, y, z), slope in WINDOWS:
        # Window 03 has its origin at the lower left, with a .583 x 1.257 m frame.
        pitch = -atan2(1., slope)
        p = [x - .2915*width, y - .6285*height*cos(pitch), z - .6285*height*sin(pitch)]
        fixture(label, "SM_Window_03", p, [pitch, 0., 0.], [width, height, 3.6])

    for label, (x, y, z), slope in ATTICS:
        # XYZ Euler rotation. Long edge climbs the slope, short edge follows Z.
        side = -1 if slope < 0. else 1
        angle = atan2(abs(slope), 1.)
        p = [x + side*.6285*height*cos(angle), y - .6285*height*sin(angle), z + side*.2915*width]
        fixture(label, "SM_Window_03", p, [-pi/2, side*angle, side*pi/2], [width, height, 4.9])

    for label, (x, y, z), yaw in LAMPS:
        # Lamp A's offset glass is at (-.0055, 2.19, .832) in the library mesh.
        p = [x + .0055*cos(yaw) - .832*sin(yaw), y - 2.19,
             z - .0055*sin(yaw) - .832*cos(yaw)]
        fixture(label, "SM_Stylized_Lamp_A", p, [0., yaw, 0.], [1., 1., 1.])

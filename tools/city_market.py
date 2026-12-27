"""Static Eternal City dressing. All positions use world metres, Y up."""

from math import pi


# Flue bases penetrate the pitched shingles. Each lip is the source
# chimney's upper brick course, used as a smoke anchor by the City pass.
_FLUES = (
    # name, work, x, roof seat, z, width, height scale
    ("coal-east", 1, 2.23, 3.75, 10.56, .84, .99),
    ("coal-west", 1, -2.13, 3.75, 11.05, .68, .82),
    ("west-yard", 2, -10.21, 3.35, 7.96, .66, .84),
    ("east-yard", 3, 10.31, 3.23, 7.95, .65, .82),
    ("clock-court", 4, -10.34, 3.42, -9.36, .69, .91),
    ("lamp-court", 5, 10.27, 3.59, -9.13, .64, .88),
)
CHIMNEYS = tuple((x, round(y+2.056*h, 4), z) for _,_,x,y,z,_,h in _FLUES)
CHIMNEY_WORKS = tuple(row[1] for row in _FLUES)

MARKET = "models/city/"
CRATE = "world-01103255b2e5c5874e121ff5dda6ba214d89395e6780f9f87f933d0c1e941736.glb"
BARREL = "models/valley/Stylized_Barrel.glb"
BASKET = "models/stillwind/Basket11.glb"
TABLE = MARKET + "SM_Stylized_Table_A.glb"
LOAF = MARKET + "SM_Stylized_Food_Bread.glb"
WHEEL = MARKET + "SM_Slylized_Wheel.glb"
HAMMER = MARKET + "SM_Stylized_Hammer.glb"
POT = MARKET + "SM_Pot3.glb"


def dress(scene, catalog):
    """Append only renderers. Never assign a sensor, script or collision."""
    keys = {e["key"] for e in scene["entities"]}

    def put(name, path, x, y, z, scale=1., yaw=0., folder="world"):
        key = "city-market-" + name
        if key in keys:
            raise ValueError(f"Duplicate market prop {key}")
        keys.add(key)
        asset = catalog[path]
        mesh = asset["meshes"][0]
        model = dict(kind="mesh_renderer", model_path=path, asset_id=asset["id"],
                     mesh_index=mesh["index"], mesh_id=mesh["identity"]["id"])
        component = dict(id="mesh", schema_version=1, enabled=True, data=model)
        size = list(scale) if isinstance(scale, tuple) else [scale]*3
        transform = dict(position=[x,y,z], rotation=[0,yaw,0], scale=size)
        scene["entities"].append(dict(key=key, name=name.replace("-", " ").title(),
                                      transform=transform, components=[component]))
        scene["organization"]["root_membership"][key] = folder

    for name,_,x,y,z,w,h in _FLUES:
        put(name+"-stack", MARKET+"SM_Chimney.glb", x,y,z, (w,h,w), folder="buildings")

    street, slate = -.045, .0535

    def bread(name,x,y,z,k,turn):
        put(name,LOAF,x,y+.046*k,z,k,turn)

    def squash(name,variant,x,y,z,k,turn):
        foot = (.100,.110,.119,.128)[variant]
        put(name, f"models/stillwind/Pumpkin{12+variant}.glb", x,y+foot*k,z,k,turn)

    def barrel(name,x,y,z,k):
        put(name,BARREL,x,y+.006*k,z,k,.32)

    # Bottle rows already occupy the middle of both tent counters. Along
    # the clear north edge, bread on one side and earthenware on the other.
    bread("baker-rye", -6.64,.742,11.135,1.45,.08)
    bread("baker-round", -7.18,.742,11.122,1.33,-.13)
    bread("baker-long", -7.83,.741,11.343,1.75,1.51)
    put("florist-vase",POT,7.87,.741,11.28,2.87)
    put("florist-pinks","models/valley/SM_Flowers_Pink_01.glb",7.87,1.22,11.28,1.13,-.45)
    put("florist-blue-pot",POT,6.48,.741,11.183,2.04)
    put("florist-blues","models/valley/SM_Flowers_Blue_01.glb",6.48,1.076,11.183,.91,.52)
    put("florist-small-pot",POT,7.284,.741,11.13,1.55)

    # The west lodge's slate apron holds the farmer's unsold harvest.
    put("harvest-counter",TABLE,-11.12,slate,5.77,.81)
    bench = slate+.81*.922
    put("harvest-hamper",BASKET,-11.64,bench+.248*1.23,5.798,1.23,.04)
    squash("harvest-largest",0,-10.97,bench,5.79,2.19,.27)
    squash("harvest-russet",1,-10.44,bench,5.63,1.72,-.42)
    squash("harvest-late",3,-10.48,bench,6.029,1.29,.26)

    # Across the street a wheelwright has left one spare beside the jig.
    put("wheelwright-counter",TABLE,9.82,slate,5.728,.707)
    bench = slate+.707*.922
    put("wheelwright-rim",WHEEL,9.43,bench,5.75,.94,.15)
    put("wheelwright-mallet",HAMMER,10.28,bench+.086,5.72,.91,.23)
    put("wheelwright-spare",WHEEL,11.31,slate,5.31,.52,-.18)

    # Coal delivery behind the oven. The ash inlay begins at z=13.56.
    barrel("coal-cask",2.759,street,13.104,.95)
    put("coal-kindling-case",CRATE,1.94,street,13.131,(.74,.56,.692),-.044)
    put("coal-kindling","models/city/logs-1.glb",1.94,street+.56-1.12*.46,13.131,.46,.64)
    put("coal-reserve",CRATE,1.161,street,13.11,(.61,.578,.598),.116)
    put("coal-work-basket",BASKET,1.161,street+.578+.248*.84,13.11,.84,-.35)
    put("oven-block","models/forgotten-forest/Stump.glb",-3.29,street,8.644,.86,.4)
    put("oven-timber","models/city/logs-4.glb",-2.224,street-1.12*.558,8.392,.558,.79)

    # The parked wagons leave narrow strips of clear paving between the
    # axles and the workshop walls. Keep the two loads beside their carts.
    put("foundry-shipping-case",CRATE,-21.76,street,8.362,(.73,.77,.71),.04)
    put("foundry-spare-mallet",HAMMER,-21.76,street+.77+.10,8.362,1.06,-.56)
    barrel("foundry-cooling-tub",-21.76,street,9.216,.89)
    put("foundry-wheel",WHEEL,-21.773,street,10.017,1.04,.15)
    put("kiln-delivery-case",CRATE,22.176,street,8.219,(.58,.72,.85),.044)
    put("kiln-glaze-urn",POT,22.176,street+.72,8.219,2.69,.7)
    put("kiln-greenware-case",CRATE,21.68,street,10.087,(.841,.572,.634),-.103)
    put("kiln-large-jug",POT,21.515,street+.572,10.113,2.41)
    put("kiln-small-jug",POT,21.89,street+.572,10.013,1.81,.6)
    put("kiln-floor-jar",POT,21.91,street,9.18,2.94)

    # Clockmaker's back yard. A wagon wheel serves as a full-size pattern
    # alongside the rolled plans. Keep it behind the roof, off the alley.
    put("clock-bench",TABLE,-20.734,street,-11.014,.804,-.07)
    bench = street+.804*.922
    put("clock-pattern",WHEEL,-21.151,bench,-11.039,1.032,.08)
    for i,(x,z,a) in enumerate([(-20.214,-11.123,.16),(-20.18,-10.902,-.24)]):
        put("clock-plan-"+str(i),"models/stillwind/Parchment5.glb",x,bench+.075,z,2.46,a)
    barrel("clock-oak",-19.145,street,-11.423,1.03)
    put("clock-parts",CRATE,-18.168,street,-11.379,(.842,.662,.794),-.093)
    put("clock-rim",WHEEL,-18.168,street+.662,-11.379,.917,.2)

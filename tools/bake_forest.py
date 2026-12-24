"""Bake ForestWalk physics and script samples from the same road and prop data.
Run from the game root after changing the approved trail mesh or prop layout.
"""
from pathlib import Path
import collections
import json
import math
import struct
from scene_hierarchy import parent_solids

src = Path.cwd()
path = src / "assets/scenes/colorless-valley.json"
scene = json.loads(path.read_bytes())
entities = scene["entities"]
entities[:] = [e for e in entities if not e["key"].startswith("forest-solid-")]
by = {o["name"]:o for o in entities}

# The light earth primitives have five vertices across each half-metre row.
def read_mesh(model):
    data = (src / "assets" / model).read_bytes()
    end = 20 + struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20:end]), memoryview(data)[end+8:]


def samples():
    gltf, buf = read_mesh(by["Trail"]["components"][0]["data"]["model_path"])
    rows = collections.defaultdict(set)
    for part in gltf["meshes"][0]["primitives"]:
        name = gltf["materials"][part["material"]]["name"]
        if not name.startswith("Slate earth ") or int(name.split()[-1]) < 5:
            continue
        pos = gltf["accessors"][part["attributes"]["POSITION"]]
        view = gltf["bufferViews"][pos["bufferView"]]
        assert pos["componentType"] == 5126 and pos["type"] == "VEC3"
        start = view.get("byteOffset", 0) + pos.get("byteOffset", 0)
        for i in range(pos["count"]):
            x,y,z = struct.unpack_from("<3f", buf, start + i*view.get("byteStride",12))
            rows[z].add((round(x,5),round(y,5)))
    out = []
    from bisect import bisect_right
    levels = sorted(rows)
    for i in range(94):
        z = 17 + i/2
        j = min(len(levels)-2,bisect_right(levels,z)-1)
        lo,hi=levels[j:j+2]
        t=(z-lo)/(hi-lo)
        section=[[a+(b-a)*t for a,b in zip(left,right)]
                 for left,right in zip(sorted(rows[lo]),sorted(rows[hi]))]
        assert len(section) == 5, z
        x,h = section[2]
        w = section[3][0] - section[1][0]
        if 50.5 <= z <= 53:
            w,h = 1.5,12.
        if 34.5 <= z <= 37.5:
            h = 7.
        if z == 17:
            h = 2.2
        out.append((x,h,w))
    return out


def solid(label, position, **shape):
    key = "forest-solid-" + label
    # World layer 1, excluding the isolated input plane and the Chroma sensors.
    shape["interaction"] = dict(sensor=False, layers=1, mask=4294966943)
    transform = dict(position=position, rotation=[0,0,0], scale=[1,1,1])
    comp = dict(id="collider",schema_version=1,enabled=True,
                data=dict(kind="collider",collider=shape))
    entities.append(dict(key=key,name="Collision / "+label,transform=transform,components=[comp]))


def box(label,x,y,z,w,h,d):
    solid(label,[x,y,z],kind="box",half_extents=[w,h,d],offset=[0,0,0])


road = samples()
vertices, indices = [], []


def quad(a,b,c,d):
    k = len(vertices)
    vertices.extend([a,b,c,d])
    indices.extend([k,k+1,k+2,k,k+2,k+3])


def strip(z,a,t,b):
    x,h,w = a
    u,k,v = b
    quad([x-w,h,z],[u-v,k,t],[u+v,k,t],[x+w,h,z])
    for sign in (-1,1):
        l,r = x+sign*w,u+sign*v
        quad([l,h-.6,z],[r,k-.6,t],[r,k+2.6,t],[l,h+2.6,z])


for i,(a,b) in enumerate(zip(road,road[1:])):
    z = 17 + i/2
    if 51.5 <= z < 52.5:
        continue
    strip(z,a,z+.5,b)
strip(63.5,road[-1],63.9,(0,18.15,1.7))
strip(10,(0,0,1.5),17,(0,2.2,1.5))
solid("road",[0,0,0],kind="static_tri_mesh",vertices=vertices,indices=indices)
box("recovery-floor",6,11.15,52,1.5,.1,.5)
for sign in (-1,1):
    box("bridge-side"+str(sign),6+sign*1.6,12.6,52,.1,1.5,.5)
for i,y in enumerate([11.44,11.63,11.82]):
    box("recovery-"+str(i),6.95,(11.25+y)/2,52.125-.25*i,.25,(y-11.25)/2,.125)
for side in (-1,1):
    box("beam-post"+str(side),-6+side*1.47,7.66,36,.27,.66,.34)
solid("fallen-timber",[-6,8.505,36],kind="oriented_box",
      half_extents=[2.24,.205,.25],offset=[0,0,0])
entities[-1]["transform"]["rotation"][2]=math.atan(.045)
box("sanctuary",0,18.0,67.1,2.72,.2,3.2)
box("tread",.8,18.258,64.5,.75,.097,.5)
box("rear-wall",0,19.2,70.6,2.72,1.,.1)
box("arch-left",-1.23,19.4,64.95,1.43,1.2,.32)
box("arch-right",2.06,19.4,64.95,.61,1.2,.32)
for sign in (-1,1):
    box("ruin-side"+str(sign),sign*2.82,19.2,67.1,.1,1.,3.5)
    for z in (64,69):
        box("column"+str(sign)+"-"+str(z),sign*2.,20.0,z,.67,1.8,.67)
# The courtyard keeps its original walkable footprint and dressing.
box("square",0,-.15,.75,8.6,.15,9.25)
for side in (-1,1):
    box("facade"+str(side),side*8.7,1.,0,.1,1.,8.5)
    box("entrance"+str(side),side*5.5,1.,9.,3.05,1.,.58)
    box("rear-corner"+str(side),side*7.8,1.,-7.5,.9,1.,1.2)
box("rear-gate",0,1.,-8.55,8.6,1.,.1)
box("statue",0,1.65,0,1.15,1.65,1.15)
for i,(x,z,w,d,h) in enumerate([
    (0,3.58,1.48,.53,1.95),(-3.82,.18,.31,2.35,.6),(3.82,.18,.31,2.35,.6),
    (4.65,.14,.42,2.34,.9),(7.78,.14,.42,2.34,.9),(6.42,-.15,.54,.51,1.2),
    (-6.21,.52,.57,.52,1.2),(-6,2.09,.63,.62,1.),(-6.22,6.11,1.34,1.88,1.4),
    (-4.52,-7.3,.23,.23,3.),(4.52,-6.51,.23,.23,3.)]):
    box("town-"+str(i),x,h/2,z,w,h/2,d)

# Place solids at the actual trunk bases and on large rocks beside the trail.
# Low vegetation and loose gravel remain passable.
bounds = {}
blocks = []
for obj in list(entities):
    name = obj["name"]
    tree = name.startswith(("WoodSMTree","WoodSMPine"))
    if not tree and not name.startswith(("WoodSMBoulder","WoodSMRock","WoodSMFALLEN")):
        continue
    tr = obj["transform"]
    x,y,z = tr["position"]
    if not 17 <= z <= 63.5:
        continue
    i = min(92, int((z-17)*2))
    cx,_,width = road[i]
    if abs(cx-x) > width + 4.5:
        continue
    model = obj["components"][0]["data"]["model_path"]
    if model not in bounds:
        mesh,_ = read_mesh(model)
        arrays = [mesh["accessors"][p["attributes"]["POSITION"]] for p in mesh["meshes"][0]["primitives"]]
        bounds[model] = [(min(a["min"][n] for a in arrays), max(a["max"][n] for a in arrays)) for n in range(3)]
    (xmin,xmax),(lo,hi),(zmin,zmax) = bounds[model]
    sx,sy,sz = tr["scale"]
    h = (hi-lo)*sy
    if h < .4:
        continue
    w,d = (xmax-xmin)*sx/2,(zmax-zmin)*sz/2
    if tree:
        w = d = min(.44,max(.12,w*.115))
        h *= .65
    else:
        yaw = tr["rotation"][1]
        c, sn = math.cos(yaw), math.sin(yaw)
        x += (c*sx*(xmin+xmax)+sn*sz*(zmin+zmax))/2
        z += (-sn*sx*(xmin+xmax)+c*sz*(zmin+zmax))/2
        w,d = .74*(abs(c*w)+abs(sn*d)),.74*(abs(sn*w)+abs(c*d))
    bottom = y+lo*sy
    box("prop-"+obj["key"],x,bottom+h/2,z,w,h/2,d)
    if abs(cx-x) < width + w + d*2 + .7:
        rock = name.startswith(('WoodSMBoulder', 'WoodSMRock'))
        blocks.append([x,z,w,d,bottom,bottom+h,rock])

# Bound script work by loading only nearby obstacles in each 4 m section.
bins = []
nearby = []
for i in range(26):
    start = len(nearby)
    nearby.extend(b for b in blocks if i*4-b[3]-.31 <= b[1] <= (i+1)*4+b[3]+.31)
    bins.append((start,len(nearby)))


def table(name, values):
    text = [f"pub const {name}: &[[f32; {len(values[0])}]] = &["]
    for row in values:
        text.append("    ["+", ".join(str(round(float(x),5)) for x in row)+"],")
    return "\n".join(text+["];",""])


code = "// Generated by tools/bake_forest.py. Metres, Y up.\n"
code += table("ROAD",road) + table("BLOCKS",[b[:6] for b in nearby])
code += "pub const ROCK: &[bool] = &[\n"
for i in range(0,len(nearby),12):
    code += "    " + ", ".join(str(b[6]).lower() for b in nearby[i:i+12]) + ",\n"
code += "];\n"
code += "pub const BINS: &[(usize, usize)] = &"+repr(bins)+";\n"
(src/"gameplay/areas/colorless-valley/forest_map.rs").write_text(code,encoding="utf8")
parent_solids(entities)
path.write_text(json.dumps(scene,indent=2,ensure_ascii=False)+"\n",encoding="utf8")
print("samples",len(road),"native solids",sum(o["key"].startswith("forest-solid-") for o in entities),
      "nearby",len(blocks),"max per bin",max(b-a for a,b in bins))

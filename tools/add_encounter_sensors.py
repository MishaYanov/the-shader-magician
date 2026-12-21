"""Attach game-owned perception colliders to the three ordinary Nullborn.

The eye is a script-controlled transform; it needs a separate body probe
because the isolated stride controller lives outside the actual map.
Run after regenerating any of the three area scenes.
"""
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
ASSETS=ROOT/"assets"
PROBE="player-awareness-probe"
PLAYER_LAYER=16384
SENSOR_LAYER=32768
ENCOUNTERS=[
    ("colorless-valley","1157fcff-355f-5dc2-98d9-b43c23e7b758","deer",4.4,8.5),
    ("forgotten-forest","forest-horse","horse",7.,10.),
    ("hollow-mountains","mountain-goat","goat",6.,9.),
]

def read(path):
    return json.loads(path.read_bytes())

def write(path,value):
    path.write_text(json.dumps(value,indent=2,ensure_ascii=False)+"\n",
                    encoding="utf8",newline="\n")

def sphere(key,name,parent,radius,y,sensor):
    return {
        "key":key,"name":name,"parent":parent,
        "transform":{"position":[0,y,0],"rotation":[0,0,0],"scale":[1,1,1]},
        "components":[{
            "id":"collider","schema_version":1,"enabled":True,"data":{
                "kind":"collider","collider":{"kind":"sphere","radius":radius,"offset":[0,0,0],
                   "interaction":{"sensor":sensor,
                       "layers":SENSOR_LAYER if sensor else PLAYER_LAYER,
                       "mask":PLAYER_LAYER if sensor else SENSOR_LAYER}}
            }
        }]
    }

def main():
    manifest=read(ROOT/"project.json")
    allowed=manifest["gameplay_settings"]["objects"]
    for scene,animal,prefix,awareness,chase in ENCOUNTERS:
        path=ASSETS/"scenes"/(scene+".json")
        data=read(path)
        by_key={e["key"]:e for e in data["entities"]}
        assert animal in by_key and "walker" in by_key
        new=[
            sphere(PROBE,"Player awareness probe","walker",0.3,-0.7,False),
            sphere(prefix+"-awareness",f"{prefix.title()} awareness ({awareness:g} m)",animal,awareness,0.9,True),
            sphere(prefix+"-chase",f"{prefix.title()} chase ({chase:g} m)",animal,chase,0.9,True),
        ]
        keys={e["key"] for e in new}
        data["entities"]=[e for e in data["entities"] if e["key"] not in keys]+new
        # A child collider inherits its monster's folder, and its transform.
        members=data.get("organization",{}).get("root_membership",{})
        for e in new:
            members.pop(e["key"],None)
            if e["key"] not in allowed:
                allowed.append(e["key"])
        write(path,data)
        print(f"{scene}: {awareness:g} m awareness, {chase:g} m chase")
    write(ROOT/"project.json",manifest)

if __name__=="__main__":
    main()

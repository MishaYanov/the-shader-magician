import sys,json,subprocess,tempfile
from pathlib import Path
from city_replay import route,pointer
from sanctuary import hold
runner,pkg=sys.argv[1],Path(sys.argv[2])
journey=json.loads((pkg/'assets/journey.json').read_bytes())
project=json.loads((pkg/'project.json').read_bytes())
project['startup_scene_id']=journey['city']
cases={'pickup':{'ignis_unlocked':1},'damage':{'player.hp':80},'jump':{'player.hp':100},'catch':{'city.deaths':1},'redirect':{'city.redirect':1,'city.new':1},'reject':{'city.old':3,'city.new':5,'city.rejected':4},'recover':{'city.solved':1,'city.deaths':0,'city.rejected':4},'solve':{'city.solved':1,'city.burn':0,'city.bull':0,'city.new':6,'city.deaths':0}}
cases['tour']={'city.solved':1,'city.new':6}
cases['book']={'city.book':1,'fps.pose':8,'fps.page':1}
cases['health']={'city.taken':1,'inventory.health':1}
cases['mana']={'city.taken':2,'inventory.mana':1}
cases['airborne']={'city.echo':0,'city.flight':3}
cases['echo']={'city.echo':2,'city.cast':48}
cases['ward']={'city.ward':1,'player.hp':100}
# Same east-arcade cast. Running straight through the flanking charge
# loses the attempt. Taking the hearth detour keeps the old target locked.
cases["listen"] = {"city.bull": 0, "city.goalx": 9100, "city.goalz": 4130}
cases["rush"] = {"city.deaths": 1, "city.new": 0}
cases["commit"] = {"city.bull": 2, "city.goalx": 9100, "city.goalz": 4130,
                   "city.z": 6470, "city.deaths": 0}
# Both routes take one jet and one regeneration tick. A late sidestep
# while the west Echo is still winding up saves the 15 HP bolt.
cases["hold-line"] = {"player.hp": 66, "city.bolt": 0, "city.deaths": 0}
cases["sidestep"] = {"player.hp": 81, "city.bolt": 0, "city.deaths": 0}
for step, hint in (("sprint-cast", 1), ("held-cast", 2), ("far-cast", 3)):
    cases[step] = {"city.cast_hint": hint, "city.flight": 0, "city.cast": 0,
                   "city.target": 0 if step == "far-cast" else 1,
                   "player.mana": 100, "city.new": 0}
cases["fresh-cast"] = {"city.cast_hint": 0, "city.new": 1, "player.mana": 100}
cases["east-bellows"] = {"city.bull": 3, "city.bellows": 98, "city.burn": 0,
                         "city.x": 18980, "city.z": -2110, "city.wind": 0,
                         "city.old": 0, "city.new": 0, "player.hp": 100}
for step in ("bellows", "cross-bellows"):
    cases[step] = {"city.bull": 3, "city.redirect": 0, "city.bx": 9000, "city.bz": -120,
                   "city.new": 0, "city.old": 0, "city.deaths": 0,
                   "city.x": 9100 if step == "bellows" else -9100}
def trace(case):
    if case in ("hold-line", "sidestep"):
        dodge = hold(18, "KeyW", "ShiftLeft") if case == "sidestep" else hold(18)
        return route("damage") + hold(26) + dodge + hold(95)
    if case=='book':return route('pickup')+hold(8,'KeyW')+hold(2,'KeyF')+hold(2,'KeyQ')+hold(3,'KeyD')
    if case in ('health','mana'):return route('pickup')+hold(42,'ShiftLeft','KeyA' if case=='health' else 'KeyD')+hold(53,'ShiftLeft','KeyW')+hold(2,'KeyF')
    if case in ('airborne','echo'):
        keys=pointer(10,-.45)
        return route('pickup')+hold(42,'ShiftLeft','KeyD')+hold(99,'ShiftLeft','KeyW')+hold(75,'ShiftLeft','KeyD')+hold(4,*keys)+hold(10 if case=='airborne' else 13,*keys,'MouseLeft')
    if case=='ward':return route('damage')[:-4]+hold(30,'KeyW','MouseRight')+hold(10,'MouseRight')
    return route(case)
fail=[]
with tempfile.TemporaryDirectory() as tmp:
 path=Path(tmp)
 (path/'project.json').write_text(json.dumps(project))
 for case in sys.argv[3:] or cases:
    actions=trace(case)
    (path/'actions.json').write_text(json.dumps(dict(schema_version=5,actions=[dict(type="command",command=dict(type="start_play"))]+actions)))
    r=subprocess.run([runner,'--project',path/'project.json','--asset-root',pkg/'assets','--replay',path/'actions.json','--budget-ms','150000'],capture_output=True)
    if r.returncode:raise RuntimeError(r.stderr[-1200:])
    report=json.loads(r.stdout)
    v=report["gameplay_values"]
    if case in ("bellows", "cross-bellows"):
        assert 0 < v["city.bellows"] == v["city.delay"] <= 240
    if case == "listen":
        assert v.get("city.search", 0) > 0
    keys='x z bx bz bull search deaths new old rejected burn redirect solved tick offer target'.split()
    print(case,report['camera_runtime']['pose']['position'],v.get('player.hp'),{k:v.get('city.'+k) for k in keys if v.get('city.'+k)},flush=True)
    for k,n in cases[case].items():
        if v.get(k,0)!=n:fail.append((case,k,n,v.get(k)))
assert not fail,fail

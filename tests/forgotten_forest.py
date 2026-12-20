"""Walk into the forest using real inputs against a staged game."""
from pathlib import Path
import sys, tempfile, math, json, subprocess, os
from sanctuary import hold, turn, routes, valley_project
from chroma import solution

def play(engine,pkg,tmp,mode):
    launch=valley_project(pkg/'project.json',tmp)
    cfg=json.loads((pkg/'assets/journey.json').read_bytes())
    if mode not in ('gate','journey','locked'):
        path=Path(launch[1])
        data=json.loads(path.read_bytes())
        data['startup_scene_id']=cfg['forest']
        path.write_text(json.dumps(data))
    if mode in ('gate','journey'):
        shot=routes()['pickup']+turn(.718)+hold(8)+hold(7,'MouseLeft')
        actions=solution(shot)+hold(125,'KeyW','ShiftLeft')+hold(20)
    elif mode=='locked':
        actions=routes()['pickup']+hold(27,'KeyA','ShiftLeft')+hold(190,'KeyW','ShiftLeft')+hold(12)+hold(30,'KeyD','ShiftLeft')+hold(12)+hold(75,'KeyW','ShiftLeft')
    else:actions=[]
    if mode not in ('gate','locked'):
        actions+=hold(435) if mode=='book' else hold(5)+hold(2,'KeyE')+hold(12)
        actions+=hold(2,'KeyF')+hold(10)
        if mode=='book':actions+=hold(2,'KeyQ')+hold(50)
        if mode in ('pass','route','solve','return','roundtrip','journey'):
            x,z,yaw=-4.5,39.35,0.
            for a,b in [
                (-3.25,38),(-3.25,34),(-2.5,31.7),(.8,27.3),(1.52,24.6),(1.1,21.3),(-.2,19.4),
                (-2,18),(-3.2,15.9),(-6,14.7),(-16,13.2),(-20.4,11.6),(-22.4,9.4),
                (-23.8,5),(-23.8,1),(-22.3,-3.7),(-20.3,-5.6),(-19.5,-7.9),(-16,-9.1),
                (-5,-8.3),(-1,-8.8),(2,-10.7),(9.5,-20),(13.5,-22),(18.9,-22.9),
                (19,-24.7),(20,-26.7),(19,-29.6),(16,-32.5),(9,-36.5),(4,-42),(.1,-43.3),
                (-3.8,-42.5),(-4.5,-39.4),(-6.7,-38.15),(-7.8,-37.6)]:
                heading=math.atan2(a-x,z-b)
                ticks=round(math.hypot(a-x,b-z)*60/3.2)
                actions+=turn(math.remainder(heading-yaw,math.tau))+hold(ticks,"KeyW","MouseRight")
                yaw=heading
                x+=math.sin(yaw)*ticks*3.2/60
                z-=math.cos(yaw)*ticks*3.2/60
            actions+=hold(20)+turn(-yaw)+hold(12,"MouseRight")
            if mode=='solve':
                # Reveal a near match first, then retry without leaving the clearing.
                actions+=turn(-.54)+hold(10,'MouseRight')+hold(2,'MouseRight','KeyF')+hold(30)
                actions+=turn(.54)+hold(12,'MouseRight')
            if mode!='route':
                actions+=hold(2,"MouseRight","KeyF")+hold(110)
            if mode=='pass':
                actions+=hold(55,'KeyD')+hold(139,'KeyW')+hold(55,'KeyA')+hold(98,'KeyW')+hold(20)
            atlas=hold(2,"KeyQ")+hold(50)+hold(2,"KeyA")+hold(55)+hold(2,"Enter")+hold(90)
            if mode in ('return','roundtrip','journey'):actions+=atlas
            if mode in ('roundtrip','journey'):actions+=atlas
    replay=Path(tmp)/'route.json'
    replay.write_text(json.dumps(dict(schema_version=5,actions=[dict(type='command',command=dict(type='start_play'))]+actions)))
    proc=subprocess.run([engine,*launch,'--replay',replay,'--budget-ms','180000'],capture_output=True,timeout=210,env=dict(os.environ,TEMP=tmp,TMP=tmp))
    if proc.returncode:raise RuntimeError((proc.stderr[-950:],proc.stdout[:280]))
    r=json.loads(proc.stdout)
    values=r['gameplay_values']
    print(mode,r['camera_runtime']['pose'],{k:v for k,v in values.items() if v and k.startswith(('forest','textura','valley','fps','hud','player','horse','chroma_unlocked'))},flush=True)
    print(r['play_scene_id'],flush=True)
    x,_,z=r['camera_runtime']['pose']['position']
    if mode=='pass':
        assert r['play_scene_id']==cfg['mountains'] and values['mountain.active']==1 and values['forest.solved']==1
        return
    forest=cfg['forest']
    assert r['play_scene_id']==(cfg['new_game'] if mode in ('locked','return') else forest)
    if mode=='locked':
        assert abs(x)<1 and -8.16<z<-8 and not values.get('valley_solved')
        return
    assert values['valley_solved']==values['forest.visited']==1
    if mode=='gate':
        assert values['forest.intro']>0 and values.get('valley.taken')
        return
    assert values['textura_unlocked']==1 and not values.get('forest.intro')
    if mode=='book':
        assert values['forest.book']==1 and values['fps.pose']==8
        return
    assert values['forest.tracings']==7 and not values.get('horse.dead')
    if mode=='route':
        assert values['forest.aim']==16 and values['hud.interact']==2
        return
    assert values['forest.solved']==1 and not values.get('forest.root')
    if mode=='return':
        assert z>106 and not values.get('forest.active')
    if mode in ('roundtrip','journey'):
        assert abs(z-39.35)<.01 and values['forest.active']==1
        assert not values.get('fps.pose')
    if mode=='journey':
        assert values['valley.taken']==2 and values['inventory.mana']>=1
    return r

if __name__=='__main__':
    for mode in sys.argv[4:] or ('locked','gate','book','route','solve','return','journey'):
        with tempfile.TemporaryDirectory(dir=sys.argv[3]) as tmp:
            play(sys.argv[1],Path(sys.argv[2]),tmp,mode)

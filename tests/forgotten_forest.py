"""Walk into the forest using real inputs against a staged game."""
from pathlib import Path
import sys, tempfile, math, json, subprocess, os
from sanctuary import hold, turn, routes, valley_project
from chroma import solution

# Measured from the tree clearing after approaching on foot. The replay uses
# aim deltas and interact edges, never injects state or moves the player.
STANDS = {1: (-4.83, 1.20, -40.24), 2: (-11.75, 1.20, -38.55), 3: (-9.52, 1.20, -38.84)}
SOCKETS = {1: (-7.80, 1.02, -39.43), 2: (-7.80, 1.52, -39.43), 3: (-7.80, 2.02, -39.43)}


def reconstruct(mode, settle=0):
    actions = []
    yaw, pitch = 0., -.085

    def aim(a, p):
        nonlocal yaw, pitch
        actions.append(dict(type="camera_input", yaw_delta=math.remainder(a-yaw, math.tau),
                            pitch_delta=p-pitch, log_distance_delta=0.))
        yaw, pitch = a, p

    def use(position):
        x, y, z = position
        dx, dz = x+7.746, -37.472-z
        aim(math.atan2(dx, dz), math.atan2(y-1.64, math.hypot(dx, dz)))
        actions.extend(hold(10, "MouseRight") + hold(2, "MouseRight", "KeyF") + hold(4, "MouseRight"))
        if settle and position in SOCKETS.values():
            aim(0., -.055)
            actions.extend(hold(settle, "MouseRight"))

    if mode == "bypass":
        for piece in (1, 2, 3):
            use(STANDS[piece])
            use(SOCKETS[piece])
        return actions
    if mode == "center":
        return hold(2, "MouseRight", "KeyF") + hold(5)
    if mode in ("mismatch", "solve", "fast_retry"):
        for piece, socket in ((1, 2), (2, 1), (3, 3)):
            use(STANDS[piece])
            use(SOCKETS[socket])
        if mode == "mismatch":
            return actions
        if mode == "solve":
            actions += hold(2, "KeyQ") + hold(50) + hold(2, "KeyQ") + hold(45)
        # Lift the misplaced circle, trade it for the triangle, then fill
        # the bottom socket. The top diamond stays in place.
        use(SOCKETS[1])
        use(SOCKETS[2])
        use(SOCKETS[1])
    else:
        for piece in (3, 1, 2):
            use(STANDS[piece])
            if mode == "carrying":
                return actions
            use(SOCKETS[piece])
    aim(0., -.085)
    return actions + hold(110)


def route(mode):
    if mode in ('gate','journey','campaign'):
        shot=routes()['pickup']+turn(.718)+hold(8)+hold(7,'MouseLeft')
        actions=solution(shot)+hold(125,'KeyW','ShiftLeft')+hold(20)
    elif mode=='locked':
        actions=routes()['pickup']+hold(27,'KeyA','ShiftLeft')+hold(190,'KeyW','ShiftLeft')+hold(12)+hold(30,'KeyD','ShiftLeft')+hold(12)+hold(75,'KeyW','ShiftLeft')
    else:actions=[]
    if mode not in ('gate','locked'):
        actions+=hold(435) if mode=='book' else hold(5)+hold(2,'KeyE')+hold(12)
        if mode not in ('cabin','unlearned'):
            actions+=hold(2,'KeyF')+hold(10)
        if mode in ('unlearned','wrong_fork','fork','hidden','reveal','paint','release','expired','averted'):
            # Stop at the first fork, facing the actual sensor without holding Textura.
            x,z,yaw=-4.5,39.35,0.
            for a,b in [(-3.25,38),(-3.25,34),(-2.5,31.7),(.8,27.3),(1.52,24.6),(1.1,21.3)]:
                heading=math.atan2(a-x,z-b)
                ticks=round(math.hypot(a-x,b-z)*60/3.2)
                actions+=turn(math.remainder(heading-yaw,math.tau))+hold(ticks,"KeyW")
                yaw=heading
                x+=math.sin(yaw)*ticks*3.2/60
                z-=math.cos(yaw)*ticks*3.2/60
            actions+=hold(20)+turn(-.54-yaw)+hold(12)
            if mode=='averted':
                actions+=turn(math.pi)+hold(10)+hold(32,'MouseRight')
            if mode=='expired':
                actions+=hold(380)
            if mode in ('unlearned','hidden'):
                actions+=hold(2,'MouseLeft')
            if mode in ('reveal','paint','release','wrong_fork'):
                actions+=hold(6,'MouseRight')
            if mode=='wrong_fork':
                # Take the eastern loop after revealing the first trunk.
                actions+=turn(.54)+hold(92,'KeyW')+turn(.9)+hold(39,'KeyW')
                actions+=turn(math.pi/2-.9)+hold(60,'KeyW')+hold(16)
            if mode=='paint':
                actions+=hold(2,'MouseRight','MouseLeft')
            if mode=='release':
                actions+=hold(2,'MouseLeft')
        if mode=='book':actions+=hold(2,'KeyQ')+hold(50)
        if mode in ('continuous','recast','recover','imprint','missed','center','carrying','bypass','pass','pass_left','campaign','behind_tree','fast_retry','concealed_tree','route','mismatch','solve','return','roundtrip','journey'):
            x,z,yaw=-4.5,39.35,0.
            for a,b in [
                (-3.25,38),(-3.25,34),(-2.5,31.7),(.8,27.3),(1.52,24.6),(1.1,21.3),(-.2,19.4),
                (-2,18),(-3.2,15.9),(-6,14.7),(-16,13.2),(-20.4,11.6),(-22.4,9.4),
                (-23.8,5),(-23.8,1),(-22.3,-3.7),(-20.3,-5.6),(-19.5,-7.9),(-16,-9.1),
                (-5,-8.3),(-1,-8.8),(2,-10.7),(9.5,-20),(13.5,-22),(18.9,-22.9),
                (19,-24.7),(20,-26.7),(19,-29.6),(16,-32.5),(9,-36.5),(4,-42),(.1,-43.3),
                # Stay east of the first stand until clear of its stump, then
                # turn across the apron toward the centre of the carving.
                (-3.8,-42.5),(-3.9,-39.4),(-5.5,-38.25),(-7.8,-37.6)]:
                heading=math.atan2(a-x,z-b)
                ticks=round(math.hypot(a-x,b-z)*60/3.2)
                # Read on the move, releasing between posts. Keep the ward up
                # through the horse's lane without needing a break in defense.
                first = a in (1.52, 1.1, -.2, -2) and mode not in ("bypass", "missed")
                horse = a in (-23.8, -22.3, -20.3, -19.5, -16) and b <= 5
                last = a in (13.5, 18.9, 19, 20)
                ward = first or horse or last or mode in ("continuous", "recast")
                keys = ("KeyW", "MouseRight") if ward else ("KeyW",)
                # Follow the recast cue on entering the horse crossing.
                if mode == "recover" and a == -22.3:
                    advance = hold(3, "KeyW") + hold(ticks - 3, *keys)
                elif mode == "recover" and z > 1.1:
                    advance = hold(ticks, "KeyW", "MouseRight")
                else:
                    advance = hold(ticks, *keys)
                actions+=turn(math.remainder(heading-yaw,math.tau))+advance
                yaw=heading
                x+=math.sin(yaw)*ticks*3.2/60
                z-=math.cos(yaw)*ticks*3.2/60
                if mode == 'recast' and a == -23.8 and b == 1:
                    return actions + hold(8, 'MouseRight')
                if mode in ('imprint','missed') and a == -6:
                    return actions + hold(8)
            actions+=hold(20)+turn(-yaw)+hold(12,"MouseRight")
            # Step into the open apron, then angle past the stands. The
            # old straight line squeezed between a stump and the trunk.
            def behind_oak(left=False):
                out,back=('KeyA','KeyD') if left else ('KeyD','KeyA')
                return hold(31,out)+hold(63,out,'KeyW')+hold(88,'KeyW')+hold(75,back)

            if mode=='behind_tree':
                actions+=behind_oak()+hold(18)
                actions+=[dict(type="camera_input",yaw_delta=math.pi,pitch_delta=.085,log_distance_delta=0.)]+hold(10,'MouseRight')+hold(2,'MouseRight','KeyF')
            elif mode=='concealed_tree':
                actions+=hold(5)+hold(2,'KeyF')
            elif mode not in ('route','continuous','recover'):
                actions += reconstruct(mode)
            if mode in ('pass','pass_left','campaign'):
                actions+=behind_oak(mode=='pass_left')+hold(98,'KeyW')+hold(20)
            atlas=hold(2,"KeyQ")+hold(50)+hold(2,"KeyA")+hold(55)+hold(2,"Enter")+hold(90)
            if mode in ('return','roundtrip','journey'):actions+=atlas
            if mode in ('roundtrip','journey'):actions+=atlas
    return actions


def play(engine,pkg,tmp,mode):
    whole = mode == "pilgrimage"
    if whole:
        mode = "campaign"
    launch=valley_project(pkg/'project.json',tmp)
    cfg=json.loads((pkg/'assets/journey.json').read_bytes())
    if mode not in ('gate','journey','campaign','locked'):
        path=Path(launch[1])
        data=json.loads(path.read_bytes())
        data['startup_scene_id']=cfg['forest']
        path.write_text(json.dumps(data))
    actions = route(mode)
    if whole:
        import mountain_route, chapel_route
        actions += mountain_route.route("buttons") + chapel_route.route("solve")
        if json.loads((pkg/"assets/journey.json").read_bytes()).get("caverns"):
            import cavern_route
            actions += hold(50, "KeyW") + hold(40) + cavern_route.route("solve") + hold(100)
        # Use the native game's entrance filter on travel. A raw editor replay
        # retains all transient counters from every prior level.
        Path(os.environ["MAGICIAN_TRACE"]).write_text(json.dumps(actions))
        return
    replay=Path(tmp)/'route.json'
    replay.write_text(json.dumps(dict(schema_version=5,actions=[dict(type='command',command=dict(type='start_play'))]+actions)))
    proc=subprocess.run([engine,*launch,'--replay',replay,'--budget-ms','180000'],capture_output=True,timeout=210,env=dict(os.environ,TEMP=tmp,TMP=tmp))
    if proc.returncode:raise RuntimeError((proc.stderr[-950:],proc.stdout[:280]))
    r=json.loads(proc.stdout)
    values=r['gameplay_values']
    print(mode,r['camera_runtime']['pose'],{k:v for k,v in values.items() if v and k.startswith(('forest','textura','valley','fps','hud','player','horse','chroma_unlocked'))},flush=True)
    print(r['play_scene_id'],flush=True)
    x,_,z=r['camera_runtime']['pose']['position']
    if mode in ('pass','pass_left','campaign'):
        assert values['forest.tracings']==7 and not values.get('horse.dead')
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
    if mode=='cabin':
        assert values['hud.interact']==1 and not values.get('textura_unlocked')
        return
    if mode=='unlearned':
        assert values['forest.aim']&1 and not values.get('forest.marked')
        assert not values.get('forest.guide') and not values.get('forest.lesson')
        return
    assert values['textura_unlocked']==1 and not values.get('forest.intro')
    if mode=='pickup':
        assert values['forest.lesson']>0 and values['forest.original']==1
        return
    if mode=='averted':
        assert values['forest.defend']==1 and values['forest.reveal']==1
        assert not (values.get('forest.aim', 0) & 1)
        assert not values.get('forest.read'), "A mark behind the player must stay unread"
        return
    if mode=='recast':
        assert values['forest.guide']==6 and values['forest.reveal']==2
        assert values['forest.tracings']==1 and values['forest.read']==1
        return
    if mode=='continuous':
        assert values['forest.guide']==2 and values['forest.tracings']==1
        assert values['forest.read']==1 and not values.get('forest.solved')
        return
    if mode=='missed':
        assert values['forest.guide']==-1 and not values.get('forest.tracings')
        return
    if mode=='imprint':
        assert values['forest.tracings']==1 and values['forest.imprint']>0
        assert not values.get('forest.defend')
        return
    if mode in ('fork','hidden','reveal','paint','release','expired'):
        assert not values.get('forest.lesson')
        assert values['forest.aim']&1
        assert values['forest.guide']==(5 if mode in ('reveal','paint','release') else 1)
        assert bool(values.get('forest.marked'))==(mode=='paint')
        assert bool(values.get('forest.reveal'))==(mode in ('reveal','paint'))
        assert bool(values.get('forest.defend'))==(mode in ('reveal','paint'))
        assert not values.get('forest.tracings'), "Seeing the clue should not solve the fork"
        if mode in ('reveal','paint'):
            assert values['forest.read'] & 1
        if mode=='paint':
            assert values['player.mana']==100
        return
    if mode=='wrong_fork':
        assert x>5 and 14<z<16 and values['forest.read']==1
        assert not values.get('forest.tracings')
        return
    if mode=='bypass':
        assert values['forest.guide']==2 and values.get('forest.tracings')==6, 'Keep the later tracings'
        assert not (values.get('forest.read', 0) & 1)
        assert not any(values.get('forest.'+k) for k in ('held','bottom','middle','top','solved'))
        return
    if mode=='mismatch':
        assert [values['forest.'+k] for k in ('bottom','middle','top')]==[2,1,3]
        assert values['forest.reject']>0 and not values.get('forest.solved')
        return
    if mode=='book':
        assert values['forest.book']==1 and values['fps.pose']==8
        return
    assert values['forest.tracings']==7 and not values.get('horse.dead')
    if mode=='center':
        assert values['forest.guide']==2 and not values.get('forest.solved')
        return
    if mode=='carrying':
        assert values['forest.held']==3 and not values.get('forest.solved')
        return
    if mode=='fast_retry':
        assert values['forest.solved']==1 and not values.get('forest.reject')
        return
    if mode=='behind_tree':
        assert z < -43.7 and values['forest.aim']==16 and values['forest.defend']==1
        assert values['forest.guide']==4 and not values.get('forest.reveal')
        assert not values.get('forest.solved') and not values.get('hud.interact')
        return
    if mode=='concealed_tree':
        assert values['forest.guide']==2 and not values.get('forest.reveal')
        assert not values.get('forest.solved') and not values.get('hud.interact')
        return
    if mode in ('route','recover'):
        assert values['forest.guide']==2
        assert values['forest.aim'] & 16 and not values.get('forest.solved')
        return
    assert values['forest.solved']==1 and not values.get('forest.root')
    if mode=='solve':
        assert values['forest.guide']==3
    if mode=='return':
        assert abs(z-68.93)<.1 and not values.get('forest.active')
        assert values['garden.departure']==9 and not values.get('deer.dead')
    if mode in ('roundtrip','journey'):
        assert abs(z-39.35)<.01 and values['forest.active']==1
        assert not values.get('fps.pose')
    if mode=='journey':
        assert values['valley.taken']==2 and values['inventory.mana']>=1
    return r

if __name__=='__main__':
    for mode in sys.argv[4:] or ('locked','gate','cabin','pickup','book','unlearned','wrong_fork','fork','hidden','reveal','paint','release','expired','averted','missed','imprint','recast','continuous','recover','route','center','carrying','bypass','mismatch','solve','return','journey','concealed_tree','pass','pass_left','campaign','behind_tree','fast_retry'):
        with tempfile.TemporaryDirectory(dir=sys.argv[3]) as tmp:
            play(sys.argv[1],Path(sys.argv[2]),tmp,mode)

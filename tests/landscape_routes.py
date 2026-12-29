"""Short, repeatable native camera routes. Run once per export, then replay each file."""
import json
import math
import sys
from pathlib import Path
import chapel_route, cavern_route, city_replay, lake_replay, mountain_route, heart_replay
from sanctuary import hold, turn, routes


def forest():
    actions = hold(5) + hold(2, 'KeyE') + hold(12) + hold(2, 'KeyF') + hold(10)
    x, z, yaw = -4.5, 39.35, 0.
    for a, b in [(-3.25,38), (-3.25,34), (-2.5,31.7), (.8,27.3), (1.52,24.6), (1.1,21.3)]:
        heading = math.atan2(a-x, z-b)
        ticks = round(math.hypot(a-x,b-z)*60/3.2)
        actions += turn(math.remainder(heading-yaw,math.tau)) + hold(ticks,"KeyW")
        yaw = heading
        x += math.sin(yaw)*ticks*3.2/60
        z -= math.cos(yaw)*ticks*3.2/60
    return actions + hold(20) + turn(-.54-yaw) + hold(12) + hold(60,'MouseRight')


def sequences():
    yield 'valley', routes()['pickup'], 1080
    yield 'forest', forest(), 500
    yield 'mountains', mountain_route.route("surface"), 735
    yield 'chapel', chapel_route.route("solve"), 995
    yield 'caverns', cavern_route.route("solve"), 644
    yield 'lake', lake_replay.route(), 610 + lake_replay.INTRO
    yield 'city', city_replay.route(), 635
    yield 'heart', heart_replay.route(), 465


if __name__ == '__main__':
    dest=Path(sys.argv[1])
    dest.mkdir(exist_ok=True,parents=True)
    for name, actions, remaining in sequences():
        steps=[]
        for a in actions:
            if a["type"] == "tick":
                a = dict(a, count=min(a['count'], remaining))
                remaining -= a['count']
            steps.append(a)
            if not remaining:
                break
        (dest/(name+'.json')).write_text(json.dumps(steps),encoding='utf8')
        print(name,sum(a.get('count',0) for a in steps))

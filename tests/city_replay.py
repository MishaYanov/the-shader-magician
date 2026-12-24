"""Eternal City gameplay input traces. Run with the standalone campaign_walk harness."""
import json
import sys
from sanctuary import hold

POINTER = ("ArrowUp", "ArrowDown", "KeyC", "KeyE", "KeyZ", "KeyX",
           "KeyN", "KeyB", "KeyV", "KeyI")
TARGETS = {
    "coal": (0., 6.46), "foundry": (-19., 3.48), "glass": (19., 3.48),
    "clock": (-19., -4.61), "lamp": (19., -4.35), "tower": (0., -6.19),
    "sign": (9., -.12),
}


def pointer(dx, dz):
    ix, iz = round(dx) + 15, round(dz / .8) + 15
    assert 0 <= ix <= 30 and 0 <= iz <= 30
    code = ix | (iz << 5)
    return ["Enter"] + [key for i, key in enumerate(POINTER) if code & (1 << i)]


def route(case="solve"):
    actions = hold(12) + hold(3, "KeyF") + hold(8)
    x, z = 0., 17.

    def run(u, v):
        nonlocal x, z
        assert u == x or v == z
        dx, dz = round((u-x)/.13), round((v-z)/.13)
        if dx or dz:
            key = ("KeyA" if dx < 0 else "KeyD") if dx else ("KeyW" if dz < 0 else "KeyS")
            actions.extend(hold(abs(dx or dz), key, "ShiftLeft"))
            x += .13*dx
            z += .13*dz

    last_cast = -60

    def fire(name):
        nonlocal last_cast
        u, v = TARGETS[name]
        keys = pointer(u-x, v-z)
        # Count travel toward the Ignis cooldown. Drop Shift before firing.
        elapsed = sum(a.get("count", 0) for a in actions)
        settle = max(4, last_cast + 62 - elapsed)
        last_cast = elapsed + settle
        actions.extend(hold(settle, *keys) + hold(3, *keys, "MouseLeft") + hold(10, *keys))

    if case == "pickup":
        return actions
    retry = 0
    if case in ("catch", "tour"):
        # Stand on the western casting point, clear of the fountain.
        run(-5.5, z)
        run(x, 6.46)
        fire("coal")
        if case == "catch":
            return actions + hold(190)
        # The charge catches us at tick 307. Give the new attempt 23 ticks
        # at the entrance before running toward the west grate.
        retry = 307
        actions += hold(retry + 23 - sum(a.get("count", 0) for a in actions))
        x, z = 0., 17.
    if case in ("damage", "jump", "tour"):
        run(-5.5, z)
        run(x, 4.1)
        run(-18.9, z)
        run(x, 1.4)
        # West grate is active on ticks 48 through 83 of each 204 tick cycle.
        elapsed = sum(a.get("count", 0) for a in actions)
        actions += hold(retry + 443-elapsed)
        if case == "jump":
            return actions + hold(3, "KeyW", "ShiftLeft", "Space") + hold(34, "KeyW", "ShiftLeft") + hold(5)
        run(x, -.94)
        actions += hold(10)
        if case == "damage":
            return actions
    reverse = case in ("reject", "recover", "tour")
    if case == "tour":
        run(x, 4.1)
        run(5.46, z)
        fire("sign")
        fire("coal")
        run(-9.1, z)
    else:
        side = -1 if reverse else 1
        run(5.5*side, z)
        run(x, 6.46)
        fire("coal")
        run(x, 4.1)
        run(9.1*side, z)
    if case == "redirect":
        fire("sign")
        return actions + hold(20)
    fire("foundry" if reverse else "glass")
    run(-x, z)
    fire("glass" if reverse else "foundry")
    if not reverse:
        run(-x, z)
    fire("lamp")
    run(-x, z)
    fire("clock")
    if case == "reject":
        return actions
    if case in ("recover", "tour"):
        # After a rejected fire, cross immediately while the bull recovers.
        if case == "tour":
            actions += hold(180)
        run(-x, z)
        fire("coal")
        fire("glass")
        run(-x, z)
        fire("foundry")
        run(-x, z)
        fire("lamp")
        run(-x, z)
        fire("clock")
    run(-6.5, z)
    run(x, -3.5)
    fire("tower")
    return actions + hold(80)


if __name__ == "__main__":
    print(json.dumps(route(*sys.argv[1:])))

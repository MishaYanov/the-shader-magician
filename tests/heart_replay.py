"""Generate 60 Hz input for native campaign_walk, ending at the final page.

Use no argument for a Heart-only recording. Pass the JSON from forgotten_forest.py
pilgrimage to continue that run through Lake, City and Heart.
"""
import json
import sys
from pathlib import Path
from sanctuary import hold


def route():
    actions = hold(10)

    def tap(tick, key):
        rest = tick - sum(a.get("count", 0) for a in actions)
        assert rest >= 0
        if rest:
            actions.extend(hold(rest))
        actions.extend(hold(2, key))

    tap(10, "KeyF")
    # Take the safe route, never firing on the stairs.
    for second, key in zip((2, 8, 10, 12, 15, 17, 19, 21), "ADADDAAD"):
        tap(10 + second * 60, "Key" + key)
    actions += hold(1451-sum(a.get("count",0) for a in actions))+hold(120,"KeyW")
    wheel = 10 + 24 * 60 + 120
    for tick, key in [(336, "Space"), (756, "KeyC"), (1416, "KeyC"), (1956, "Space")]:
        tap(wheel + tick, key)
    # Experiment with erasing a bridge, then cooperate.
    for tick,key in [(2640,"MouseLeft"),(3276,"KeyC"),(4116,"Space"),(5070,"MouseLeft"),
                     (5670,"MouseLeft"),(6036,"KeyC"),(7140,"MouseLeft")]:
        tap(wheel+tick,key)

    # Wait for 3 s of reunion and 7 s at the tree. First miss deliberately,
    # return the aim to centre, then apply a mixed green to the flower.
    tap(wheel + 7140 + 600 + 24, "MouseRight")
    actions += hold(12, "KeyW") + hold(2, "MouseLeft") + hold(25)
    actions += hold(12, "KeyS") + hold(2, "MouseLeft") + hold(560)
    return actions


def from_city():
    # From the tower casting spot (-6.5, -3.5), skirt the fountain to the north,
    # then cross to the east sign and release sprint before interacting.
    return (hold(4, "KeyW", "ShiftLeft") + hold(119, "KeyD", "ShiftLeft")
            + hold(28, "KeyS", "ShiftLeft") + hold(8) + hold(1, "KeyF") + route())


def campaign(pilgrimage):
    import city_replay
    import lake_replay
    return (json.loads(Path(pilgrimage).read_bytes()) + hold(130, "KeyD") + hold(12)
            + lake_replay.route() + city_replay.route() + from_city())


if __name__ == "__main__":
    print(json.dumps(campaign(sys.argv[1]) if len(sys.argv) > 1 else route()))

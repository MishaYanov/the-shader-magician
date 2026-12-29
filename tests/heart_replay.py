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

    def tap(tick, *keys):
        rest = tick - sum(a.get("count", 0) for a in actions)
        assert rest >= 0
        if rest:
            actions.extend(hold(rest))
        actions.extend(hold(2, *keys))

    tap(10, "KeyF")
    # Take the safe route, never firing on the stairs.
    for second, key in zip((2, 8, 10, 12, 15, 17, 19, 21), "ADADDAAD"):
        tap(10 + second * 60, "Key" + key)
    landing = 10 + 24 * 60
    actions += hold(landing + 1 - sum(a.get("count", 0) for a in actions))
    actions += hold(120, "KeyW")
    duet = landing + 120
    # Null handles the obstacles, the upper magician starts each spell,
    # then let the prism draw our bridge and remove only the dark film.
    for tick, *keys in [
        (3 * 60 - 24, "Space"),
        (6 * 60 - 24, "KeyC"),
        (10 * 60 - 24, "Space"),
        (13 * 60 - 24, "KeyC"),
        (15 * 60 + 30, "KeyW"),
        (17 * 60 + 30, "MouseRight"),
        (24 * 60 + 30 - 24, "KeyC"),
        (28 * 60 + 30 - 24, "Space"),
        (32 * 60 + 30, "KeyS"),
        (34 * 60 + 30, "MouseLeft"),
        (39 * 60 - 24, "Space"),
        (42 * 60 - 24, "KeyC"),
        (45 * 60, "KeyW"),
        (46 * 60 + 30, "MouseLeft"),
    ]:
        tap(duet + tick, *keys)
    reunion = duet + 48 * 60

    # Wait for 3 s of reunion and 7 s at the tree. First miss deliberately,
    # return the aim to centre, then apply a mixed green to the flower.
    tap(reunion + 600 + 24, "MouseRight")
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

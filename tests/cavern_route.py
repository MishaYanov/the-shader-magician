"""Replay the standalone Crystal Caverns at 60 Hz with only keyboard events."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from sanctuary import hold

CASES = ("blue-stop", "blue-tap", "blue-pass", "purple-stop", "purple-pass", "gates",
         "pickup", "duck", "jump", "hover", "journal", "sandglass", "capture", "late", "solve", "stairs", "atlas")


def route(case):
    if case == "atlas":
        return (route("solve") + hold(2,"KeyQ") + hold(8) + hold(2,"KeyA")
                + hold(6) + hold(2,"Enter") + hold(100))
    right, shift = "KeyD", "ShiftLeft"
    events = hold(4) + hold(53, right) + hold(7) + hold(2, "KeyF") + hold(6)
    if case == "pickup":
        return events
    if case == "duck":
        return events + hold(10, "KeyC")
    if case == "jump":
        return events + hold(2, "Space") + hold(15)
    if case in ("blue-stop", "blue-tap", "blue-pass", "purple-stop", "purple-pass", "gates"):
        # First walk against the stripes. A momentary hover gets us inside,
        # but the next walking step closes the wall and sends us back.
        events += hold(112, right)
        if case == "blue-stop":
            return events
        events += hold(9, right, shift) + hold(32, right)
        if case == "blue-tap":
            return events
        events += hold(24, right, shift)
        if case == "blue-pass":
            return events
        events += hold(93, right) + hold(44, right, shift)
        if case == "purple-stop":
            return events
        events += hold(43, right)
        if case == "purple-pass":
            return events
        return events + hold(28, right, shift) + hold(60, shift)
    # Cross the solid blue wall in Velora. Release before the striped floor,
    # walk across and through the violet wall, then change mode on basalt.
    pickup = events.copy()
    events += hold(44, right, shift)
    if case == "sandglass":
        # Stop on the first basalt landing. A long look at the hourglass
        # and a delayed pickup must both be safe before the purple wall.
        return events + hold(113, right) + hold(180) + hold(2, "KeyF") + hold(180)
    events += hold(175, right)
    if case in ("hover", "journal"):
        events += hold(31, right, shift) + hold(20, shift)
        if case == "journal":
            # Releasing Shift to read or closing Q must not drop the magician.
            events += hold(2, "KeyQ") + hold(58) + hold(2, "KeyQ") + hold(58)
        return events
    if case == "capture":
        return events + hold(90, right, shift) + hold(210)
    # Key changes in 60 Hz ticks after the pickup. Coordinates come from
    # the side view: 26 wakes the giant, 99 the climber, 191 the tunneler.
    events = pickup
    # Stay in Velora over the first climber ridge and diamond bridge.
    # Walk through both violet gates, clearing the second ridge on foot.
    switches = [(26,61),(217,285),(371,402),(654,749),(1078,1431),
                (2038,2145),(2525,2752),(3067,3185),(3544,3643),(3770,3895)]
    jumps = [787,1293,1725,2608,3199,3501]
    end = 2590 if case == "late" else 3895
    cuts = {0,end}
    for t in switches + [(t,t+4) for t in jumps]:
        cuts.update(i for i in t if i < end)
    ordered = sorted(cuts)
    for start,stop in zip(ordered,ordered[1:]):
        keys = [right]
        if any(a<=start<b for a,b in switches):
            keys.append(shift)
        if start in jumps:
            keys.append("Space")
        events += hold(stop-start,*keys)
    events += hold(220 if case=="late" else 105)
    if case == "stairs":
        events += hold(327,"KeyA") + hold(24)
    return events


def play(engine, pkg, tmp, case):
    data = json.loads((pkg / "project.json").read_bytes())
    data["startup_scene_id"] = next(
        s["id"] for s in data["scenes"]
        if s["asset_path"] == "scenes/crystal-caverns.json"
    )
    local = Path(tmp) / "project.json"
    local.write_text(json.dumps(data))
    replay = Path(tmp) / "route.json"
    actions = [dict(type="command", command=dict(type="start_play"))] + route(case)
    replay.write_text(json.dumps(dict(schema_version=5, actions=actions)))
    proc = subprocess.run(
        [engine, "--project", local, "--asset-root", pkg / "assets",
         "--replay", replay, "--budget-ms", "180000"],
        capture_output=True, timeout=210, env=dict(os.environ, TEMP=tmp, TMP=tmp),
    )
    if proc.returncode:
        raise RuntimeError((proc.stderr[-950:], proc.stdout[:280]))
    report = json.loads(proc.stdout)
    values = report["gameplay_values"]
    assert len(values) <= 128, len(values)
    print(case, len(values), {k: v for k, v in values.items()
                 if k.startswith(("cav", "velora", "fps.page", "player.mana"))}, flush=True)
    if case == "atlas":
        chapel = next(s["id"] for s in data["scenes"] if s["asset_path"]=="scenes/chapel-of-light.json")
        assert report["play_scene_id"] == chapel
        assert values.get("caverns.solved")==1 and not values.get("caverns.active")
        return
    assert report["play_scene_id"] == data["startup_scene_id"]
    assert values["velora.unlocked"] == 1
    assert values.get("caverns.deaths", 0) == int(case in ("capture", "late"))
    assert values.get("caverns.solved", 0) == int(case in ("solve", "stairs"))
    x = values["cav.x"]
    camera = report["camera_runtime"]["pose"]["position"]
    assert abs(camera[0] - (x+values["cav.lead"])/1000) < 0.1, camera
    y = values.get("cav.y", 0)
    if case == "jump":
        assert y > 750 and not values.get("cav.ground")
        return
    assert values["cav.ground"] == 1
    if case in ("blue-stop", "blue-tap", "purple-stop"):
        purple = case == "purple-stop"
        assert x == (15660 if purple else 6660)
        assert values.get("cav.gate") == (2 if purple else 1)
        assert bool(values.get("cav.hover")) == purple
        assert not values.get("cav.vx")
    elif case in ("blue-pass", "purple-pass"):
        assert (8500 < x < 10000 if case == "blue-pass" else 17420 < x < 19000)
        assert not values.get("cav.gate")
    elif case == "gates":
        assert 19000 < x < 24000 and values.get("cav.hover")
    elif case == "duck":
        assert values["cav.duck"] == 1
    elif case in ("hover", "journal"):
        assert 19000 < x < 24000 and y > 30 and values["cav.hover"]
        assert not values.get("cav.vx")
        # Holding Shift (including under the journal) does not re-trigger contact.
        assert 19000 <= values["cav.chimex"] < 19125 and values.get("cav.chimey", 0) >= 0
        assert values["cav.tick"] - values["cav.chime"] >= 20
    elif case == "sandglass":
        assert 14000 < x < 15660 and not values.get("cav.phase")
        assert values.get("caverns.hourglass") == 1 and not values.get("cav.offer")
    elif case == "stairs":
        assert x < 278000 and abs(y) < 50 and not values.get("cav.phase")
    elif case in ("capture","late"):
        assert abs(x - 1000) < 50 and not values.get("cav.phase")
        assert values["player.mana"] == 100
        assert not values.get("cav.chime")
    elif case == "solve":
        assert x >= 290000 and abs(y + 4000) < 50
        assert 278000 < values["cav.chimex"] < 290000 and values["cav.chimey"] <= -3900
    else:
        assert 3000 < x < 5000


if __name__ == "__main__":
    for case in sys.argv[3:] or CASES:
        with tempfile.TemporaryDirectory() as tmp:
            play(sys.argv[1], Path(sys.argv[2]).resolve(), tmp, case)

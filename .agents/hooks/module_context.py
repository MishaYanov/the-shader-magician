"""Supply a bounded selection of live project notes before each user turn."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
AREAS = {
    "01": ("M2", "valley village chroma painting sanctuary courtyard"),
    "02": ("M4", "forest textura"),
    "03": ("M4", "mountains terra"),
    "04": ("M4", "sunless chapel lumina"),
    "05": ("M5", "cavern caverns velora"),
    "06": ("M5", "lake specula"),
    "07": ("M5", "city ignis"),
    "08": ("M6", "heart finale reunion"),
}
TOPICS = {
    "M0": "assets asset import foundation catalog",
    "M1": "tutorial sanctuary movement locomotion walking crouch sprint jump beam camera staff grimoire fps",
    "M2": "bench seal seals halo bucket garden deer",
    "M3": "spell spells combat creatures nullborn monster monsters potions revive",
    "M4": "", "M5": "", "M6": "ending endings boss",
    "M7": "menu menus credits settings postgame",
    "M8": "release export package shipping",
}
NOTES = ["assets", "controls", "interaction", "spells", "world", "third-person-views",
         "finale", "menu", "performance"]


def tokens(prompt):
    return set(re.findall(r"[a-z0-9]+", prompt.lower()))


def area_for(prompt):
    words = tokens(prompt)
    if "dark mirror" in prompt.lower():
        return "08"
    return next((n for n, (_, hints) in AREAS.items() if words.intersection(hints.split())), "")


def route(prompt, previous):
    words = tokens(prompt)
    explicit = [m for m in TOPICS if m.lower() in words]
    if explicit:
        return explicit[:2]
    area = area_for(prompt)
    found = [m for m, hints in TOPICS.items() if words.intersection(hints.split())]
    if area:
        primary = AREAS[area][0]
        if primary not in found:
            found.insert(1 if "M1" in found else 0, primary)
    return found[:2] or previous


def read(path):
    try:
        return (ROOT / path).read_text(encoding="utf-8-sig")
    except OSError:
        return "Missing file " + str(path)


def brief(focus, prompt, area=""):
    area = area or area_for(prompt)
    lines = [
        "Shader Magician. Game-only scope. Never edit the engine, installed Editor or bundled Player. Keep all work and outputs in this game. Report missing engine capabilities here. Inferred context only. Check AGENTS.md, .design/scope-freeze.md, "
        "implementation/README.md and implementation/progress/dependencies.md before edits. "
        "Read the full matching briefs. Follow implementation/agent-coordination.md. "
        "On requested team work assign bounded paths to contributors and independent verification. "
        "After material work or a blocker record results, skipped checks and next step in the board "
        "and corresponding work log. Questions alone do not require changes.",
    ]
    board = read("implementation/progress/README.md").splitlines()
    rows = [x for x in board if x.startswith("| [M") and
            (not focus or any(f"[{m}]" in x for m in focus))]
    lines.extend(rows)
    if not focus:
        lines.append(read(".design/next-steps.md")[:900])
    for m in focus:
        choices = [n for n, (mid, _) in AREAS.items() if mid == m]
        if m == "M1" and "M2" not in focus:
            choices = ["01"]
        if choices:
            selected = [area] if area in choices else choices
            for n in selected:
                for f in sorted((ROOT / ".design/structure/areas").glob(n+"-*.md")):
                    body = read(f)
                    if n == "01" and "## Road to the village" in body:
                        body = body[body.index("## Road to the village"):]
                    lines.extend([f.name, body[:900//len(selected)]])
        note = ".design/structure/" + NOTES[int(m[1])] + ".md"
        lines.extend([note, read(note)[:330]])
        for f in sorted((ROOT / "implementation/engine").glob(m.lower()+"-*.md")):
            lines.extend([f.name, read(f)[:850]])
        log = "implementation/progress/"+m+".md"
        body = read(log).partition("## Work log")[2]
        lines.extend([log, body[body.find("### "):][:500] if "### " in body else "No logged work yet."])
    return "\n".join(lines)[:7000]


def main():
    event = json.load(sys.stdin)
    if event.get("hook_event_name") != "UserPromptSubmit":
        return
    prompt = event.get("prompt", "")
    previous, area = [], ""
    cache = None
    # Remember only milestone and area IDs. Never persist the user's prompt.
    if event.get("session_id"):
        try:
            gitdir = subprocess.check_output(["git", "rev-parse", "--absolute-git-dir"],
                                             cwd=ROOT, timeout=2).decode().strip()
            key = hashlib.sha256(event["session_id"].encode()).hexdigest()
            cache = Path(gitdir) / "shader-context" / (key + ".json")
            data = json.loads(cache.read_bytes())
            previous = [m for m in data["focus"] if m in TOPICS][:2]
            area = data["area"] if data["area"] in AREAS else ""
        except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError):
            pass
    focus = route(prompt, previous)
    area = area_for(prompt) or (area if focus == previous else "")
    if cache and focus:
        try:
            cache.parent.mkdir(exist_ok=True)
            cache.write_text(json.dumps(dict(focus=focus, area=area)), encoding="utf-8")
        except OSError:
            pass
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "UserPromptSubmit",
                                             "additionalContext": brief(focus, prompt, area)}}))


if __name__ == "__main__":
    main()

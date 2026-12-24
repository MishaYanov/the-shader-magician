"""Read-only Codex hooks and staged project validation for The Shader Magician."""
import hashlib
import json
import posixpath
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[2]
CATALOG = "assets/asset-catalog.json"
LOCAL = {".engine-draft-recovery.json", "assets/.engine-asset-catalog.lock"}
SKIP = (".idea/", ".vs/", "build/", "exports/", "target/")
GUARDED = re.compile(
    r"(?i)(?:\.engine-draft-recovery\.json|\.engine-asset-catalog\.lock|"
    r"assets/(?:asset-catalog\.json|world-[^/]*\.(?:png|glb)|terrain-[^/]*\.terrain-tile)|"
    r"authoring/world-revisions/|d:/coding/game engine/)"
)
WRITE = re.compile(
    r"(?i)\b(?:(?:set|add|out|clear)-content|out-file|(?:remove|copy|move|rename|new)-item"
    r"|writeall\w+|write_\w+|unlink|rm|del|mv|cp|tee|remove|erase)\b|(?<![0-9])>{1,2}(?!&)"
)


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def file_list(*args):
    return set(git(*args, "-z").decode().split("\0")) - {""}


# Referenced by the shared catalog, licensed for local use separately.
PRIVATE_ASSET = re.compile(
    r"assets/models/forgotten-forest/(?:Bark|Bay|Earth|OldOak|Roots|Shortcut|Stump|Waypost|Memory1|Memory2|Memory3|Memory13|Memory31)\.glb|"
    r"assets/(?:models/(?:caverns|chapel|city|encounters|gardens|heart|lake|null_animals|creatures|forestwalk|hollow-mountains|stillwind|tutorial|valley)/[\w.-]+\.glb|audio/magician/[\w.-]+\.wav)",
    re.IGNORECASE,
)


def ignored(name):
    p = name.lower()
    return (p in LOCAL or p.startswith(SKIP) or "__pycache__" in p.split("/")
            or Path(p).name in {".ds_store", "thumbs.db"} or p.endswith((".pyc", ".pyo")))


def check(staged=False):
    problems = []
    if staged:
        names = file_list("ls-files", "--cached")
        added = file_list("diff", "--cached", "--name-only", "--diff-filter=ACMR")
        problems.extend("Local file staged: " + p for p in sorted(added) if ignored(p))
    else:
        names = file_list("ls-files", "--cached", "--others", "--exclude-standard")
        names = {p for p in names if not ignored(p) and (ROOT / p).is_file()
                 and (ROOT / p).resolve().is_relative_to(ROOT)}

    def read(name):
        if staged:
            return git("cat-file", "blob", ":" + name)
        return (ROOT / name).read_bytes()

    def missing(name, source):
        if name not in names:
            problems.append(f"{source} needs {name}")
            return True
        return False

    for name in sorted(names):
        if PRIVATE_ASSET.fullmatch(name):
            problems.append(f"Private asset must stay outside Git: {name}")

    docs = {}
    for name in sorted(names):
        if name.endswith(".json") and (name == "project.json" or
                name.startswith(("assets/", "authoring/", ".codex/"))):
            try:
                docs[name] = json.loads(read(name).decode("utf-8-sig"))
            except ValueError as exc:
                problems.append(f"{name}: {exc}")
        elif name.startswith(".design/") and name.endswith(".md"):
            body = re.sub(r"\x60{3}.*?\x60{3}", "", read(name).decode("utf-8-sig"), flags=re.S)
            for link in re.findall(r"\]\(([^)]+)\)", body):
                path = unquote(link.partition("#")[0])
                if path and not re.match(r"(?:[a-zA-Z]+:|/)", path):
                    missing(posixpath.normpath(posixpath.join(posixpath.dirname(name), path)), name)

    for name, field, ref in (("project.json", "scenes", "asset_path"),
                             (CATALOG, "assets", "path")):
        if missing(name, "Game") or name not in docs:
            continue
        data = docs[name]
        if not isinstance(data, dict) or not isinstance(data.get(field), list):
            problems.append(f"{name}: expected a {field} array")
            continue
        ids = set()
        for row in data[field]:
            if not isinstance(row, dict) or any(not isinstance(row.get(k), str)
                                                or not row[k] for k in ("id", ref)):
                problems.append(f"{name}: missing id or {ref}")
                continue
            if row["id"] in ids:
                problems.append(f"{name}: duplicate id {row['id']}")
            ids.add(row["id"])
            path = "assets/" + row[ref]
            if name == CATALOG and PRIVATE_ASSET.fullmatch(path):
                local = ROOT / path
                if not local.resolve().is_relative_to(ROOT) or not local.is_file():
                    problems.append(f"Private asset required locally: {path}")
                elif (row.get("bytes") != local.stat().st_size or
                      row.get("fingerprint") != hashlib.sha256(local.read_bytes()).hexdigest()):
                    problems.append(f"Local asset disagrees with catalog: {path}")
                continue
            if missing(path, name):
                continue
            if name == CATALOG and staged:
                content = read(path)
                if (row.get("bytes", len(content)) != len(content)
                        or ("fingerprint" in row and row["fingerprint"] != hashlib.sha256(content).hexdigest())):
                    problems.append(f"Staged bytes disagree with catalog: {path}")
        if name == "project.json" and data.get("startup_scene_id") not in list(ids):
            problems.append("project.json: startup_scene_id does not match a scene")
    return problems


def protected(event, cmd):
    if event["tool_name"] == "apply_patch":
        for item in re.findall(r"^\*\*\* (?:Add File|Update File|Delete File|Move to): (.+)$",
                               cmd, re.M):
            path = (Path(event["cwd"]) / item.strip()).resolve()
            if not path.is_relative_to(ROOT) or GUARDED.search(path.as_posix()):
                return True
    else:
        text = cmd.replace("\\", "/")
        return bool(WRITE.search(text) and GUARDED.search(text))
    return False


def respond(event):
    kind = event["hook_event_name"]
    out = {"hookEventName": kind}
    payload = event.get("tool_input") or {}
    cmd = payload if isinstance(payload, str) else (
        payload.get("command") or payload.get("cmd") or payload.get("patch") or payload.get("input") or "")
    if kind == "SessionStart":
        plan = ROOT / ".design/next-steps.md"
        topics = re.findall(r"^## (.+)$", plan.read_text(encoding="utf-8"), re.M) if plan.exists() else []
        status = git("--no-optional-locks", "status", "--short", "--branch").decode()
        out["additionalContext"] = (
            "The Shader Magician. Game-only scope. Never edit the engine, installed Editor or bundled Player. Keep all work and outputs in this game. Report missing engine capabilities here. See .design/README.md and .design/next-steps.md. "
            "Design topics: " + " | ".join(topics[:6]) + "\nGit snapshot:\n" + status[:900])
    elif kind == "PreToolUse":
        if not protected(event, cmd):
            return {}
        out.update(permissionDecision="deny", permissionDecisionReason=(
            "Protect the game workspace, Editor recovery, locks and generated assets. "
            "Use the Editor for generated data. Never edit the engine for game tasks."))
    elif kind == "PostToolUse":
        if event["tool_name"] == "Bash" and not WRITE.search(cmd):
            return {}
        errors = check()
        if not errors:
            return {}
        out["additionalContext"] = "Project check:\n" + "\n".join(errors[:6])
    elif kind == "Stop":
        if not event.get("stop_hook_active") and check():
            return {"decision": "block", "reason": (
                "Project validation found issues. Run python -B .agents/hooks/project_hooks.py check. "
                "Fix only issues in scope or report unrelated findings. Do not change unrelated files.")}
        return {}
    else:
        return {}
    return {"hookSpecificOutput": out}


if __name__ == "__main__":
    if len(sys.argv) == 1:
        print(json.dumps(respond(json.load(sys.stdin.buffer))))
    elif sys.argv[1:] in (["check"], ["staged"]):
        errors = check(staged=sys.argv[1] == "staged")
        if errors:
            print("\n".join(errors[:20]), file=sys.stderr)
            sys.exit(1)
    else:
        sys.exit("Expected check or staged")

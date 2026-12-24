"""Check or refresh the flat Rust directory read by the editor and player compiler."""
import argparse
from pathlib import Path
from shutil import copyfile

ROOT = Path(__file__).resolve().parents[1]


def sync(project, *, write=False):
    source = project / "gameplay"
    output = project / "assets/gameplay"
    # A cataloged object script compiles independently of the campaign module.
    rotor = source / "areas/colorless-valley/restoration.rs"
    modules = {}
    for path in sorted(source.rglob("*.rs")):
        if path == rotor:
            continue
        if path.name in modules:
            raise ValueError(f"Duplicate gameplay module {path} and {modules[path.name]}")
        modules[path.name] = path
    if not {"main.rs", "chapters.rs"} <= modules.keys() or len(modules) > 64:
        raise ValueError("Gameplay requires main.rs and chapters.rs within the 64-file compiler limit")
    extra = {p.name for p in output.glob("*.rs")} - modules.keys()
    if extra:
        raise ValueError(f"Review unowned files in assets/gameplay before syncing: {sorted(extra)}")
    changes = []
    pairs = [(path, output / name) for name, path in modules.items()]
    asset = project / "assets/scripts/valley.rs"
    if rotor.exists() or asset.exists():
        if not rotor.is_file():
            raise ValueError(f"Missing restoration source: {rotor}")
        pairs.append((rotor, asset))
    for path, target in pairs:
        if target.is_symlink() or not target.resolve().is_relative_to(project.resolve()):
            raise ValueError(f"Unsafe gameplay destination {target}")
        if not target.exists() or path.read_bytes() != target.read_bytes():
            changes.append((path, target))
    if changes and not write:
        paths = ", ".join(str(path.relative_to(project)) for path, _ in changes)
        raise ValueError(f"Gameplay out of sync: {paths}. Review differences, then run python -B tools/sync_gameplay.py --write")
    if changes:
        output.mkdir(exist_ok=True)
        for path, target in changes:
            copyfile(path, target)
    return len(changes)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="Replace divergent editor copies using gameplay/ sources")
    args = parser.parse_args()
    try:
        print(f"Gameplay synchronized, {sync(ROOT, write=args.write)} files refreshed.")
    except ValueError as error:
        parser.error(str(error))

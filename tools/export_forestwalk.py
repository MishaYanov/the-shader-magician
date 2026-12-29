"""Export a new ForestWalk playtest into an unused destination with its own save slot."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import uuid
import tempfile

from null_animals import package as null_animals
from chapter_selection import BuildPlan, CHAPTERS
import cover_export


def isolate(package, base_id):
    manifest = package / "project.json"
    data = json.loads(manifest.read_bytes())
    settings = data["gameplay_settings"]
    if settings.get("save_id") != base_id or not (package / "game.exe").is_file():
        raise ValueError("Expected a newly exported Shader Magician player")
    settings["save_id"] = f"{base_id}_{uuid.uuid4().hex}"
    temp = manifest.with_suffix(".json.new")
    with temp.open("x", encoding="utf-8") as f:
        json.dump(data, f, indent=2, ensure_ascii=False)
        f.write("\n")
    temp.replace(manifest)
    print(f"New player profile {settings['save_id']}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("compiler", nargs="?", type=Path)
    parser.add_argument("destination", nargs="?", type=Path)
    parser.add_argument("--project", type=Path,
                        default=Path(__file__).resolve().parents[1] / "project.json")
    parser.add_argument("--host", type=Path, help="Game-owned release executable")
    parser.add_argument("--release", action="store_true", help="Keep the stable save slot")
    parser.add_argument("--levels", nargs="+", choices=CHAPTERS, help="Default: full campaign")
    parser.add_argument("--start", choices=CHAPTERS, help="Default: earliest included chapter")
    parser.add_argument("--dry-run", action="store_true", help="Validate and list content without exporting")
    args = parser.parse_args()
    try:
        plan = BuildPlan(args.project.resolve(strict=True), args.levels, args.start, args.release)
        plan.describe()
        if args.dry_run:
            return
        if args.compiler is None or args.destination is None:
            parser.error("Provide a compiler and destination to build")
        destination = args.destination.resolve()
        package = destination / plan.project["name"]
        if package.exists() or package.parent != destination:
            parser.error("Choose an unused package destination")
        host = (args.host or args.compiler.parent / "shader-magician.exe").resolve(strict=True)
        if host.name.lower() != "shader-magician.exe":
            parser.error("Build native/Cargo.toml first. This game needs its own host.")
        destination.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=destination, prefix="chapters-") as temp:
            root = Path(temp)
            source, stage = root / "input", root / "stage"
            source.mkdir()
            stage.mkdir()
            manifest = plan.materialize(source)
            subprocess.run([args.compiler.resolve(strict=True), "--stage", manifest, stage], check=True)
            staged = stage / package.name
            plan.verify(staged)
            cover_export.check(staged)
            null_animals.stage(plan, staged)
            shutil.copyfile(source / "assets/journey.json", staged / "assets/journey.json")
            shutil.copyfile(host, staged / "game.exe")
            if not args.release:
                isolate(staged, "shader_magician")
            # Virus scanning can briefly hold the freshly copied player open.
            # Never replace another build or retry other staging failures.
            for attempt in range(7):
                try:
                    staged.rename(package)
                    break
                except PermissionError:
                    if package.exists() or attempt == 6:
                        raise
                    import time
                    time.sleep(0.1 * (attempt + 1))
        print("Published", package)
    except (OSError, KeyError, ValueError, subprocess.CalledProcessError) as exc:
        parser.error(str(exc))


if __name__ == "__main__":
    main()

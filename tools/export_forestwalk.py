"""Export a new ForestWalk playtest into an unused destination with its own save slot."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import uuid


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
    parser.add_argument("compiler", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--project", type=Path,
                        default=Path(__file__).resolve().parents[1] / "project.json")
    parser.add_argument("--host", type=Path, help="Game-owned release executable")
    parser.add_argument("--release", action="store_true", help="Keep the stable save slot")
    args = parser.parse_args()
    manifest = args.project.resolve(strict=True)
    project = json.loads(manifest.read_bytes())
    package = args.destination.resolve() / project["name"]
    if package.exists() or package.parent != args.destination.resolve():
        parser.error("Choose an unused package destination")
    host = (args.host or args.compiler.parent / "shader-magician.exe").resolve(strict=True)
    if host.name.lower() != "shader-magician.exe":
        parser.error("Build native/Cargo.toml first. This game needs its own host.")
    config = (manifest.parent / "assets" / "journey.json").read_bytes()
    if len(config) > 32768 or json.loads(config)["title"] != project["name"]:
        parser.error("Invalid game presentation configuration")
    args.destination.mkdir(parents=True, exist_ok=True)
    subprocess.run([args.compiler.resolve(strict=True), "--stage", manifest,
                    args.destination.resolve()], check=True)
    # Stock tools own scene compilation. The game owns its runtime and extra assets.
    (package / "assets" / "journey.json").write_bytes(config)
    shutil.copyfile(host, package / "game.exe")
    if not args.release:
        isolate(package, "shader_magician")


if __name__ == "__main__":
    main()

"""Resolve the playable chapter set before the engine sees the source project."""
import hashlib
import json
from pathlib import Path
import shutil

from sync_gameplay import sync


# The order defines the START ordinal consumed by gameplay. Never reorder.
CHAPTERS = {
    "valley": ("colorless-valley", "valley-retry"),
    "forest": ("forgotten-forest", "forest-retry"),
    "mountains": ("hollow-mountains", "mountain-retry"),
    "chapel": ("chapel-of-light", "chapel-retry"),
    "caverns": ("crystal-caverns", None),  # Capture resets in place.
    "lake": ("mirror-lake", None),  # Falls restore safe footing locally.
    "city": ("eternal-city", None),
    "heart": ("heart-of-creation", None),
}


def encode(data):
    return (json.dumps(data, ensure_ascii=False, indent=2) + "\n").encode()


def resolve(root, path):
    source = (root / path).resolve(strict=True)
    if not source.is_relative_to(root) or Path(path).is_absolute() or ".." in Path(path).parts:
        raise ValueError(f"Invalid asset path {path}")
    return source


def references(node):
    """Collect direct references to catalog assets, including nested material bindings."""
    if isinstance(node, list):
        for child in node:
            yield from references(child)
    elif isinstance(node, dict):
        if node.get("kind") == "audio_source":
            clip = node.get("settings", {}).get("clip")
            if clip:
                yield clip["asset"], None
        if node.get("sprite_asset_id"):
            yield node["sprite_asset_id"], None
        if "asset_id" in node:
            yield node["asset_id"], node.get("model_path")
        if "script_id" in node and node["script_id"].startswith("asset."):
            yield node["script_id"][6:], None
        for child in node.values():
            yield from references(child)


class BuildPlan:
    def __init__(self, manifest, levels=None, start=None, release=False):
        sync(manifest.parent)
        self.root = manifest.parent / "assets"
        self.project = project = json.loads(manifest.read_bytes())
        self.config = cfg = json.loads((self.root / "journey.json").read_bytes())
        if cfg["title"] != project["name"] or len(encode(cfg)) > 32768:
            raise ValueError("Invalid game presentation configuration")
        by_path = {s["asset_path"]: s["id"] for s in project["scenes"]}
        available = {name: by_path[f"scenes/{level}.json"]
                     for name, (level, _) in CHAPTERS.items()
                     if f"scenes/{level}.json" in by_path}
        if set(available.values()) != set(cfg["levels"]):
            raise ValueError("Project chapters and journey destinations disagree")
        chosen = set(available if levels is None else levels)
        if not chosen or chosen - available.keys():
            raise ValueError(f"Unavailable chapter selection {sorted(chosen)}")
        self.selected = {k: v for k, v in available.items() if k in chosen}
        self.start = start or next(iter(self.selected))
        if self.start not in chosen:
            raise ValueError("Starting chapter must be included")
        full = chosen == available.keys()
        if release and (not full or self.start != "valley"):
            raise ValueError("Release builds require the full campaign starting at the Valley")
        keep = {project["startup_scene_id"], cfg["restored_title"]}
        for key, (_, retry) in CHAPTERS.items():
            if key in chosen:
                cfg[key] = available[key]
                keep.add(available[key])
                if retry:
                    keep.add(by_path[f"scenes/{retry}.json"])
            else:
                cfg.pop(key, None)
        if full and "scenes/credits.json" in by_path:
            keep.add(by_path["scenes/credits.json"])
        if keep - set(by_path.values()):
            raise ValueError("Missing title or retry scene")
        cfg["new_game"] = self.selected[self.start]
        cfg["levels"] = {sid: cfg["levels"][sid] for sid in self.selected.values()}
        project["scenes"] = [s for s in project["scenes"] if s["id"] in keep]
        self.catalog = json.loads((self.root / "asset-catalog.json").read_bytes())
        self._resolve_assets()

    def _verify_mountain_art(self, assets, catalog):
        # Only versioned projects have scene entities. Reference-only
        # selection manifests carry a single model path instead.
        if "mountains" in self.selected and "schema_version" in self.project:
            from mountain_export import SCENE, check
            root = assets.resolve(strict=True)
            scene = json.loads(resolve(root, SCENE).read_bytes())
            check(scene, catalog["assets"], lambda path: resolve(root, path).read_bytes())

    def _resolve_assets(self):
        self._verify_mountain_art(self.root, self.catalog)
        entries = {a["id"]: a for a in self.catalog["assets"]}
        ids = set()
        for scene in self.project["scenes"]:
            source = resolve(self.root, scene["asset_path"])
            for ref, path in references(json.loads(source.read_bytes())):
                if ref not in entries or (path and entries[ref]["path"] != path):
                    raise ValueError(f"{source.name} has a missing or mismatched asset {ref}")
                ids.add(ref)

        visibility = self.project["visibility"]
        visibility["mesh_lods"] = [lod for lod in visibility["mesh_lods"]
                                   if lod["base"]["model"] in ids]
        for lod in visibility["mesh_lods"]:
            ids.update(v["source"]["model"] for v in lod["variants"])
        pending = list(ids)
        while pending:
            asset = entries[pending.pop()]
            source = resolve(self.root, asset["path"])
            if "fingerprint" in asset and hashlib.sha256(source.read_bytes()).hexdigest() != asset["fingerprint"]:
                raise ValueError(f"Asset fingerprint mismatch for {source}")
            for ref in asset.get("dependencies", []):
                if ref not in ids:
                    ids.add(ref)
                    pending.append(ref)
        self.catalog["assets"] = [a for a in entries.values() if a["id"] in ids]
        self.paths = {a["path"] for a in self.catalog["assets"]}
        self.config["vegetation"] = {path: v for path, v in self.config.get("vegetation", {}).items()
                                     if path in self.paths}
        resolve(self.root, "gameplay/main.rs")

    def describe(self):
        print("Start Game ->", self.start)
        print("Playable chapters:", ", ".join(self.selected))
        print("Included scenes (title variants, selected chapters and their retry scenes):")
        for scene in self.project["scenes"]:
            print(" ", scene["asset_path"])
        print(len(self.paths), "assets and", len(self.project["visibility"]["mesh_lods"]), "LOD chains")

    def materialize(self, folder):
        """Write a disposable input tree. Never edit or link source files."""
        assets = folder / "assets"
        assets.mkdir()
        scenes = {s["asset_path"] for s in self.project["scenes"]}
        for path in sorted(self.paths | scenes):
            target = assets / path
            target.parent.mkdir(parents=True, exist_ok=True)
            source = resolve(self.root, path)
            if path in scenes:
                # Keep editor JSON readable. Omit indentation only in the
                # temporary compiler input, preserving IDs, numbers and order.
                raw = json.loads(source.read_bytes())
                target.write_bytes(json.dumps(raw, ensure_ascii=False,
                                              allow_nan=False, separators=(",", ":")).encode())
            else:
                shutil.copyfile(source, target)
        # The project audio manifest is a player resource outside the scene
        # clip catalog. Include both pieces in chapter-only exports too.
        score = self.root / "audio/soundtrack.json"
        if score.is_file():
            music = json.loads(score.read_bytes())["music"]
            for path in ("audio/soundtrack.json", music):
                target = assets / path
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(resolve(self.root, path), target)
        shutil.copytree(self.root / "gameplay", assets / "gameplay")
        constants = [f"pub const {name.upper()}: bool = {str(name in self.selected).lower()};"
                     for name in CHAPTERS]
        constants.append(f"pub const START: u8 = {list(CHAPTERS).index(self.start)};")
        (assets / "gameplay/chapters.rs").write_text("\n".join(constants) + "\n", encoding="utf8")
        from compact_scenery import compact_scenery
        from copy import deepcopy
        catalog = deepcopy(self.catalog)
        compact_scenery(assets, catalog)
        (assets / "asset-catalog.json").write_bytes(encode(catalog))
        (assets / "journey.json").write_bytes(encode(self.config))
        manifest = folder / "project.json"
        manifest.write_bytes(encode(self.project))
        return manifest

    def verify(self, package):
        project = json.loads((package / "project.json").read_bytes())
        scenes = lambda p: {s["id"]: s["asset_path"] for s in p["scenes"]}
        if scenes(project) != scenes(self.project) or project["startup_scene_id"] != self.project["startup_scene_id"]:
            raise ValueError("Compiled scene list differs from build selection")
        assets = package / "assets"
        files = {f.relative_to(assets).as_posix() for f in (assets / "scenes").rglob("*.json")}
        if files != set(scenes(project).values()):
            raise ValueError("Unexpected packaged scene files")
        catalog = json.loads((assets / "asset-catalog.json").read_bytes())
        self._verify_mountain_art(assets, catalog)
        extra = {a["path"] for a in catalog["assets"]} - self.paths
        if extra:
            raise ValueError(f"Unexpected assets in package: {sorted(extra)}")

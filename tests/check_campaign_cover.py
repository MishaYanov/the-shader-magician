"""Check source or staged scenery: python -B tests/check_campaign_cover.py [PROJECT_OR_ASSETS ...]."""
import argparse
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import cover_export


def check(path):
    if (path / "The Shader Magician" / "project.json").is_file():
        path /= "The Shader Magician"
    if (path / "asset-catalog.json").is_file():
        path = path.parent
    cover_export.check(path)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("paths", nargs="*", type=Path, default=[ROOT])
    for path in parser.parse_args().paths:
        try:
            check(path.resolve())
        except (ValueError, OSError, KeyError, IndexError, TypeError) as exc:
            sys.exit(f"{path}: {exc}")

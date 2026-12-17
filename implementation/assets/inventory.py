"""Read one extracted pack and print a JSON inventory. No imports or file writes."""

import argparse
import hashlib
import json
from pathlib import Path
import stat
import struct
import sys


def describe_glb(stream, size):
    magic, version, length, count, chunk = struct.unpack("<4sIII4s", stream.read(20))
    if (magic, version, length, chunk) != (b"glTF", 2, size, b"JSON") or count > size - 20:
        raise ValueError("Check GLB 2 header and first chunk")
    if count > 16 * 1024 * 1024:
        raise ValueError("Metadata exceeds the scanner's 16 MiB inspection budget")
    doc = json.loads(stream.read(count))
    if not isinstance(doc, dict):
        raise ValueError("Expected GLB JSON object")
    groups = {}
    for key in ("meshes", "materials", "skins", "animations", "buffers", "images"):
        entries = doc.get(key, [])
        if not isinstance(entries, list) or not all(isinstance(e, dict) for e in entries):
            raise ValueError(f"Check GLB {key}")
        groups[key] = entries
    external = any("uri" in e and not str(e["uri"]).startswith("data:")
                   for key in ("buffers", "images") for e in groups[key])
    return dict(review="check external references" if external else "GLB metadata read",
                meshes=len(groups["meshes"]), skins=len(groups["skins"]),
                materials=[m.get("name") for m in groups["materials"]],
                clips=[a.get("name") for a in groups["animations"]])


def describe(stream, size, extension):
    if extension == ".glb":
        return describe_glb(stream, size)
    if extension == ".wav":
        pcm = size - 44
        if 2 <= pcm <= 960000 and pcm % 2 == 0:
            expected = struct.pack("<4sI8sIHHIIHH4sI", b"RIFF", size - 8, b"WAVEfmt ",
                                   16, 1, 1, 16000, 32000, 2, 16, b"data", pcm)
            if stream.read(44) == expected:
                return dict(review="Audio Clip header matches", seconds=pcm / 32000)
        return dict(review="prepare canonical Audio Clip derivative")
    if extension == ".png":
        signature, length, chunk, width, height = struct.unpack(">8sI4sII", stream.read(24))
        if (signature, length, chunk) != (b"\x89PNG\r\n\x1a\n", 13, b"IHDR"):
            raise ValueError("Check PNG header")
        fits = 0 < width <= 1024 and 0 < height <= 1024 and size <= 4 * 1024 * 1024
        return dict(review="within sprite limits" if fits else "outside sprite limits",
                    width=width, height=height)
    return dict(review="classify manually")


def inventory(root):
    files, seen, skipped, errors = [], {}, [], []
    pending = [root]
    while pending:
        path = pending.pop()
        name = path.relative_to(root).as_posix()
        try:
            info = path.lstat()
            if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & 0x400:
                skipped.append(name)
            elif stat.S_ISDIR(info.st_mode):
                pending.extend(sorted(path.iterdir(), reverse=True))
            elif stat.S_ISREG(info.st_mode):
                digest = hashlib.sha256()
                with path.open("rb") as stream:
                    for block in iter(lambda: stream.read(1024 * 1024), b""):
                        digest.update(block)
                    key = digest.hexdigest()
                    record = dict(path=name, bytes=info.st_size, sha256=key)
                    if key in seen:
                        record["duplicate_of"] = seen[key]
                    seen.setdefault(key, name)
                    stream.seek(0)
                    try:
                        record.update(describe(stream, info.st_size, path.suffix.lower()))
                    except (ValueError, struct.error, RecursionError) as error:
                        record["review"] = f"inspect manually ({error})"
                    files.append(record)
            else:
                skipped.append(name)
        except OSError as error:
            errors.append(dict(path=name, error=error.strerror))
    return dict(files=files, skipped=skipped, errors=errors)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    root = args.directory
    if not root.is_dir() or root.is_symlink() or getattr(root.lstat(), "st_file_attributes", 0) & 0x400:
        parser.error("Choose a regular extracted directory")
    report = inventory(root)
    print(json.dumps(report, ensure_ascii=True, indent=2))
    return 1 if report["errors"] else 0


if __name__ == "__main__":
    sys.exit(main())

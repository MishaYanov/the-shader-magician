"""Validate both Stillwind Keeper exports. Only --install changes the game."""

import argparse
from hashlib import sha256
from itertools import repeat
import json
from math import isfinite
from pathlib import Path
import struct
from tempfile import NamedTemporaryFile

from null_cloud import imported_normal


ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "assets/asset-catalog.json"
ORIGINALS = ROOT / "authoring/art-pass/originals"
EXPORTS = ROOT / "target/lastclimb/sculpt"
# Pin the pre-sculpt GLBs so a later export can never become the baseline.
ORIGINAL = {
    "Keeper": "767988a6830ec2bdefc20baba625df3aef843a2a570aa8ec63a5986fb07c01e4",
    "Hints": "cbf6c2dca6778acd7efaeabe42aeb93d90851adcbd9d682a47fc7d49083603a9",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def rows(doc, blob, index, kind):
    require(0 <= index < len(doc["accessors"]), f"bad {kind} accessor reference")
    acc = doc["accessors"][index]
    require(0 <= acc["bufferView"] < len(doc["bufferViews"]), f"bad buffer view for accessor {index}")
    view = doc["bufferViews"][acc["bufferView"]]
    require(acc["type"] == kind and "sparse" not in acc and not acc.get("normalized"),
            f"unsupported {kind} accessor {index}")
    if kind == "SCALAR":
        fmt = {5121: "B", 5123: "H", 5125: "I"}[acc["componentType"]]
    else:
        require(acc["componentType"] == 5126, "expected float attributes")
        fmt = {"VEC2": "2f", "VEC3": "3f"}[kind]
    row = struct.Struct("<" + fmt)
    count = acc["count"]
    start = view.get("byteOffset", 0)
    offset = acc.get("byteOffset", 0)
    stride = view.get("byteStride", row.size)
    end = offset + (count - 1) * stride + row.size
    require(view["buffer"] == 0 and count > 0 and start >= 0 and offset >= 0
            and stride >= row.size and end <= view["byteLength"] <= len(blob) - start,
            f"invalid byte range for accessor {index}")
    return [row.unpack_from(blob, start + offset + i * stride) for i in range(count)]


def inspect(raw, name):
    magic, version, total, length, tag = struct.unpack_from("<4sIII4s", raw)
    require((magic, version, total, tag) == (b"glTF", 2, len(raw), b"JSON"), "expected GLB 2")
    doc = json.loads(raw[20:20 + length])
    size, tag = struct.unpack_from("<I4s", raw, 20 + length)
    buffer, = doc["buffers"]
    blob = memoryview(raw)[28 + length:]
    require(tag == b"BIN\0" and size == len(blob) and 0 <= size - buffer["byteLength"] <= 3
            and "uri" not in buffer and all("uri" not in i for i in doc.get("images", [])),
            "expected one embedded binary buffer and no external files")
    node, = doc["nodes"]
    mesh, = doc["meshes"]
    require(mesh["name"] == f"Valley {name}" and node["mesh"] == 0
            and doc["scenes"][doc.get("scene", 0)]["nodes"] == [0]
            and not doc.get("animations") and not doc.get("skins"), "expected one static Valley mesh")
    identity = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]
    require(node.get("matrix", identity) == identity
            and node.get("translation", [0] * 3) == [0] * 3
            and node.get("scale", [1] * 3) == [1] * 3
            and node.get("rotation", [0, 0, 0, 1]) in ([0, 0, 0, 1], [0, 0, 0, -1]),
            "apply transforms before exporting")

    primitives = mesh["primitives"]
    require(primitives, "empty mesh")
    digest = sha256(b"engine-mesh-geometry-v1" + struct.pack("<Q", len(primitives)))
    triangles = 0
    for prim in primitives:
        require(prim.get("mode", 4) == 4 and not prim.get("targets"), "expected static triangles")
        if "material" in prim:
            require(0 <= prim["material"] < len(doc["materials"]), "invalid material reference")
        attrs = prim["attributes"]
        positions = rows(doc, blob, attrs["POSITION"], "VEC3")
        normals = rows(doc, blob, attrs["NORMAL"], "VEC3")
        uv = (rows(doc, blob, attrs["TEXCOORD_0"], "VEC2") if "TEXCOORD_0" in attrs
              else repeat((0., 0.), len(positions)))
        digest.update(struct.pack("<Q", len(positions)))
        for pos, coord, normal in zip(positions, uv, normals, strict=True):
            require(all(map(isfinite, (*pos, *coord, *normal))) and any(normal),
                    "invalid vertex or zero normal")
            digest.update(struct.pack("<8f", *pos, *coord, *imported_normal(normal)))
        indices = [i for i, in rows(doc, blob, prim["indices"], "SCALAR")]
        require(len(indices) % 3 == 0 and max(indices) < len(positions), "invalid triangle indices")
        triangles += len(indices) // 3
        digest.update(struct.pack("<Q", len(indices)))
        digest.update(struct.pack(f"<{len(indices)}I", *indices))
    return len(primitives), digest.hexdigest(), triangles


def replace(path, data):
    handle = NamedTemporaryFile(dir=path.parent, delete=False)
    temp = Path(handle.name)
    try:
        with handle:
            handle.write(data)
        temp.replace(path)
    finally:
        temp.unlink(missing_ok=True)


def install(backups, changes):
    for path, data in backups.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("xb") as handle:
            handle.write(data)
        require(path.read_bytes() == data, f"backup failed for {path}")
    written = {}
    try:
        for path, (previous, data) in changes.items():
            require(path.read_bytes() == previous, f"{path} changed during import")
            replace(path, data)
            written[path] = previous
    except BaseException:
        for path, data in reversed(written.items()):
            replace(path, data)
        raise


def run(source, apply):
    original = CATALOG.read_bytes()
    book = json.loads(original)
    updated = original
    newline = b"\r\n" if b"\r\n" in original else b"\n"

    def block(record):
        return json.dumps(record, indent=2, ensure_ascii=False).encode().replace(b"\n", newline + b"    ")

    changes = {}
    backups = {}
    for name, expected in ORIGINAL.items():
        path = Path(f"models/stillwind/{name}.glb")
        live = ROOT / "assets" / path
        old = live.read_bytes()
        backup = ORIGINALS / path
        if backup.exists():
            baseline = backup.read_bytes()
        else:
            baseline = backups[backup] = old
        require(sha256(baseline).hexdigest() == expected, f"missing or altered original {path}")
        record, = [r for r in book["assets"] if r["path"] == path.as_posix()]
        mesh, = record["meshes"]
        count, geometry, before = inspect(old, name)
        require(record["kind"] == "model" and mesh["index"] == 0 and mesh["name"] == f"Valley {name}"
                and record["fingerprint"] == sha256(old).hexdigest() and record["bytes"] == len(old)
                and mesh["primitives"] == count and mesh["identity"]["geometry_sha256"] == geometry,
                f"live {path} differs from the catalog")
        new = (source / path.name).read_bytes()
        count, geometry, after = inspect(new, name)
        print(f"{name} {before} -> {after} triangles, {count} primitives, geometry {geometry}")
        if new != old:
            changes[live] = old, new
            previous = block(record)
            require(updated.count(previous) == 1, f"unexpected catalog layout for {path}")
            record.update(revision=record["revision"] + 1, fingerprint=sha256(new).hexdigest(), bytes=len(new))
            mesh["primitives"] = count
            mesh["identity"]["geometry_sha256"] = geometry
            updated = updated.replace(previous, block(record))
    print("Install" if apply else "Dry run", len(changes), "changed models")
    if apply and changes:
        changes[CATALOG] = original, updated
        install(backups, changes)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=EXPORTS, help="directory with Keeper.glb and Hints.glb")
    parser.add_argument("--install", action="store_true")
    args = parser.parse_args()
    try:
        run(args.source, args.install)
    except (ValueError, OSError, KeyError, TypeError, IndexError, ArithmeticError, struct.error) as exc:
        parser.error(str(exc))

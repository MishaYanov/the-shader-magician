"""Export guard for the Hollow Mountains ground cover. No authoring library required."""
from functools import lru_cache
from hashlib import sha256
import json
import struct
import zlib

MODEL = "models/hollow-mountains/Understory.glb"
KEY = "bank-hollow-mountains-0"
SCENE = "scenes/hollow-mountains.json"
LEAVES = {"MI_Foliage_Alpha_grass1_WA", "MI_Overgrowth_Fern1", "MI_Wild_Green_01",
          "MI_Flowers_Blue_01", "MI_Flowers_White_01"}


@lru_cache(maxsize=4)
def coverage(png, cutoff):
    """Unfilter alpha bytes, including multi-chunk PNGs with Paeth rows."""
    if png[24:29] != bytes([8, 6, 0, 0, 0]):
        raise ValueError("foliage requires an RGBA8 cutout PNG")
    width, height = struct.unpack_from(">II", png, 16)
    compressed = bytearray()
    offset = 8
    while offset < len(png):
        n, tag = struct.unpack_from(">I4s", png, offset)
        if tag == b"IDAT":
            compressed.extend(png[offset+8:offset+8+n])
        offset += n+12
    raw = zlib.decompress(compressed)
    stride = width*4+1
    if not width or not height or len(raw) != stride*height:
        raise ValueError("invalid cutout PNG extent")
    count = 0
    last = bytearray(width)
    for i in range(0, len(raw), stride):
        op = raw[i]
        if op > 4:
            raise ValueError("invalid cutout PNG predictor")
        row = bytearray(raw[i+4:i+stride:4])
        if op:
            a = c = 0
            for j, b in enumerate(last):
                if op == 4:
                    da, db, dc = abs(b-c), abs(a-c), abs(a+b-2*c)
                    predictor = a if da <= db and da <= dc else b if db <= dc else c
                else:
                    predictor = a if op == 1 else b if op == 2 else (a+b)//2
                a, c = (predictor + row[j]) & 255, b
                row[j] = a
        count += sum(v >= cutoff*255 for v in row)
        last = row
    return count / (width*height)


def check_mesh(raw):
    # Staging compacts index widths. Inspect the bound surfaces, independent
    # of index width, duplicate image removal and material order.
    if raw[:4] != b"glTF" or raw[16:20] != b"JSON":
        raise ValueError("expected a binary glTF model")
    end = 20 + struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20:end])
    data = memoryview(raw)[end+8:]
    seen = set()
    for prim in doc["meshes"][0]["primitives"]:
        mat = doc["materials"][prim["material"]]
        name = mat["name"]
        seen.add(name)
        if "TEXCOORD_0" not in prim["attributes"]:
            raise ValueError(f"{name} lost its UV coordinates")
        texture = mat.get("pbrMetallicRoughness", {}).get("baseColorTexture")
        if not texture:
            raise ValueError(f"{name} has no base color texture")
        image = doc["images"][doc["textures"][texture["index"]]["source"]]
        view = doc["bufferViews"][image["bufferView"]]
        start = view.get("byteOffset", 0)
        png = bytes(data[start:start+view["byteLength"]])
        if len(png) != view["byteLength"] or not png.startswith(b"\x89PNG\r\n\x1a\n"):
            raise ValueError(f"{name} needs its embedded PNG texture")
        if name in LEAVES:
            if mat.get("alphaMode") != "MASK" or not mat.get("doubleSided"):
                raise ValueError(f"{name} needs a double-sided MASK material")
            if not .05 < coverage(png, mat.get("alphaCutoff", .5)) < .80:
                raise ValueError(f"{name} has no usable leaf cutout at its alpha cutoff")
    missing = (LEAVES | {"MI_Rocks_Medium_Small"}) - seen
    if missing:
        raise ValueError("missing ground cover materials " + ", ".join(sorted(missing)))


def check(scene, entries, read):
    try:
        banks = [e for e in scene["entities"] if e["key"] == KEY]
        if len(banks) != 1:
            raise ValueError(f"expected a single {KEY} entity")
        meshes = [c["data"] for c in banks[0]["components"] if c.get("enabled", True)
                  and c["data"].get("kind") == "mesh_renderer"]
        if len(meshes) != 1 or meshes[0].get("model_path") != MODEL:
            raise ValueError(f"bind {KEY} to the supplied ground cover instead of the old procedural bank")
        renderer = meshes[0]
        matches = [a for a in entries if a["path"] == MODEL]
        if len(matches) != 1 or matches[0]["id"] != renderer["asset_id"]:
            raise ValueError("missing or mismatched catalog record")
        record = matches[0]
        if record["meshes"][0]["identity"]["id"] != renderer["mesh_id"]:
            raise ValueError("mesh ID differs between scene and catalog")
        raw = read(MODEL)
        check_mesh(raw)
        if record["bytes"] != len(raw) or record["fingerprint"] != sha256(raw).hexdigest():
            raise ValueError("file differs from its catalog fingerprint")
    except (OSError, ValueError, TypeError, KeyError, IndexError, struct.error, zlib.error) as exc:
        raise ValueError(f"Hollow Mountains {MODEL}: {exc}. Restore the textured bank and its "
                         "catalog entry or rebake with tools/mountain_botany.py OUTPUT.") from exc

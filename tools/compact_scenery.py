"""Use compact index buffers in staged scenery without changing the authoring files."""
from array import array
from hashlib import sha256
import sys

from city_clockwork import pack, unpack


def compact(raw):
    if sys.byteorder != "little":
        return raw
    doc, blob = unpack(raw)
    views = doc["bufferViews"]
    accessors = doc["accessors"]
    indices = {p["indices"] for m in doc["meshes"] for p in m["primitives"] if "indices" in p}
    changes = {}
    for i in indices:
        a = accessors[i]
        if a.get("componentType") != 5125 or a["type"] != "SCALAR" or a.get("byteOffset") or "sparse" in a:
            continue
        j = a["bufferView"]
        v = views[j]
        if (v.get("buffer",0) or "byteStride" in v or v["byteLength"] != 4*a["count"]
                or sum(other.get("bufferView")==j for other in accessors)!=1):
            continue
        start = v.get("byteOffset",0)
        values = array("I",blob[start:start+v["byteLength"]])
        if max(values, default=0) >= 65535:
            continue
        packed = array("H",values).tobytes()
        if array("H",packed) != values:
            raise ValueError("Index conversion changed triangle order")
        changes[j] = packed
        a["componentType"] = 5123
    if not changes:
        return raw
    out = bytearray()
    for j,v in enumerate(views):
        start = v.get("byteOffset",0)
        part = changes.get(j, blob[start:start+v["byteLength"]])
        v.update(byteOffset=len(out),byteLength=len(part))
        out.extend(part)
        out.extend(bytes(-len(out)%4))
    return pack(doc,out)


def share_images(raw):
    """Store repeated embedded images once within a GLB. Keep every image,
    texture, material and buffer-view index. Only identical bytes may alias.
    """
    if len(raw)<28 or raw[:4]!=b"glTF" or raw[16:20]!=b"JSON":
        # Leave unsupported input to the normal project validator.
        return raw
    doc, blob = unpack(raw)
    images = {img["bufferView"] for img in doc.get("images", ()) if "bufferView" in img}
    if len(images) < 2 or len(doc["buffers"]) != 1 or "uri" in doc["buffers"][0]:
        return raw
    views = doc["bufferViews"]
    if any(v.get("buffer",0) != 0 or "extensions" in v for v in views):
        return raw
    seen, aliases = {}, {}
    for i in sorted(images):
        v = views[i]
        start = v.get("byteOffset", 0)
        data = bytes(blob[start:start+v["byteLength"]])
        if len(data) != v["byteLength"]:
            raise ValueError("Image view exceeds GLB buffer")
        other = seen.setdefault(data, i)
        if other != i:
            aliases[i] = other
    if not aliases:
        return raw
    out = bytearray()
    for i, v in enumerate(views):
        if i in aliases:
            v["byteOffset"] = views[aliases[i]]["byteOffset"]
            continue
        start = v.get("byteOffset", 0)
        v["byteOffset"] = len(out)
        out.extend(blob[start:start+v["byteLength"]])
        out.extend(bytes(-len(out)%4))
    return pack(doc, out)


def compact_scenery(assets, catalog):
    # Keep the full eight-map stage inside the compiler dependency budget.
    # Only narrow indices on generated sets. Vertex streams, textures,
    # material bindings, triangle order and authoring files stay intact.
    families = ("caverns", "lake", "city", "heart", "hollow-mountains", "landscape", "chapel", "forgotten-forest")
    prefixes = tuple(f"models/{family}/" for family in families)
    saved = 0
    for entry in catalog['assets']:
        if not entry["path"].endswith(".glb"):
            continue
        path = assets / entry['path']
        raw = path.read_bytes()
        packed = share_images(compact(raw) if entry["path"].startswith(prefixes) else raw)
        if len(packed) < len(raw):
            path.write_bytes(packed)
            entry.update(bytes=len(packed), fingerprint=sha256(packed).hexdigest())
            saved += len(raw) - len(packed)
    if saved:
        print("Scenery saved", saved, "bytes of repeated textures and index data")

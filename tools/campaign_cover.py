"""Rebuild only planted scenery and coverage maps. Run from the game root with Pillow."""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import struct

import landscape
import landscape_meadow
from keeper_import import install, require
from mountain_masonry import pine_texture
from pack_banks import GRASS, masked

ROOT = Path("assets")
CATALOG = ROOT / "asset-catalog.json"


def cutouts(raw):
    """Restore opacity while leaving accessor buffers (including LODs) untouched."""
    end = 20 + struct.unpack_from("<I",raw,12)[0]
    doc = json.loads(raw[20:end])
    blocks = [raw[end+8+v.get("byteOffset",0):end+8+v.get("byteOffset",0)+v["byteLength"]]
              for v in doc["bufferViews"]]
    changed = False
    for mat in doc["materials"]:
        if mat.get("alphaMode") != "MASK":
            continue
        base = mat["pbrMetallicRoughness"]["baseColorTexture"]["index"]
        image = doc["images"][doc["textures"][base]["source"]]
        index = image["bufferView"]
        if blocks[index][25] == 6:
            continue
        require(blocks[index][25] == 2, "Unexpected foliage format")
        if "PINE_FOLIAGE" in mat["name"]:
            blocks[index] = pine_texture()
        elif "GrassSnow" in mat["name"]:
            blocks[index] = masked(blocks[index], GRASS, "B", 512)
        else:
            raise ValueError(mat["name"])
        mat.update(doubleSided=True, alphaCutoff=.4)
        changed = True
    if not changed:
        return raw
    buf = bytearray()
    for view, block in zip(doc["bufferViews"],blocks,strict=True):
        view.update(byteOffset=len(buf),byteLength=len(block))
        buf.extend(block)
        buf.extend(bytes(-len(buf)%4))
    doc["buffers"][0]["byteLength"] = len(buf)
    header = json.dumps(doc,separators=(",",":")).encode()
    header += b" " * (-len(header)%4)
    return (struct.pack("<4sIII4s", b"glTF",2,28+len(header)+len(buf),len(header),b"JSON") +
            header + struct.pack("<I4s",len(buf),b"BIN\0") + buf)


def bake(apply):
    before = CATALOG.read_bytes()
    catalog = json.loads(before)
    records = {a["path"]:a for a in catalog["assets"]}
    changes, additions = {}, {}
    delta = 0

    def update(record, data, dest, geometry=None):
        nonlocal delta
        path = ROOT/record["path"]
        old = path.read_bytes()
        require(sha256(old).hexdigest()==record["fingerprint"],f"Live edit on {path}")
        if old == data and path == dest:
            return
        if geometry:
            count, checksum = geometry
            mesh, = record["meshes"]
            mesh["primitives"] = count
            mesh["identity"]["geometry_sha256"] = checksum
        if path != dest:
            if dest.exists():
                require(dest.read_bytes()==data, f"Unregistered asset at {dest}")
            else:
                additions[dest] = data
        else:
            changes[path] = old,data
        delta += len(data)-len(old)
        record.update(path=dest.relative_to(ROOT).as_posix(),revision=record["revision"]+1,
                      fingerprint=sha256(data).hexdigest(),bytes=len(data))

    for name, author, *_ in landscape.REGIONS:
        if name == "hollow-mountains":
            continue
        scene_path = ROOT/"scenes"/(name+".json")
        previous = scene_path.read_bytes()
        scene = json.loads(previous)
        slots = {e["key"][5:]:e["components"][0]["data"] for e in scene["entities"]
                 if e["key"].startswith("bank-")}
        jobs = [(name,author)]
        if name == "heart-of-creation":
            jobs.append(("reunion",landscape.groves.heart))
        for section, generator in jobs:
            for bank, _ in landscape.bundles(section,generator):
                renderer = slots.pop(bank.name)
                record = records[renderer["model_path"]]
                require(record["id"]==renderer["asset_id"],bank.name)
                require(record["meshes"][0]["identity"]["id"]==renderer["mesh_id"],bank.name)
                dest = "models/gardens/"+bank.name+".glb"
                blob, count, geo, tris = bank.encode()
                print(bank.name,len(bank.plants)-len(bank.edges),"placements",tris,"triangles")
                update(record,blob,ROOT/dest,(count,geo))
                renderer["model_path"] = dest
        require(not slots, str(slots))
        if scene_path.stem=="forgotten-forest":
            forest_edge(scene,records)
        if landscape.data(scene)!=previous:
            changes[scene_path] = previous,landscape.data(scene)

    meadow = "models/chapel/meadow.glb"
    source = Path("authoring/art-pass/originals")/meadow
    blob, count, geo = landscape_meadow.refine(source.read_bytes())
    update(records[meadow],blob,ROOT/meadow,(count,geo))
    for p, record in records.items():
        if p.startswith(("models/forestwalk/WoodSMPine","models/forestwalk/WoodSMGrass",
                         "models/valley/SM_Pine_Medium_1.","models/chapel/SM_Pine_Medium_1_.")) or \
                p in {f"models/lake/{k}.glb" for k in ("shore","gate","island","source-16","source-17")}:
            update(record,cutouts((ROOT/p).read_bytes()),ROOT/p)

    if changes or additions:
        changes[CATALOG] = before,landscape.data(catalog)
    print(len(changes),"changed",len(additions),"new",delta,"bytes net")
    if apply:
        install(additions,changes)


def forest_edge(scene,records):
    # Continue the treeline behind the travel volume, with an offset
    # second row. Do not put anything on the walkable approach to the oak.
    slots = scene["organization"]["root_membership"]
    template = next(e for e in scene["entities"] if e["key"]=="grove-57")
    scene["entities"] = [e for e in scene["entities"] if not e["key"].startswith("forest-horizon-")]
    for i,(x,z,size,scale) in enumerate([
        (-11,-50.8,"Small",1.13),(-5.3,-51.8,"Big",.87),(-8.7,-53.7,"Medium",1.19),
        (-13.2,-56.3,"Big",1.07),(-6.6,-56.8,"Big",1.22),(-2.1,-56,"Medium",1.3),
        (-10.2,-58.8,"Big",1.22),(-4.5,-59.1,"Small",1.23)]):
        key = f"forest-horizon-{i}"
        rec = records[f"models/forestwalk/WoodSMPine{size}1001.glb"]
        obj = landscape.deepcopy(template)
        obj.update(key=key,name=f"Pass • Pine {i+1}",
                   transform=dict(position=[x,-.09,z],rotation=[0,round((i*2.4)%6.28,3),0],scale=[scale]*3))
        obj["components"][0]["data"].update(model_path=rec["path"],asset_id=rec["id"],
            mesh_id=rec["meshes"][0]["identity"]["id"])
        scene["entities"].append(obj)
        slots[key] = slots[template["key"]]


if __name__=="__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--install",action="store_true")
    bake(parser.parse_args().install)

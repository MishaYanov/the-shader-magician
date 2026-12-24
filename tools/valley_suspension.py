"""Bind the supplied opacity maps and arrange still wing, leaf and petal meshes in the Valley.
Run from the game root. Use --apply to update the catalog and Valley scene.
"""
import json, random, struct, subprocess, sys
from pathlib import Path
from hashlib import sha256
from uuid import UUID, uuid5
from null_cloud import imported_normal

root = Path("assets")
tmp = Path("target/weather/grove")
ns = UUID("646b333c-b1c7-5c5b-a6ea-c4e0c7519c12")


def uid(key):
    return str(uuid5(ns, "still/" + key))


def masks():
    # Repack the supplied luminance masks as glTF baseColorTexture alpha.
    tmp.mkdir(parents=True, exist_ok=True)
    subprocess.run(["powershell.exe", "-NoProfile", "-Command", """
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$base='assets/library/textures/animals/birds-and-insects/wildlands'
foreach ($type in 'wing','plant') {
    if ($type -eq 'wing') {
        $mask=[Drawing.Bitmap]::new("$base/T_butterflymask.png")
        $rgb=[Drawing.Bitmap]::new("$base/T_butterfly.png")
    } else {
        $mask=[Drawing.Bitmap]::new('assets/library/textures/effects/particles/stylized-nature/T_Particles_opacity.png')
    }
    $img=[Drawing.Bitmap]::new($mask.Width,$mask.Height)
    for($y=0;$y -lt $mask.Height;$y++) {
        for($x=0;$x -lt $mask.Width;$x++) {
            $c=[Drawing.Color]::White
            if($type -eq 'wing'){$c=$rgb.GetPixel($x,$y)}
            $img.SetPixel($x,$y,[Drawing.Color]::FromArgb($mask.GetPixel($x,$y).R,$c))
        }
    }
    $img.Save("$PWD/target/weather/grove/$type.png",[Drawing.Imaging.ImageFormat]::Png)
    $mask.Dispose()
    $img.Dispose()
}
"""], check=True)


def model(kind, source, tint):
    data = (root/"library"/(source + ".glb")).read_bytes()
    length = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20:20+length])
    buf = bytearray(data[28+length:])
    mesh, = doc["meshes"]
    part, = mesh["primitives"]

    def read(index, fmt):
        a = doc["accessors"][index]
        v = doc["bufferViews"][a["bufferView"]]
        assert "byteStride" not in v
        start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        return list(struct.iter_unpack(fmt,buf[start:start+struct.calcsize(fmt)*a["count"]]))

    p,n,t = (read(part["attributes"][key],fmt) for key,fmt in
             [("POSITION","<3f"),("NORMAL","<3f"),("TEXCOORD_0","<2f")])
    ix = read(part["indices"], "<B")
    digest = sha256(b"engine-mesh-geometry-v1"+struct.pack("<QQ",1,len(p)))
    for pos,normal,uv in zip(p,n,t,strict=True):
        digest.update(struct.pack("<8f",*pos,*uv,*imported_normal(normal)))
    digest.update(struct.pack("<Q",len(ix)))
    for i, in ix:
        digest.update(struct.pack("<I",i))
    img = (tmp/("wing.png" if kind=="wing" else "plant.png")).read_bytes()
    doc.update(images=[dict(bufferView=len(doc["bufferViews"]),mimeType="image/png")],textures=[dict(source=0)])
    doc["bufferViews"].append(dict(buffer=0,byteOffset=len(buf),byteLength=len(img)))
    buf.extend(img)
    buf.extend(bytes(-len(buf)%4))
    doc["buffers"][0]["byteLength"]=len(buf)
    mat=doc["materials"][0]
    mat.update(alphaMode="MASK",alphaCutoff=.48,doubleSided=True)
    mat["pbrMetallicRoughness"].update(baseColorTexture=dict(index=0),baseColorFactor=tint+[1])
    h=json.dumps(doc,separators=(",",":")).encode()
    h+=b" "*(-len(h)%4)
    raw=struct.pack("<4sIII4s",b"glTF",2,28+len(h)+len(buf),len(h),b"JSON")+h+struct.pack("<I4s",len(buf),b"BIN\0")+buf
    path=f"models/gardens/still-{kind}.glb"
    (root/path).write_bytes(raw)
    identity=dict(id=uid("mesh-"+kind),geometry_sha256=digest.hexdigest())
    return dict(id=uid(kind),kind="model",path=path,revision=1,fingerprint=sha256(raw).hexdigest(),
                bytes=len(raw),meshes=[dict(name=mesh["name"],index=0,primitives=1,identity=identity)])


def scatter(scene, records):
    rng=random.Random(34599)
    entities=scene["entities"]
    template=next(e for e in entities if e["name"]=="Verge 1")
    reach=next(e for e in entities if e["name"]=="Reach Verge 1")
    membership=scene["organization"]["root_membership"]
    # Reuse nearby restoration contacts, so pre-solve saturation and save
    # reconstruction follow the same radius as the surrounding scenery.
    by_key={e["key"]:e for e in entities}
    sensors=[]
    for e in entities:
        for c in e["components"]:
            states=c.get("data",{}).get("behavior",{}).get("definition",{})
            if states.get("initial")!="gray" or e["name"].startswith("Suspended "):
                continue
            i=next((v for v in states["inputs"] if v["id"]=="wave"),None)
            if i and i["sensor"] in by_key and "parent" not in e:
                x,_,z=e["transform"]["position"]
                sensors.append(((x*x+z*z)**.5,i["sensor"]))
    assert sensors
    for kind,entries in {
        "wing":[(-4.9,1.04,5.1),(4.65,1.18,5.4),(5.18,1.48,5.15),(-1.95,.92,-2.7)],
        "petal":[(s*x,.54+.17*i,z) for s in (-1,1) for i,(x,z) in enumerate([(5.06,5.49),(4.89,5.25),(4.64,5.44),(4.21,5.9),(4.03,6.19),(3.74,6.23)])],
        "leaf":[(s*(5.12-i*.4),2.44-i*.31,15.95-i*.36) for i in range(7) for s in (-1,1)]
    }.items():
        r=records[kind]
        for i,(x,y,z) in enumerate(entries):
            key=uid(f"{kind}-{i}")
            if key in by_key:
                continue
            radius=(x*x+z*z)**.5
            sensor=min(sensors,key=lambda pair:abs(pair[0]-radius))[1]
            parts=json.loads(json.dumps(template["components"]).replace(template["key"],key).replace(reach["key"],sensor))
            parts[0]["data"].update(model_path=r["path"],asset_id=r["id"],mesh_id=r["meshes"][0]["identity"]["id"])
            size={"wing":1.12,"leaf":.63,"petal":.26}[kind]*rng.uniform(.84,1.11)
            rotation=[rng.uniform(.67,1.17),rng.uniform(-.87,.87),rng.uniform(-.56,.56)]
            if kind!="wing":
                rotation[1]=rng.uniform(-3,3)
            entities.append(dict(key=key,name=f"Suspended {kind} {i+1}",components=parts,
                                 transform=dict(position=[x,y,z],rotation=rotation,scale=[size]*3)))
            membership[key]=membership[template["key"]]
    assert all(e["components"][1]["data"]["behavior"]["definition"]["inputs"][0]["sensor"] in by_key
               for e in entities if e["key"]==uid("wing-0"))


if __name__=="__main__":
    masks()
    records={
        "wing":model("wing","animals/birds-and-insects/wildlands/SM_Butterfly",[1,1,1]),
        "petal":model("petal","effects/particles/wildwood/SM_Petals_particle",[1,.16,.32]),
        "leaf":model("leaf","effects/particles/wildwood/SM_WT_leaf_particle",[.85,.36,.045]),
    }
    path=root/"scenes/colorless-valley.json"
    catalog=root/"asset-catalog.json"
    data=json.loads(path.read_bytes())
    c=json.loads(catalog.read_bytes())
    scatter(data,records)
    entries={e["id"]:e for e in c["assets"]}
    entries.update({r["id"]:r for r in records.values()})
    c["assets"]=list(entries.values())
    for p,value in [(path,data),(catalog,c)]:
        dest=p if "--apply" in sys.argv else tmp/p.name
        dest.write_text(json.dumps(value,indent=2,ensure_ascii=False)+"\n",encoding="utf8",newline="\n")

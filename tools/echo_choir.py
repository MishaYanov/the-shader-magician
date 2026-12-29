"""Bake the Hollow Choir with the original four Echo resource IDs and pivots.

The silhouette repeats the curved quills of an open Grimoire. The negative
space stays open through the ring. Regions use different rest orientations.
"""
from hashlib import sha256
import json
from math import cos, sin, tau, pi
from pathlib import Path
import random
import struct
import wave
import uuid

from city_clockwork import blank, unpack
from resonance_audio import write

ASSETS = Path(__file__).resolve().parents[1] / 'assets'
SWATCH = {
    "Ink": ((.009, .006, .036), 0.),
    "Vellum": ((.10, .041, .196), 0.),
    "Plum": ((.285, .093, .46), .09),
    "Opal": ((.58, .39, .83), .18),
    "Gilt": ((1., .666, .274), .32),
}


def layers(m, name, colors=SWATCH):
    return [m.mat(name+" / "+k, *SWATCH[k]) for k in colors]


def blade(m, inks, line, widths, roll=0.):
    # A hollow, creased quill. Separate the two vanes down its length.
    ink, mid, light = inks[:3]
    prev = None
    for j, ((x,y,z), w) in enumerate(zip(line, widths, strict=True)):
        p, q = line[max(0,j-1)], line[min(len(line)-1,j+1)]
        a,b = q[1]-p[1], p[0]-q[0]
        inv = w / max(.00001,(a*a+b*b)**.5)
        row = [(x+a*inv,y+b*inv,z+w*roll), (x,y,z-w*.63),
               (x-a*inv,y-b*inv,z-w*roll), (x,y,z+w*.49)]
        if prev:
            for i, color in enumerate([light, mid, ink, ink]):
                m.face(color,prev[i-1],prev[i],row[i],row[i-1])
        prev=row


def choir(m):
    iris = layers(m,"Mirror")
    ink,mid,plum,opal,gilt = iris
    # Preserve a hole through the eye, including on the mirrored water.
    for i in range(16):
        a = i*tau/16
        half = .175 if i not in (0,8) else .145
        def point(theta, r, z):
            return r*sin(theta),r*cos(theta),z
        length = .82+.075*cos(a*4)+.09*cos(a*3)
        shoulder = point(a,.68,-.214)
        tip = point(a+.09,length,.025)
        for s,mat in ((1,mid),(-1,plum)):
            edge = point(a+half*s,.657,-.13)
            m.face(mat,edge,shoulder,tip)
            m.face(ink,tip,edge,point(a,.51,.085))
            m.face(ink,point(a,.49,-.16),edge,shoulder)
            m.face(mat,point(a,.49,.115),point(a,.49,-.16),edge)
        for r,R,z,h,mat in ((.43,.495,-.19,-.21,ink),(.42,.444,-.191,-.204,opal),
                             (.473,.5,-.22,-.222,gilt),(.428,.435,-.196,.128,mid)):
            m.face(mat,point(a-half,r,z),point(a+half,r,z),
                   point(a+half,R,h),point(a-half,R,h))
        if i%2==0:
            m.gem(gilt if i%4==0 else opal,point(a,.606,-.216),(.039,.04,.022),6)
    # The inverted nib above the ring is the one whole piece of the crown.
    blade(m,[ink,gilt,opal],[(0,.65,-.179),(0,.94,-.20),(0,1.235,-.012)],[.028,.118,.004])
    m.gem(ink,(0,.937,-.278),(.056,.091,.023))
    for s,name in [(-1,"Left quills"),(1,"Right quills")]:
        wing = layers(m,name)
        for j in range(6):
            # Spread from the ear like the leaves of a half-closed book.
            base=.27-.16*j
            line=[]
            for k in range(8):
                t=k/7
                x=.54+.87*t+.14*sin(t*pi)-.069*j*t
                y=base+(.95-.115*j)*t*t+(.26-.087*j)*t
                line.append((s*x,y,.085+.064*j-.41*t*(1-t)))
            blade(m,wing,line,[.05,.133,.156,.156,.138,.093,.049,.002],s*.17)
            for k in range(2,7):
                a,b=line[k:k+2]
                color = wing[4] if j==0 or j==5 else wing[3]
                m.tube(color,(a[0],a[1],a[2]-.083*(7-k)/5-.036),
                       (b[0],b[1],b[2]-.083*(6-k)/5-.036),.013,.008,5)
        for j in range(3):
            x=.51+.16*j
            line=[(s*x,-.32,.18),(s*(x+.14),-.64,.15),
                  (s*x,-1.01,.29),(s*(x-.26),-1.47-.19*j,.20)]
            blade(m,[wing[0],wing[1],wing[2]],line,[.074,.128,.073,.002])
    arm=layers(m,"Empty sleeve")
    # Broad cuff with gilt seams and a long, tapering trail.
    for s in (-1,1):
        for j in range(3):
            blade(m,arm,[(.23*s,-.41,.12),(.47*s,-.79,.32),
                    ((.29+.13*j)*s,-1.12,.31),(.14*s,-1.58-.18*j,.39),
                    (-.26*s,-1.73-.25*j,.64)],[.08,.24,.15,.092,.003])
    m.tube(arm[0],(.12,-1.12,.21),(-.14,-.85,-.34),.18,.245,10)
    for y,z,r,R,idx in [(-.98,-.16,.23,.25,2),(-.94,-.24,.246,.274,4),(-.90,-.31,.26,.282,1)]:
        m.tube(arm[idx],(-.13,y,z),(-.14,y+.035,z-.066),r,R,12)
    m.gem(arm[1],(-.1,-.86,-.47),(.36,.19,.276),10)
    m.gem(arm[3],(-.1,-.86,-.722),(.078,.07,.024),7)
    for j in range(3):
        claw=layers(m,f"Talon {j}",("Ink","Plum","Gilt"))
        x=-.10+(j-1)*.223
        tip=(x+.04,-.42-.092*abs(j-1),-.80)
        middle=(x-.098,-.643,-.948)
        root=(x,-.85,-.55)
        m.tube(claw[0],root,middle,.088,.075,7)
        m.gem(claw[1],middle,(.083,.093,.096),7)
        m.tube(claw[2],middle,tip,.059,.004,6)
    # Primitive order forms the pose contract with scene_rendering/choir.rs.
    order=list(m.materials)
    m.tris.sort(key=lambda tri:order.index(tri[0]))
    assert len(set(t[0] for t in m.tris))==len(order)==29


def rest(region,p):
    x,y,z=p
    if region=='city':
        return (x*1.46,2.35-z*1.46,1.46*y)
    if region=='heart':
        return (-.68*x,.68*y,-.68*z)
    return p


def remesh(catalog,region,name):
    path=Path('models')/region/(name+'.glb')
    file=ASSETS/path
    doc,_=unpack(file.read_bytes())
    m=blank()
    m.doc=doc
    choir(m)
    m.tris=[(mat,*(rest(region,p) for p in pts)) for mat,*pts in m.tris]
    blob,n,digest,triangles=m.encode()
    entry=next(a for a in catalog if a['path']==path.as_posix())
    if file.read_bytes()!=blob:
        file.write_bytes(blob)
    stamp=sha256(blob).hexdigest()
    if entry['fingerprint']!=stamp:
        entry.update(revision=entry['revision']+1,fingerprint=stamp,bytes=len(blob))
    entry['meshes'][0]['primitives']=n
    entry['meshes'][0]['identity']['geometry_sha256']=digest
    print(path,n,triangles)


def whistle(catalog):
    """Two short blown whistles with air noise and an outdoor reflection."""
    rng=random.Random(427)
    pcm=[0.]*24000
    for start,duration,pitch in ((0,.26,1152),(.36,.48,871)):
        phase=noise=0.
        for j in range(round(duration*16000)):
            t=j/16000
            u=t/duration
            air=rng.uniform(-1,1)
            noise=.86*noise+.14*air
            envelope=min(1,t*36,(duration-t)*13)
            freq=pitch*(1-.108*(1-min(1,t*21))**2-.085*u**4+.006*sin(t*34)+noise*.019)
            phase+=tau*freq/16000
            breath=sin(phase)+.14*sin(phase*2)+noise*.21+air*.032
            k=round(start*16000)+j
            for offset,gain in ((0,.51),(1660,.086),(3929,.055),(6773,.026)):
                pcm[k+offset]+=gain*breath*envelope
    file=ASSETS/"audio/magician/whistle.wav"
    with wave.open(str(file),"wb") as stream:
        stream.setparams((1,2,16000,0,"NONE","NONE"))
        stream.writeframes(struct.pack("<24000h",*(round(x*32760) for x in pcm)))
    key="audio-resonance-whistle"
    uid=str(uuid.uuid5(uuid.NAMESPACE_URL,"magician/sound/"+key))
    record=next((a for a in catalog if a["id"]==uid),None)
    if record is None:
        record=dict(id=uid,path="audio/magician/whistle.wav",kind="audio_clip",revision=0)
        catalog.append(record)
    stamp=sha256(file.read_bytes()).hexdigest()
    if record.get("fingerprint")!=stamp:
        record.update(revision=record["revision"]+1,fingerprint=stamp,bytes=file.stat().st_size)
    path=ASSETS/"scenes/forgotten-forest.json"
    scene=json.loads(path.read_bytes())
    if not any(e["key"]==key for e in scene["entities"]):
        import copy
        entity=copy.deepcopy(next(e for e in scene["entities"] if e["key"]=="audio-resonance-arc"))
        entity.update(key=key,name="Woodcarver / Whistle")
        entity["components"][0]["data"]["settings"].update(clip=dict(asset=uid),gain=.67)
        scene["entities"].append(entity)
        tree=scene["organization"]["root_membership"]
        tree[key]=tree["audio-resonance-arc"]
        write(path,scene)


if __name__=='__main__':
    path=ASSETS/'asset-catalog.json'
    data=json.loads(path.read_bytes())
    for region,name in [('lake','echo'),('city','echo-0'),('city','echo-1'),('heart','echo')]:
        remesh(data['assets'],region,name)
    whistle(data["assets"])
    write(path,data)

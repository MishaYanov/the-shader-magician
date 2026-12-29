"""Sculpt the summit and seat Terra's rails. Run from game root, optionally --install.

The original GLB streams remain intact. Restore their header before rebaking.
Stage changed models and intake metadata under target/grain-peak.
"""
from base64 import b64decode, b64encode
from hashlib import sha256
from math import cos, sin, hypot, exp, tau
from pathlib import Path
from random import Random
import json
import struct
import sys
import zlib

from city_clockwork import attach, blank, geometry, pack, rows, unpack

STAGE = Path("target/grain-peak")
MODELS = Path("models/hollow-mountains")
SOURCE = "summitSource"


def saturate(x):
    x = max(0, min(1, x))
    return x*x*(3-2*x)


def shape(x, y):
    # Face local +z faces down the bridge. Fold the cheekbones back into a
    # steep wall of blue slate. A single ridge crosses the nose and brows.
    a = abs(x)
    def hill(u, v, w, h):
        return exp(-((a-u)/w)**2-((y-v)/h)**2)
    temple = saturate((a-4.6)/5.1)
    cliff = max(temple, saturate((abs(y)-6.2)/4))
    relief = 1.9 - .043*x*x - .018*y*y - .82*hill(5.8,-6.6,1.55,2.42)
    relief += .49*sin(2.12*x+.28*y)*cliff + .34*sin(.68*y+x)*cliff
    ridge = (.13+.19*cliff) * (sin(2.91*x-.26*y)+.53*sin(6.41*x+.54*y))
    relief += ridge*(.15+.85*saturate((a-3)/3))
    # Lower lip, worn mouth, squared jaw and a split chin.
    mouth = -4.11-.066*a*a+.07*cos(3*x)
    relief += 1.33*hill(0,-6.1,3.44,1.68)-.18*hill(0,-6,.41,1.23)
    relief += .69*hill(0,-4,3.14,1.25)+.34*hill(0,mouth-.4,2.06,.31)
    relief -= .42*hill(0,mouth,2.7,.19)+.27*hill(0,-5.05,2,.28)
    fold = 1.36-.47*(y+2)
    relief -= .33*hill(fold,-3.42,.26,1.39)
    relief += .86*hill(3.68,-1.74,1.62,1.31)+.53*hill(4.12,-4,1.47,2.68)
    # The plane of the long nose is continuous with the forehead.
    relief += 1.58*hill(0,-.56,.78,2.45)+1.54*hill(0,-2.09,1.03,.78)
    relief += .89*hill(.99,-2.21,.47,.55)-.75*hill(.74,-2.54,.32,.21)
    relief += .54*hill(0,2.4,3.82,1.6)
    brow = 1.04+.32*a-.067*a*a
    relief += 1.46*hill(2.32,brow,2.84,.58)+.39*hill(.45,1.97,.33,1.06)
    relief -= .23*hill(0,2.18,.24,1.24)
    relief -= .14*hill(0,3.5-.04*a*a,3.25,.16)
    # Orbital rim and carved socket. Keep a smooth seat under both lids.
    r = hypot((a-2.64)/1.64, y/.79)
    relief += .32*exp(-((r-1.07)/.26)**2)
    relief -= .77*hill(2.68,.41,1.85,.79)
    relief += (.028+.019*cliff)*(sin(4.2*x+2.6*y)+sin(6.7*y-1.24*x))
    relief -= .48*hill(4.61+.16*y+.09*sin(4*y),1.97,.14,3.6) if x>0 else 0
    return .69+(relief-.69)*saturate((r-.70)/.48)


def world(x, y, z):
    # Relative to Ridge04_11_8 at (27,0,-27).
    return (14-z, 21.5+y, 6.4+x)


def guardian(g, b):
    m = blank()
    stone = [m.mat(k, col) for k, col in (
        ("Blue schist", (.243,.299,.353)), ("Slate bed", (.116,.154,.203)),
        ("Weathered crest", (.453,.507,.534)), ("Ice in the cleft", (.742,.785,.81)),
        ("Scree shadow", (.032,.043,.066)))]
    def relief(p):
        x,y = p
        return world(x,y,shape(x,y))
    rand = Random(609)
    # Tighter sampling around the eyes, broader facets at the shoulders.
    xs = [-14,-12,-10.3,-8.85,-7.62,-6.9,-6.42]+[i*.165 for i in range(-36,37)]
    xs += [-u for u in reversed(xs[:7])]
    ys = [-31,-22,-16,-13,-11,-9.7,-8.8,-8,-7.5,-7.1]+[i*.16 for i in range(-42,32)]
    ys += [5.24,5.67,6.1,6.8,7.4,8.3,9.2,10.35,11.6,12.08]
    grid = []
    for j,y in enumerate(ys):
        row=[]
        for i,x in enumerate(xs):
            outer = max(abs(x)-6,abs(y)-6,0)
            temple = saturate((abs(x)-5.8)/2)
            shake = min(.075,.040+.015*outer)
            crest = 1.26*sin(.67*x)+.51*sin(1.42*x+.7)-.031*x*x
            row.append((x+rand.uniform(-shake,shake)*(1-.84*temple)+.39*sin(y*.69+x)*saturate((abs(x)-5)/4),
                        y+rand.uniform(-shake,shake)+saturate((y-6)/6)*crest))
        grid.append(row)
    for j,(lower,upper) in enumerate(zip(grid,grid[1:])):
        for i in range(len(xs)-1):
            a,bottom,c,d = lower[i],lower[i+1],upper[i+1],upper[i]
            x,y = a
            vein = sin(.87*y-.37*x+.31*sin(x*1.41))
            k = 0
            if abs(x)>5.6 or y < -6.55 or y>5.2:
                k = 1 if vein<-.1 else 0
                if vein > .87: k = 2
            else:
                # A recessed west face is entirely in shadow at this hour.
                # Bake the skylight from the left into five mineral tones.
                u = (a[0]+c[0])*.5
                v = (a[1]+c[1])*.5
                dx = (shape(u+.18,v) - shape(u-.18,v))/.36
                dy = (shape(u,v+.18) - shape(u,v-.18))/.36
                sky = (.58*dx - .76*dy + .24) / hypot(dx,dy,1.)
                sky += .13 * (shape(u,v)-1.66)
                k = 4 if sky<-.38 else 1 if sky<.04 else 0 if sky<.42 else 2 if sky<.91 else 3
            if j>=len(ys)-3 or (y>6.1 and vein>.25 and j>=len(ys)-5): k=3
            if hypot((abs(x)-2.64)/1.62,y/.80)<.99: k=4
            if abs(x)<2.18 and abs(y+4.11+.066*x*x-.07*cos(3*x))<.115: k=4
            pts = [relief(p) for p in (a,bottom,c,d)]
            if rand.random()<.5: pts=pts[1:]+pts[:1]
            m.face(stone[k], *pts)
    # Return the shoulders and crest into the ridge rather than leaving
    # a silhouette edge when viewed on the uphill switchback.
    for strip in (grid[-1], [row[0] for row in grid], [row[-1] for row in grid]):
        for p,q in zip(strip,strip[1:]):
            def back(point):
                x,y=point
                return world(.84*x, y-5, -17)
            m.face(stone[1], relief(q), relief(p), back(p), back(q))
    attach(g,b,m)
    # Share the original cliff grain, projected in world space. This also
    # keeps striation scale constant as the triangles grow at the skyline.
    for p in g["meshes"][0]["primitives"][-len(stone):]:
        mat = g["materials"][p["material"]]["pbrMetallicRoughness"]
        mat.update(baseColorTexture={"index":0},roughnessFactor=.94)
        uv = g["accessors"][p["attributes"]["TEXCOORD_0"]]
        offset = g["bufferViews"][uv["bufferView"]]["byteOffset"]
        for i,(x,y,z) in enumerate(rows(g,b,p["attributes"]["POSITION"])):
            struct.pack_into("<2f", b, offset+8*i, .32*z+.065*x, .32*y-.055*z)
    # The two lids meet at the lash line. Their outside edges disappear
    # into the socket as the joints retract. The amber mineral stays fixed.
    eyes = blank()
    amber = eyes.mat("Honey quartz", (1.,.49,.082), .97)
    gold = eyes.mat("Morning light", (1.,.94,.58), 1.)
    upper = eyes.mat("Brow shield", (.132,.178,.225))
    lower = eyes.mat("Lower lid", (.223,.265,.281))
    for sign in (-1,1):
        for i in range(-17,17):
            def edge(n, band):
                t = n/17
                x = sign*(2.64+1.3*t)
                curve = 1-t*t
                lash = -.025+.115*t-.134*curve
                levels = (lash-.251*curve, lash+.655*curve, lash-.74, lash-.031,
                          lash+.032, lash+.94)
                return world(x,levels[band],(.777 if band<2 else .901)+.12*curve)
            for mat,lo in [(amber,0),(lower,2),(upper,4)]:
                pts = [edge(i,lo),edge(i+1,lo),edge(i+1,lo+1),edge(i,lo+1)]
                eyes.face(mat,*(pts if sign>0 else pts[::-1]))
        eyes.gem(gold, world(sign*2.64,.012,.922),(.036,.365,.31),12)
    attach(g,b,eyes)
    assert len(g['meshes'][0]['primitives'])==18


def runnel(m, mat, x, z, y, w, depth, height, bevel):
    # Stepped trapezoidal cross section, top face upwards.
    pts = [(x-w+bevel,z-depth),(x-w,z-depth+bevel),(x-w,z+depth-bevel),(x-w+bevel,z+depth),
           (x+w-bevel,z+depth),(x+w,z+depth-bevel),(x+w,z-depth+bevel),(x+w-bevel,z-depth)]
    base = [(u,y-height,v) for u,v in pts]
    rim = [(u,y,v) for u,v in pts]
    m.face(mat,*rim)
    m.face(mat,*base[::-1])
    for i in range(8):
        m.face(mat,base[i-1],base[i],rim[i],rim[i-1])


def rails(g,b):
    m=blank()
    blue=m.mat("Gorge slate",(.086,.13,.163))
    crust=m.mat("Cut sandstone",(.383,.269,.14))
    # The 38.5m filaments are centered on each cap. Mortise a lintel under
    # each, leaving the continuous guide at landing height visible.
    for z in (.94,6.66):
        for i in range(7):
            x=-25.35+5.5*i
            runnel(m,blue,x,z,12.04,2.748,.167,.294,.04)
            runnel(m,crust,x,z,11.96,2.735,.184,.043,.057)
            for s in (-1,1):
                runnel(m,blue,x+2.46*s,z,12.05,.29,.218,.42,.075)
                runnel(m,crust,x+2.41*s,z,12.06,.063,.215,.182,.04)
    attach(g,b,m)


def column(g,b,w,d):
    m=blank()
    inlay=m.mat("Oxidised channel",(.034,.113,.125))
    key=m.mat("Weathered brass",(.67,.342,.081))
    seam=m.mat("Terra vein",(.72,.97,.90),.53)
    for s in (-1,1):
        z=s*(d-.236)
        runnel(m,inlay,0,z,.009,w-.048,.132,.13,.073)
        for side in (-1,1):
            runnel(m,key,0,z+side*.13,.012,w-.105,.019,.06,.012)
            runnel(m,key,side*(w-.17),z,.016,.105,.144,.058,.051)
        runnel(m,seam,0,z,.014,w-.241,.055,.058,.031)
        # Three facets of the Terra sign meet along a flush mineral cut.
        for i in (-1,0,1):
            x=i*.226
            m.face(seam,(x-.09,.017,z),(x,.017,z+.121),(x+.09,.017,z),(x,.017,z-.121))
    attach(g,b,m)


def guide(g,b,w,d):
    # Preview on a projected future deck must stay distinct from the inlay
    # on the live stone. Keep sight lines open over a raised trio.
    m=blank()
    mat=m.mat("Projected seam",(.92,1.,.99),.21)
    for sign in [-1,1]:
        z=sign*(d-.236)
        runnel(m,mat,0,z,.018,w-.093,.051,.037,.031)
        for s in (-1,1):
            runnel(m,mat,s*(w-.119),z-sign*.108,.02,.036,.186,.04,.023)
    g["meshes"][0]["primitives"].clear()
    attach(g,b,m)


def main():
    STAGE.mkdir(parents=True,exist_ok=True)
    entries={}
    def bake(name,fn,*args):
        path=MODELS/(name+".glb")
        file=Path("assets")/path
        g,b=unpack(file.read_bytes())
        if SOURCE in g.get("extras",{}):
            g=json.loads(zlib.decompress(b64decode(g["extras"][SOURCE])))
            # Embedded cliff texture may end inside the last aligned BIN word.
            del b[(g["buffers"][0]["byteLength"]+3)&~3:]
        original=json.dumps(g,separators=(",",":")).encode()
        g.setdefault("extras",{})[SOURCE]=b64encode(zlib.compress(original,9)).decode()
        fn(g,b,*args)
        new=pack(g,b)
        (STAGE/file.name).write_bytes(new)
        entries[path.as_posix()]=dict(bytes=len(new), fingerprint=sha256(new).hexdigest(),
            primitives=len(g["meshes"][0]["primitives"]),geometry_sha256=geometry(g,b))
        if "--install" in sys.argv:
            file.write_bytes(new)
    bake("Ridge04_11_8",guardian)
    bake("Ridge09_10_8",rails)
    source=Path("gameplay/areas/hollow-mountains/mountain_map.rs").read_text()
    columns=json.loads("["+source.split("pub const COLUMNS:")[1].split("= &[")[1]
                       .split("];")[0].strip().rstrip(",")+"]")
    for i,(_,_,w,d,_) in enumerate(columns):
        bake(f"Column{i}",column,w,d)
        bake(f"Ghost{i}",guide,w,d)
    (STAGE/"catalog.json").write_text(json.dumps(entries,indent=2))
    print("Staged",len(entries),"mountain meshes")


if __name__=="__main__":
    main()

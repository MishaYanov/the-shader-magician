"""Rebuild the fitted bronze, relief carving and stonework for the two gates.

Trim lives on the original mesh so it follows the same hinges and colour wave.
Rebuilding strips the previous trim block, leaving the imported surfaces intact.
"""
from math import cos, sin, pi, tau
from pathlib import Path

from city_clockwork import blank, attach, pack, unpack, rows

BASE = Path(__file__).resolve().parents[1] / "assets/models"


def trim(path, draw, *args):
    path = BASE / (path + ".glb")
    raw = path.read_bytes()
    doc, buf = unpack(raw)
    stacks = [buf, doc["materials"], doc["accessors"], doc["bufferViews"],
              doc["meshes"][0]["primitives"]]
    origin = doc.setdefault("extras", {}).setdefault("brushwork", list(map(len, stacks)))
    for stack, length in zip(stacks, origin, strict=True):
        del stack[length:]
    m = blank()
    m.mat("Shadow", (.047, .023, .023))
    m.mat("Aged", (.245, .108, .041))
    m.mat("Edge", (.91, .55, .18), .055)
    m.mat("Inlay", (.027, .113, .113))
    m.mat("Chased", (.53, .27, .073))
    draw(m, doc, buf, *args)
    attach(doc, buf, m)
    result = pack(doc, buf)
    if result != raw:
        path.write_bytes(result)


def leaf(m, base, tip, width, front, metal="Chased", edge="Edge"):
    mid = tuple((a + b) * .5 for a, b in zip(base, tip))
    peak = tuple(a + b for a, b in zip(mid, front))
    for sign, mat in ((1, edge), (-1, metal)):
        p = tuple(a + b * sign for a, b in zip(mid, width))
        m.face(mat, base, p, peak)
        m.face(mat, peak, p, tip)


def gate(m, doc, buf, sign):
    # Distances measured out from the centre seam on either door leaf.
    def p(x, y, z):
        return (sign * (2.10 - x), 2.13 + y, z)

    for cx, n in ((0, 32), (1.23, 64)):
        def at(a, r, z):
            return p(cx + cos(a)*r, sin(a)*r, z)

        # Crop the two intersecting rims into one continuous scalloped frame.
        def rim(a, r, z):
            x = cx + cos(a)*r
            x = min(.615, x) if cx == 0 else max(.615, x)
            return p(x, sin(a)*r, z)

        profile = [(.0, .205), (.395, .205), (.46, .216), (.493, .229), (.515, .217),
                   (.584, .221), (.604, .279), (.623, .284), (.641, .265),
                   (.679, .249), (.708, .19), (.745, .117)]
        for i in range(n):
            a = -pi/2 + i*tau/64
            b = a + tau/64
            for j, mat in enumerate(("Inlay", "Inlay", "Chased", "Aged", "Shadow", "Aged",
                                     "Edge", "Chased", "Inlay", "Aged", "Shadow")):
                q, r = profile[j:j+2]
                if j == 0:
                    m.face(mat, rim(a,*q), rim(b,*r), rim(a,*r))
                else:
                    m.face(mat, rim(a,*q), rim(b,*q), rim(b,*r), rim(a,*r))
            if i % 4 == 2:
                w = .073 if i % 8 == 2 else .047
                leaf(m, at(a,.05,.221), at(a,.414 if w>.05 else .289,.231),
                     (-sign*sin(a)*w, -cos(a)*w, 0), (0,0,.043))
            if i % 4 == 0 and abs(cx + .651*cos(a) - .615) > .047:
                m.gem("Edge", at(a,.652,.263), (.017,.017,.019))
        m.gem("Edge", p(cx if cx else .021,0,.25), (.054 if cx else .018,.055,.02))
    for s in (-1,1):
        # Two stems meet at the pierced drop above and below each join.
        for dx in (-1,1):
            def tendril(t):
                return p(.615 + dx*(.015 + .89*t), s*(.436+.42*sin(t*pi*.625)), .22)
            for i in range(16):
                m.tube("Chased", tendril(i/16), tendril((i+1)/16), .023-i*.001, .022-i*.001, 5)
            for k in range(4):
                t = .16 + k*.205
                x,y,z = tendril(t)
                leaf(m, (x,y,z), (x-dx*sign*.096,y+s*(.205-.023*k),z-.03),
                     (.052,.014*s*dx*sign,0), (0,0,.05))
        x,y,z = p(.615,.562*s,.242)
        leaf(m, (x,y-.19,z), (x,y+.19,z), (.09,0,0), (0,0,.05), "Aged")
        m.gem("Inlay", (x,y,.296), (.041,.07,.024))


def petals(m, doc, buf):
    # One paint jar with a live reference to the flower on the statue.
    m.mat("Rouge", (.92,.048,.035))
    m.mat("Rose", (.54,.013,.032))
    x = -1.064
    for y,h,r,R,mat in [(0,.035,.092,.102,"Aged"),(.035,.16,.094,.123,"Inlay"),
                        (.16,.182,.123,.08,"Chased"),(.182,.23,.08,.08,"Inlay"),
                        (.23,.25,.092,.09,"Edge")]:
        m.tube(mat,(x,y,.18),(x,h,.18),r,R,14)
    m.tube("Inlay",(x,.21,.18),(x-.068,.49,.27),.014,.009)
    for i in (-1,1):
        leaf(m,(x-.018,.282,.2),(x+i*.159,.366,.247),(0,.046,0),(0,0,.027),"Inlay","Chased")
    x -= .068
    for i in range(8):
        a = i*tau/8
        leaf(m,(x,.49,.275),(x+cos(a)*.144,.49+sin(a)*.144,.317),
             (sin(a)*.044,-cos(a)*.044,0),(0,0,.033),"Rose","Rouge")
    m.gem("Edge",(x,.49,.32),(.052,.052,.026),10)


def rod(m, doc, buf):
    m.mat("Basalt", (.089,.08,.089))
    m.mat("Ash", (.225,.196,.19))
    for i in range(10):
        a,b = i*tau/10+.011,(i+1)*tau/10-.011
        def at(t, r, y):
            return (cos(t)*r, y, sin(t)*r)
        section = [(.672,-2.16),(.672,-1.76),(.64,-1.708),(.58,-1.696),
                   (.537,-1.62),(.518,-1.607),(.29,-1.607)]
        for j, mat in enumerate(("Basalt","Ash","Chased","Basalt","Aged","Ash")):
            p,q = section[j:j+2]
            m.face(mat, at(a,*p),at(b,*p),at(b,*q),at(a,*q))
        c=(a+b)*.5
        for t in (a,b):
            m.face("Basalt",at(t,.29,-2.16),*[at(t,*pair) for pair in section])
        if i % 2 == 0:
            leaf(m,at(c,.194,-.56),at(c,.382,-.011),
                 (-sin(c)*.123,0,cos(c)*.123),(cos(c)*.11,0,sin(c)*.11),"Aged")
            m.gem("Edge",at(c,.382,-.011),(.027,.032,.027))
            leaf(m,at(c,.16,-.48),at(c,.38,-.83),
                 (-sin(c)*.082,0,cos(c)*.082),(cos(c)*.051,0,sin(c)*.051),"Chased","Aged")


def inlays(m, doc, buf):
    # Follow the actual tessellated contours, including the risers.
    pts = rows(doc,buf,doc["meshes"][0]["primitives"][0]["attributes"]["POSITION"])
    for k in range(0,len(pts),4):
        a,b,c,d = pts[k:k+4]
        def point(p,q,t):
            return tuple(x+(y-x)*t+(.012 if j==1 else 0) for j,(x,y) in enumerate(zip(p,q)))
        for u,v in ((.025,.144),(.856,.975)):
            m.face("Chased",point(a,b,u),point(a,b,v),point(d,c,v),point(d,c,u))


def sanctuary(m, doc, buf):
    for i in range(5):
        y,z,w = 14.15+.15*i,-51.995-.43*i,3-.16*i
        for s in (-1,1):
            # Leave the ray open along the central gutter.
            for offset, mat in ((.012,"Chased"),(.086,"Aged")):
                m.tube(mat,(.235*s,y-offset,z+.004),((w-.06)*s,y-offset,z+.004),.013,.013,6)
            for j in range(1,6):
                x=s*(.23+j*(w-.32)/5)
                leaf(m,(x-.078,y-.05,z+.012),(x+.078,y-.05,z+.012),(0,.035,0),(0,0,.018))
    for s in (-1,1):
        x = s*3.35
        for r,mat,w in ((.382,"Aged",.061),(.332,"Edge",.023),(.291,"Chased",.018)):
            m.ring(mat,(x,14.19,-52.166),(0,0,1),r,w,32)
        for i in range(12):
            a=i*tau/12
            r=.293 if i%3==0 else .216
            leaf(m,(x,14.19,-52.154),(x+cos(a)*r,14.19+sin(a)*r,-52.156),
                 (-sin(a)*.047,cos(a)*.047,0),(0,0,.053))
        m.gem("Edge",(x,14.19,-52.102),(.058,.058,.032))


if __name__ == "__main__":
    for i in range(2):
        trim(f"stillwind/Door{i}",gate,1-2*i)
    trim("stillwind/Studio",petals)
    for i in range(15):
        trim(f"chapel/rod-{i}",rod)
    trim("chapel/inlays",inlays)
    trim("chapel/sanctuary",sanctuary)
    # Keep the pair of suspended gulls over the left stair buttress.
    # At the origin their wing tips cover the sun lock from the last relay.
    import json
    scene = BASE.parent / "scenes/chapel-of-light.json"
    data = json.loads(scene.read_bytes())
    pair = next(e for e in data["entities"] if e["key"] == "chapel-gulls")
    if pair["transform"]["position"] == [0.,0.,0.]:
        pair["transform"]["position"] = [-1.98, 0.47, 0.]
        scene.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n",
                         encoding="utf8", newline="\n")

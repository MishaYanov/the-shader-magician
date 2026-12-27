"""Relief carving for the Forest and the Valley woodcarver's bench."""

from math import cos, sin, tau, dist, hypot


def leaf(m, light, shade, base, tip, width):
    """Fold a lancet along the vein, with a broader heel than tip."""
    x, y, z = base
    u, v, w = tip
    length = hypot(v-y, u-x)
    dx, dy = width * (y-v)/length, width * (u-x)/length
    mid = (x*.56+u*.44, y*.56+v*.44, z*.56+w*.44)
    vein = (*mid[:2], mid[2] + width*.48)
    for s, mat in ((1, light), (-1, shade)):
        edge = (mid[0]+s*dx, mid[1]+s*dy, mid[2])
        a, b = (base, tip) if s > 0 else (tip, base)
        m.face(mat, a, vein, edge)
        m.face(mat, vein, b, edge)


def grain(m):
    # Long raised splinters follow the existing cut of each twisted root.
    # They stay attached through withdrawal and share its original pivot.
    heart = m.mat("Chestnut", (.198, .081, .035))
    shade = m.mat("Bark cleft", (.083, .032, .018))
    for _, a, b, c in m.tris[:]:
        a, b, c = max(((a,b,c), (b,c,a), (c,a,b)), key=lambda t: dist(*t[:2]))
        ab = [v-u for u,v in zip(a,b)]
        ac = [v-u for u,v in zip(a,c)]
        normal = [ab[i-2]*ac[i-1]-ab[i-1]*ac[i-2] for i in range(3)]
        size = hypot(*normal)
        if size < .055 or dist(a,b) < .49 or min(a[1],b[1]) > 4.6:
            continue
        def point(t, s, height=0):
            return tuple(a[i] + t*ab[i] + s*ac[i] + height*normal[i]/size for i in range(3))
        near, far = point(.065,.16), point(.78,.135)
        for side in (-1,1):
            # Double-sided wood imports can have reversed winding.
            crest = point(.32,.19,side*.018)
            m.face(heart, near, crest, point(.28,.33))
            m.face(heart, crest, far, point(.28,.33))
            m.face(shade, far, crest, point(.37,.058))
            m.face(shade, crest, near, point(.37,.058))


def oak(m):
    grain(m)
    walnut = m.mat("Carved walnut", (.116, .042, .019))
    cut = m.mat("Cut edge", (.29, .124, .045))
    brass = m.mat("Aged brass", (.56, .304, .082))
    shadow = m.mat("Recess", (.051, .022, .016))
    amber = m.mat("Honey", (.82, .439, .125))
    # The trunk falls away behind the sockets. Grow an integral burl out
    # from inside it. Panel <= 2.05, foliage <= 2.093. The sockets sit at 2.07,
    # and the game places each bough a further .025 forward.
    half = [(0,.17),(.45,.34),(.72,.64),(.82,1.08),(.84,1.94),
            (.79,2.38),(.61,2.68),(.32,2.89),(0,3.19)]
    profile = half + [(-x,y) for x,y in half[-2:0:-1]]
    last = None
    for k, z, mat in ((1.25,1.13,None),(1.14,1.87,walnut),(1.055,2.026,cut),
                      (1.0,2.049,walnut),(.976,2.05,brass),(.948,2.048,cut),
                      (.91,2.035,shadow)):
        row = [(x*k,1.58+(y-1.58)*k,z) for x,y in profile]
        if last:
            for j in range(len(row)):
                m.face(mat, last[j-1], last[j], row[j], row[j-1])
        last = row
    for j in range(len(row)):
        m.face(walnut, (0,1.58,2.035), row[j-1], row[j])
    # A sapling in the recess ties all three puzzle pieces to the same root.
    m.tube(brass,(0.,.69,2.041),(0.,2.535,2.041),.028,.015,7)
    for s in (-1,1):
        leaf(m,amber,brass,(0.,.71,2.046),(s*.256,.576,2.045),.036)
        leaf(m,brass,cut,(0.,.858,2.046),(s*.191,.82,2.043),.03)
    # Mirrored sprays stay outside the three movable glyphs.
    for s in (-1,1):
        for k in range(3):
            base = (s*(.69-.151*k),2.49+.158*k,2.046)
            leaf(m, brass, cut, base, (base[0]-.227*s,base[1]+.021,2.054),.048)
            leaf(m, cut, brass, base, (base[0]-.074*s,base[1]+.203,2.049),.051)
        for k in range(2):
            leaf(m, brass, cut, (.08*s,.31,2.045), (s*(.55+.051*k),.55+.212*k,2.046),.047)
    leaf(m, amber, brass, (0,2.61,2.044), (0,3.064,2.047), .098)


def bough(m):
    # Give the tracings bronze sides and a polished back. The exact
    # triangle / circle / diamond holes and front colors remain intact.
    bronze = m.mat("Lost wax", (.406, .176, .047))
    patina = m.mat("Verdigris", (.034, .22, .168))
    edges = {}
    # Two gold strokes, then the terminal and finally the teal pivot.
    original = m.tris[:]
    m.tris.clear()
    for i, (mat, a, b, c) in enumerate(original):
        pivot = mat != original[0][0]
        side = patina if pivot else bronze
        depth = .041 if pivot else (.033 if i >= 4 else .024 + .002*(i//2))
        front = [(*p[:2], depth) for p in (a,b,c)]
        back = [(*p[:2], .004 + (.041-depth)*.21) for p in (a,b,c)]
        m.face(mat, *front)
        m.face(mat, *back[::-1])
        for j in range(3):
            key = tuple(sorted((front[j-1],front[j])))
            if key in edges:
                del edges[key]
            else:
                edges[key] = (side,front[j],front[j-1],back[j-1],back[j])
    for edge in edges.values():
        m.face(*edge)


def whistle(m):
    m.tris.clear()
    wood = m.mat("Rosewood", (.245, .064, .023))
    brass = m.mat("Burnished brass", (.68, .333, .067))
    rim = m.mat("Gilt edge", (.91, .59, .184))
    enamel = m.mat("Enamel", (.046, .441, .37), glow=.17)
    bore = m.mat("Bore", (.016, .007, .005))
    # Turn the call around its original X axis, starting inside the mouth.
    profile = [(-.171,.012,bore),(-.19,.012,bore),(-.19,.024,brass),
               (-.179,.027,rim),(-.119,.033,wood),(-.113,.034,brass),
               (-.11,.044,rim),(-.093,.059,brass),(-.086,.065,rim),
               (-.071,.065,brass),(-.068,.061,rim),(-.054,.061,enamel),
               (-.051,.065,rim),(.091,.065,wood),(.094,.062,rim),
               (.108,.062,enamel),(.111,.065,rim),(.127,.065,brass),
               (.134,.061,rim),(.139,.053,brass),(.16,.049,wood),
               (.174,.035,wood),(.18,.016,brass)]
    prev = None
    for x, r, mat in profile:
        row = [(x, r*cos(tau*j/20)-.032, r*sin(tau*j/20)) for j in range(20)]
        if prev:
            for j in range(20):
                m.face(mat, prev[j-1], prev[j], row[j], row[j-1])
        else:
            m.face(bore, *row[::-1])
        prev = row
    m.face(enamel, *row)
    # Finger holes face up and towards the path on the approach.
    for x in (-.023, .019, .061):
        def radial(r):
            return (x,.8*r-.032,.6*r)
        m.tube(brass, radial(.061), radial(.066), .016,.014,14)
        m.tube(bore, radial(.065), radial(.0666), .011,.011,14)
    for s in (-1,1):
        leaf(m, rim, brass, (.014,-.032,.065), (.014+.063*s,-.031,.065), .012)


def studio(m):
    # Sample the original brass and timber so the whole frame remains
    # subject to the Valley color transition. Leave the canvas untouched.
    wood, brass = list(dict.fromkeys(t[0] for t in m.tris))[::2][:2]
    cream = list(dict.fromkeys(t[0] for t in m.tris))[3]
    for s in (-1,1):
        y = .513 + .415*s
        m.tube(wood, (-.8,y,-.002), (.327,y,-.002), .016,.016,10)
        for t in (-1,1):
            x = -.236 + .548*t
            if s > 0:
                m.tube(brass, (x,.092,-.03), (x,.94,-.03), .023,.023,10)
            m.tube(brass, (x,y,-.025), (x,y,.017), .047,.041,12)
            m.gem(cream, (x,y,.019), (.027,.027,.013), 8)
            for q in (-1,1):
                leaf(m, cream, brass, (x-.044*t,y,.009),
                     (x-.19*t,y+.024*q,.006),.011)
        for j in range(9):
            x = -.236+.071*(j-4)
            m.gem(brass, (x,y,.013), (.014,.012,.007), 6)
    # A pair of carved wings crest the top rail.
    for s in (-1,1):
        for j in range(3):
            leaf(m, cream, brass, (-.236+s*.023,.94,.004),
                 (-.236+s*(.105+j*.078),1.055-j*.044,-.008),.023)
    m.gem(brass, (-.236,.958,.01),(.048,.089,.021),8)


def build(art):
    oak(art("forgotten-forest/OldOak"))
    for name in ("Roots", "Bark"):
        grain(art("forgotten-forest/"+name))
    for i in (1, 2, 3):
        bough(art(f"forgotten-forest/Bough{i}"))
    whistle(art("forgotten-forest/Whistle"))
    studio(art("stillwind/Studio"))

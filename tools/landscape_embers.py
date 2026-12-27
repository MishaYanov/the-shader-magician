"""Gardens rooted in the basalt banks, foundry courts and clock bridge."""
from math import cos, sin, tau
from random import Random


def _leaf(m, colors, base, angle, reach, rise, width, bend):
    """Fold each blade along a curved midrib. The tip can droop past its root."""
    x, y, z = base
    u, v = cos(angle), sin(angle)

    def pt(t, side):
        across = width * side
        return (x + t*reach*u - across*v,
                y + t*rise + (4*t*(1-t))*bend - abs(across)*.46,
                z + t*reach*v + across*u)

    tip = pt(1, 0)
    for i, side in enumerate([-1, 1]):
        a, b = pt(.32, side), pt(.71, side*.68)
        c, d = pt(.32, 0), pt(.71, 0)
        mat = colors[i]
        m.face(mat, base, a, c)
        m.face(mat, c, a, b, d)
        m.face(mat, d, b, tip)


def _crown(m, rng, leaves, root, size, count=14):
    for i in range(count):
        inner = i / count
        _leaf(m, leaves[i % 2:i % 2+2], root, i*2.4 + rng.uniform(-.24, .24),
              size*(.96 - .65*inner)*rng.uniform(.7, 1.12),
              size*(inner - .23), size*rng.uniform(.09, .17), size*(.34 - .19*inner))


def _spray(m, rng, leaves, root, length, direction, count):
    """Paired leaves on one trailing vine."""
    x, y, z = root
    p = root
    for i in range(count):
        t = (i+1)/count
        q = (x + length*(direction*t + .059*sin(t*7)), y-length*t, z+.16*sin(t*2.4))
        m.tube(leaves[0], p, q, .021, .018, 5)
        for a in (0, tau*.5):
            _leaf(m, leaves[:2] if i%2 else leaves[1:], q, a + rng.uniform(-.6, .6),
                  (.29-.14*t)*rng.uniform(.74, 1.18), -.16, .107-.05*t, .059)
        p = q


def _flower(m, colors, root, size, lean):
    x, y, z = root
    p = x + lean*size, y + size, z
    m.tube(colors[0], root, p, size*.036, size*.02, 6)
    for i in range(6):
        _leaf(m, colors[1:3], p, tau*i/6, size*.28, size*(.134+.07*(i%2)),
              size*.092, -.03*size)
    m.gem(colors[-1], p, (size*.106, size*.173, size*.106), 7)


def caverns(m):
    rng = Random(147)
    stone = m.mat("Cool shale", (.026, .047, .105))
    shadow = m.mat("Damp moss", (.019, .097, .122))
    leaves = (shadow, m.mat("Fan fern", (.014, .24, .233)),
              m.mat("Salt fern", (.066, .446, .365), .12))
    cap = m.mat("Glass bells", (.049, .378, .401), .24)
    rim = m.mat("Phosphor", (.185, .978, .738), .47)
    stalk = m.mat("Gills", (.198, .503, .413), .18)

    # Ray intersections on the front faces of land0 through land25 in world space.
    # Leave the glass spans, gold ridges, breach seams and exit drop uncovered.
    banks = [
        (1.85,-1.45,.421), (5.81,-1.04,.971), (8.4,-1.81,1.68),
        (26.2,-1.45,1.077), (34.25,-1.04,1.155), (46.8,-1.81,1.658),
        (76.4,-1.45,1.162), (92.6,-1.04,1.279), (99.2,-1.81,1.465),
        (106.2,-1.27,1.453), (120.3,-1.45,.86), (134.2,-1.04,1.065),
        (150.5,-1.81,1.159), (167.2,-1.27,1.453), (194.4,-1.04,.86),
        (228.1,-1.27,1.419), (259.9,-1.04,1.278), (275.5,-1.81,1.648),
        (299.2,-5.27,1.059), (305,-5.45,1.071)
    ]
    for i, (x,y,z) in enumerate(banks):
        # A shelf anchors a colony, with the tallest growth in the deepest pockets.
        s = rng.uniform(.74, 1.12) if y < -1.4 else .72
        m.gem(stone, (x,y,z+.09), (.99*s,.33*s,.53*s), 7)
        root = (x,y+.105*s,z+.39*s)
        m.gem(shadow, root, (.76*s,.134*s,.266*s), 9)
        _crown(m, rng, leaves, root, .62*s)
        if i%3 != 1:
            _spray(m, rng, leaves, (x,y,z+.55*s), rng.uniform(.66,1.44), -.18, 6)
        for j in range(2 + i%4):
            a = rng.uniform(-.51,.51)
            h = rng.uniform(.26,.66)*s
            u, v = x+a*s, z+.46*s
            w = h*rng.uniform(.31,.48)
            m.tube(stalk, (u,y+.06*s,v), (u,y+h,v), .037*s, .026*s, 6)
            m.tube(rim, (u,y+h-.06*w,v), (u,y+h+.11*w,v), w*.86, w, 10)
            m.tube(cap, (u,y+h+.11*w,v), (u,y+h+.61*w,v), w, w*.63, 10)
            m.tube(stalk, (u,y+h+.61*w,v), (u,y+h+.74*w,v), w*.63, w*.18, 10)


def city(m):
    rng = Random(351)
    basalt = m.mat("Carved slate", (.083, .125, .169))
    clay = m.mat("Fired clay", (.386, .137, .065))
    brass = m.mat("Patinated bronze", (.561, .308, .094))
    earth = m.mat("Compost", (.066, .039, .032))
    leaves = (m.mat("Laurel", (.022,.108,.097)), m.mat("Bay", (.044,.244,.163)),
              m.mat("Lime", (.202,.405,.137)))
    rose = m.mat("Briar", (.695,.207,.212))
    coral = m.mat("Wild rose", (.944,.528,.337))
    pollen = m.mat("Pollen", (.967,.743,.328))
    # Rest the planters inside shop collision footprints or beyond the road boundary.
    for side in (-1, 1):
        for x, z, r in [(3.74,13.36,.447), (8.24,5.58,.44), (11.71,-5.77,.45),
                        (15.98,5.6,.482), (15.3,-6.03,.47), (22.41,-11.4,.455),
                        (6.0,-13.34,.49), (27.83,9.1,.71), (27.85,-4.71,.56)]:
            x *= side
            for mat, a, b, lo, hi in [
                (basalt, -.074, .27, .98, .89), (clay, .27, 1.06, .73, .96),
                (brass, 1.06, 1.18, 1, .98), (earth, 1.18, 1.205, .857, .83)
            ]:
                m.tube(mat, (x,r*a,z), (x,r*b,z), r*lo, r*hi, 10)
            root = x, r*1.2, z
            _crown(m, rng, leaves, root, r*1.59, 23)
            for j in range(3):
                _flower(m, (leaves[0], rose, coral, pollen), root, r*rng.uniform(1.05,1.74),
                        (j-1)*.61)

    # Ivy rooted on the south eave vertices of the oven, workshops and lodges.
    for x,y,z in [(-2.802,2.515,13.002), (-18.031,2.948,10.438),
                  (16.075,2.751,10.402), (-19.766,3.532,-6.37),
                  (20.608,2.861,-5.842), (-8.496,2.358,-5.413),
                  (-11.657,2.137,10.951), (11.23,2.358,-5.619), (11.371,2.137,10.907)]:
        m.gem(leaves[0], (x,y,z), (.57,.168,.274), 9)
        _crown(m, rng, leaves, (x,y+.04,z), .659, 18)
        for j in (-1,0,1):
            _spray(m, rng, leaves, (x+.262*j,y,z+.151), rng.uniform(.75,1.83), .21*j, 7)

    # Wild growth in the broken fountain's low slate rim.
    for a in [.26, .42, 1.26, 2.64, 2.86, 3.85, 5.11, 5.24, 5.42]:
        p = 2.79*cos(a), .142, 2.79*sin(a)
        _crown(m, rng, leaves, p, rng.uniform(.375,.604), 16)


def ascent(m):
    rng = Random(819)
    granite = m.mat("Blue granite", (.074,.094,.208))
    leaves = (m.mat("Night fern", (.029,.075,.145)), m.mat("Stargrass", (.069,.275,.299)),
              m.mat("Silver frost", (.294,.506,.576), .17))
    pearl = m.mat("Mother of pearl", (.688,.826,.981), .24)
    sky = m.mat("Moonflower", (.244,.603,.803), .26)
    honey = m.mat("Morning gold", (1.,.674,.237), .42)
    brass = m.mat("Sun metal", (.637,.35,.115))
    # Outboard of the three lanes, at the foot of each existing lantern pier.
    for side in (-1,1):
        for d in (0,8,16,24,40,48,56,64):
            y, z = d*.25, -d
            x = side*5.57
            m.tube(granite, (x,y-.53,z), (x,y+.06,z), .239,.526, 8)
            m.tube(brass, (x,y+.06,z), (x,y+.118,z), .545,.524, 8)
            root = x, y+.1, z
            _crown(m, rng, leaves, root, rng.uniform(.767,1.03), 24)
            if d%16 == 0:
                _spray(m, rng, leaves, (x,y+.1,z+.472), 1.13, .27*side, 7)
            for j in range(3):
                _flower(m, (leaves[1],sky,pearl,honey), (x,y+.109,z+.248*(j-1)),
                        rng.uniform(.727,1.267), side*(.09+j*.247))

    # The two causeways scroll and converge. Only the fixed -15 m vault ridge
    # carries roots, well behind the moving skyline, actors and spell exchange.
    for offset, y, s in [(-17.04,-4.25,2.63), (-9.94,-2.72,1.47), (-7.1,-1.41,2.15),
                         (5.68,-3.70,1.74), (7.1,-1.79,2.69), (11.36,-2.42,1.5),
                         (17.04,-4.22,3.26)]:
        x = 200 + offset
        p = x, y-.12, -14.94
        m.gem(granite, p, (s*.7,s*.31,.32), 9)
        _crown(m, rng, leaves, p, s, 20)
        for j in range(3):
            _flower(m, (leaves[0],leaves[1],leaves[2],brass), p, s*rng.uniform(.7,1.11), (j-1)*.56)

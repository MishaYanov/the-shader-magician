"""The lamplighter's brasswork and gemcutter's instruments. GLB coordinates are Y-up."""
from math import cos, sin, tau


def _loft(m, colors, rows):
    """Join corresponding points of closed profiles, including the two end caps."""
    m.face(colors[0], *reversed(rows[0]))
    for i, (bottom, top) in enumerate(zip(rows, rows[1:])):
        for j in range(len(top)):
            m.face(colors[i % len(colors)], bottom[j - 1], bottom[j], top[j], top[j - 1])
    m.face(colors[-1], *rows[-1])


def _ember(m, pickup):
    # Preserve the original cloud of floating cinders above the gate lantern.
    m.tris[:] = [t for t in m.tris if pickup and min(p[1] for p in t[1:]) > 2.21]
    scarlet = m.mat("Vermilion", (.95, .057, .009), glow=.35)
    amber = m.mat("Tangerine", (1., .287, .012), glow=.53)
    gold = m.mat("Daffodil", (1., .635, .045), glow=.68)
    white = m.mat("Wick", (1., .913, .42), glow=.82)
    x, y, radius, height = (0., 1.43, .303, .79) if pickup else (.09, 1.075, .79, 2.36)

    def plume(angle, spread, width, length, colors):
        # Petals curl back over the bowl. Offset the tips to expose the hotter core.
        rows = []
        for h, drift, curl, size in [
            (0, .3, 0, .36), (.14, .78, -.08, .88), (.34, 1, 0, 1),
            (.55, 1.07, .32, .72), (.72, .9, .47, .44),
            (.86, .85, .26, .21), (1, 1, -.1, .026),
        ]:
            a = angle + curl
            u = x + radius * spread * drift * cos(a)
            v = radius * spread * drift * sin(a)
            r = width * radius * size
            rows.append([(u + r * cos(a - i * tau / 10), y + h * height * length,
                          v + r * sin(a - i * tau / 10)) for i in range(10)])
        _loft(m, colors, rows)

    for i in range(7):
        plume(tau * i / 7, .636, .365, .63 + .218 * sin(i * 4 + .7),
              [scarlet, scarlet, amber, amber, gold, gold])
    for i in range(3):
        plume(tau * i / 3, .248, .355, .83 + .16 * sin(i * 2),
              [amber, gold, gold, gold, white, white])
    plume(0, .031, .29, 1., [gold, gold, white])
    for i in range(11):
        a = i * 2.4
        r = .835 * radius
        w = (.025 + .019 * (i % 3)) * radius
        m.gem(gold if i % 2 else white, (x + r*cos(a), y + height*(.58 + .036*i), r*sin(a)),
              (w, w*2.4, w), 5)


def _projectile(m, hostile):
    # Local +X follows the trajectory, including Specula reversals.
    m.tris.clear()
    if hostile:
        rim = m.mat("Void", (.14, .013, .32), glow=.2)
        body = m.mat("Ultraviolet", (.54, .027, .99), glow=.53)
        core = m.mat("Corona", (1., .345, 1.), glow=.9)
    else:
        rim = m.mat("Coal", (.98, .085, .006), glow=.3)
        body = m.mat("Ignition", (1., .45, .019), glow=.6)
        core = m.mat("Sunglass", (1., .935, .55), glow=.91)
    # The Echo lance has a cut diamond point. Ignis is a rounder comet.
    curve = [(-.31, .01), (-.05, .24), (.04, .23), (.322, .01)] if hostile else [
        (-.30, .014), (-.155, .133), (.018, .245), (.124, .233), (.236, .172), (.293, .035)]
    facets = 6 if hostile else 16
    _loft(m, [rim, body, core], [
        [(x, r*cos(tau*i/facets), r*sin(tau*i/facets)) for i in range(facets)]
        for x, r in curve
    ])
    for side in (-1, 1):
        # A pair of detached barbs flank the projectile in the overhead view.
        rows = []
        for x, z, r in [(-.305, .312, .006), (-.09, .266, .056), (.071, .225, .066),
                        (.189, .132, .026)]:
            rows.append([(x, .048 + r*cos(i*tau/6), side*z + r*sin(i*tau/6)) for i in range(6)])
        _loft(m, [rim, body, core], rows)
    m.gem(core, (.037, .233, 0), (.174, .092, .108))
    m.gem(rim if hostile else core, (.043, .305, 0), (.102, .031, .057))


def _terra(m):
    # Keep the original Raise glyph aligned with its asymmetric floor socket.
    m.tris[:] = [t for t in m.tris if t[0] == "Ivory"]
    slate = m.mat("Hewn blue", (.081, .155, .222))
    face = m.mat("Slate bevel", (.172, .263, .324))
    joint = m.mat("Recess", (.028, .061, .094))
    brass = m.mat("Hammered brass", (.714, .336, .066))
    shine = m.mat("Brass edge", (.946, .641, .226))
    opal = m.mat("Fire opal", (.971, .211, .017), glow=.21)

    def slab(z, length, width, levels, materials):
        rows = []
        for y, bevel in levels:
            w, d = width - bevel, length - bevel
            c = min(.103, d*.55)
            rows.append([(x, y, z+dz) for x, dz in [
                (-w+c, d), (w-c, d), (w, d-c), (w, -d+c),
                (w-c, -d), (-w+c, -d), (-w, -d+c), (-w, d-c)]])
        _loft(m, materials, rows)

    slab(0, 1.2, .5, [(0, .042), (.07, 0), (.182, 0), (.229, .046),
                     (2.017, .046), (2.063, 0), (2.157, 0), (2.20, .041)],
         [joint, slate, face, slate, joint, slate, face, slate])
    for side in (-1, 1):
        z = .89 * side
        slab(z, .111, .52, [(0, .021), (.049, 0), (2.192, 0), (2.236, .024)],
             [joint, brass, shine, brass])
        for dz in (-.141, .141):
            slab(z+dz, .018, .504, [(.042, 0), (2.208, 0)], [joint, shine])
        for x in (-.354, .354):
            m.tube(joint, (x, 2.227, z), (x, 2.249, z), .076, .062)
            m.gem(shine, (x, 2.251, z), (.045, .028, .045), 6)
        m.gem(opal, (0, 2.244, z), (.164, .061, .068), 8)
        # Brass lozenges within the top panel leave the raised rune clear.
        for a, b in [((-.35, .39), (0, .679)), ((0, .679), (.35, .39))]:
            m.tube(brass, (a[0], 2.205, a[1]*side), (b[0], 2.205, b[1]*side), .019, .019)


def _bell(m):
    brass = m.mat("Bell rim", (.764, .382, .084))
    ivory = m.mat("Bell rivet", (.924, .681, .283))
    m.ring(brass, (0, 1.541, 0), (0, 1, 0), .62, .023, 48)
    for i in range(18):
        a = i*tau/18
        m.gem(ivory if i % 3 == 0 else brass, (.733*cos(a), 1.548, .733*sin(a)),
              (.056, .041, .056), 8)


def _hourglass(m):
    # The bottom cap sits in the stationary shop. Keep the removable part separate.
    brass = m.mat("Florentine gold", (.836, .414, .092))
    bronze = m.mat("Blackened brass", (.216, .086, .047))
    enamel = m.mat("Marine enamel", (.018, .121, .237))
    glint = m.mat("Grains", (1., .752, .194), glow=.42)
    for y, r, color in [(-.213, .289, bronze), (.488, .252, brass),
                        (.541, .33, bronze), (.557, .337, enamel), (.58, .33, brass)]:
        m.tube(color, (0, y, -1), (0, y+.024, -1), r, r*.963, 20)
    for side in (-1, 1):
        x = .24*side
        for y in (-.14, .445):
            m.tube(brass, (x, y-.052, -1), (x, y+.052, -1), .047, .049, 12)
            m.gem(bronze, (x, y, -1), (.067, .042, .067), 10)
        m.gem(brass, (x, .155, -1), (.065, .124, .065), 10)
        m.gem(enamel, (x, .155, -.949), (.039, .068, .028), 8)
    for i in range(6):
        m.gem(glint, (.008*sin(i*2), .128-.027*i, -.904), (.011, .018, .011), 6)


def _velora(m):
    # Cut a pavilion into the gemcutter's rough stone, retaining its original gold rays.
    m.tris[:] = [t for t in m.tris if t[0] == "CC.Sun"]
    sea = m.mat("Reef", (.019, .275, .577), glow=.18)
    ice = m.mat("Frozen sea", (.027, .713, .928), glow=.26)
    ray = m.mat("Sky", (.364, .969, 1.), glow=.47)
    white = m.mat("Star", (.871, .995, 1.), glow=.61)
    gold = m.mat("Filament", (.938, .482, .075), glow=.22)
    rows = []
    for y, r, twist in [(-.521, .014, 0), (-.166, .267, .23), (-.026, .347, 0),
                        (.073, .349, 0), (.346, .228, .24), (.557, .046, 0)]:
        rows.append([(r*cos(twist-i*tau/10), y, r*sin(twist-i*tau/10)) for i in range(10)])
    _loft(m, [sea, ice, ray, ice, ray, white], rows)
    m.ring(gold, (0, .021, -.048), (0, 0, 1), .576, .024, 48)
    for side in (-1, 1):
        m.gem(gold, (side*.576, .021, -.048), (.076, .151, .067))
        m.gem(white, (side*.576, .021, .007), (.039, .095, .033))
    m.gem(white, (0, .02, .346), (.087, .203, .04), 4)


def build(art):
    _ember(art("city/ignis"), True)
    _ember(art("city/fire"), False)
    _projectile(art("city/shot"), False)
    _projectile(art("city/bolt"), True)
    for i in range(2):
        _terra(art(f"city/cover-{i}"))
    _bell(art("city/sign"))
    _hourglass(art("caverns/sand"))
    _velora(art("caverns/stone"))

"""Summit enamelwork, Terra's setting and the two states of Lumina quartz."""

from math import cos, sin, tau


def kite(m, light, shade, x, y, z, w, h, depth):
    """Lozenge with a raised spine, mounted facing the approach (+Z)."""
    top, bottom = (x, y+h, z), (x, y-h, z)
    peak = (x, y, z+depth)
    for side, mat in ((-1, light), (1, shade)):
        corner = (x+side*w, y, z)
        a, b = (top, bottom) if side < 0 else (bottom, top)
        m.face(mat, a, corner, peak)
        m.face(mat, peak, corner, b)


def summit(m):
    bronze = m.mat('Aged bronze', (.27, .115, .047))
    gold = m.mat('Chased gold', (.82, .46, .13), .09)
    dark = m.mat('Deep enamel', (.009, .038, .071))
    ridge = m.mat('Petrol blue', (.024, .16, .205))
    jade = m.mat('Jade', (.059, .31, .31))
    snow = m.mat('Glacier', (.37, .78, .67), .12)
    ember = m.mat('Terra vein', (1., .67, .18), .50)

    # The two leaves share a skyline. Keep the seam clear through the sun disk.
    for sign in (-1, 1):
        def panel(inset, z):
            a, b = inset, 2.76-inset
            c, d = inset+.13, 5.73-inset
            cut = .27
            return [(sign*x, y, z) for x, y in (
                (a+cut, c), (b-cut, c), (b, c+cut), (b, d-cut),
                (b-cut, d), (a+cut, d), (a, d-cut), (a, c+cut))][::sign]

        outer = panel(.07, .222)
        for material, inset, z in ((bronze, .124, .32), (gold, .17, .322),
                                   (bronze, .228, .27), (jade, .248, .268)):
            inner = panel(inset, z)
            for i in range(8):
                m.face(material, outer[i-1], outer[i], inner[i], inner[i-1])
            outer = inner
        m.face(dark, *outer)

        # Cloisonne peaks. The asymmetric slopes are picked out in different
        # stone, then capped with a broken snow line instead of a flat decal.
        for x, y, w, z, left, right in (
                (1.82, 3.29, .68, .281, ridge, jade),
                (.87, 2.88, .60, .294, jade, ridge),
                (1.36, 2.19, .94, .307, ridge, dark)):
            def point(u, v):
                return sign*(x+w*u), y-(y-.69)*v, z

            for direction, material in ((-1, left), (1, right)):
                m.face(material, *[point(0, 0), point(0, 1),
                                   point(direction, 1)][::sign*direction])
                m.face(snow if direction < 0 else gold,
                       *[(a, b, c+.003) for a, b, c in (
                           point(0, 0), point(0, .16), point(direction*.24, .24)
                       )][::sign*direction])
            m.tube(gold, point(0, 0), point(-1, 1), .018, .013, 6)

        for x, y, s in ((1.38, 5.04, .13), (.78, 4.77, .055), (2.12, 4.44, .069),
                        (1.33, 3.64, .053), (1.87, 4.02, .037), (.41, 3.19, .06)):
            kite(m, snow, gold, sign*x, y, .271, s*.64, s*1.5, s*.34)
        for y in (.94, 4.92):
            for x in (.149, 2.61):
                m.gem(gold, (sign*x, y, .32), (.048, .065, .043), 8)

        # Drop pull and a pendant finial.
        x = .415*sign
        kite(m, gold, bronze, x, 2.09, .32, .12, .31, .09)
        m.tube(bronze, (x, 2.09, .28), (x, 2.09, .51), .085, .054)
        m.gem(gold, (x, 2.09, .51), (.072, .076, .064))
        for i in range(16):
            def pull(j):
                t = tau*j/16
                return x+.139*cos(t), 1.885+.204*sin(t), .47
            m.tube(gold, pull(i), pull(i+1), .031, .031, 6)

        for j in range(-5, 6):
            a = j*tau/24
            r = 1.08 if j % 2 == 0 else .94
            m.tube(gold, (sign*.77*cos(a), 4.03+.77*sin(a), .326),
                   (sign*r*cos(a), 4.03+r*sin(a), .326), .04, .005, 5)

    for mat, r, w, z in ((bronze, .73, .125, .335), (gold, .72, .048, .342),
                          (jade, .58, .046, .345), (gold, .49, .016, .347)):
        m.ring(mat, (0, 4.03, z), (0, 0, 1), r, w, 48)
    kite(m, bronze, gold, 0, 4.03, .33, .35, .72, .085)
    kite(m, ember, gold, 0, 4.03, .423, .219, .461, .084)


def banners(m):
    """Two pennants revealed after the crossing levels, in baked world space."""
    cloth = m.mat('Summit silk', (.019, .18, .21))
    fold = m.mat('Silk in shade', (.018, .103, .147))
    braid = m.mat('Ochre brocade', (.85, .47, .13), .10)
    mint = m.mat('Glacier thread', (.35, .75, .61), .18)
    m.tris.clear()
    for x in (21.915, 34.885):
        def hem(u, v, lift=0.):
            return (x+.635*u, 19.52-v*(3-.5*abs(u)),
                    -32.14+(.045+.035*v)*(1+cos(3*tau*u/2))+.11*v*v+lift)

        columns = [-1, -.93, -.86] + [i/12 for i in range(-10, 11)] + [.86, .93, 1]
        for a, b in zip(columns, columns[1:]):
            for c, d in ((0, .05), (.05, .08), (.08, .88), (.88, .907), (.907, 1)):
                mat = braid if .86 <= abs((a+b)/2) <= .93 or c in (.05, .88) else (
                    cloth if cos(3*tau*(a+b)/4) > -.55 else fold)
                m.face(mat, hem(a, c), hem(a, d), hem(b, d), hem(b, c))
        m.tube(braid, (x-.635, 19.49, -32.09), (x+.635, 19.49, -32.09), .065, .065)
        m.ring(braid, (x, 18.64, -31.965), (0, 0, 1), .30, .032, 32)
        kite(m, mint, braid, x, 18.64, -31.955, .127, .245, .028)
        for side in (-1, 1):
            m.face(mint if side < 0 else braid, *[(x, 18.23, -31.94),
                   (x, 17.36, -31.94), (x+side*.415, 17.58, -31.94)][::side])


def terra(m):
    # Retain the sculptor's two original nested gems and the game's warm tint.
    mount = m.mat('Weathered setting', (.48, .217, .061))
    rim = m.mat('Sun edge', (1., .71, .23), .32)
    for side in (-1, 1):
        for i in range(12):
            def arc(j):
                a = tau*(j-6)/30
                return side*.674*cos(a), .96*sin(a), .235
            m.tube(mount, arc(i), arc(i+1), .026, .026)
            if i in (2, 6, 10):
                x, y, z = arc(i)
                kite(m, rim, mount, x, y, z, .058, .116, .055)
        kite(m, rim, mount, 0, side*.83, .29, .115, .168, .075)


def quartz(m, active):
    # The moving amber shell must still cover the cool seat at minimum pulse
    # (91.5 percent). Preserve a clear gap to every independently spent ray.
    if active:
        colors = ((1., .36, .045), (1., .64, .13), (1., .87, .46))
        radius, height, glow = .29, .395, .98
        m.tris.clear()
    else:
        colors = ((.044, .305, .41), (.135, .56, .65), (.41, .80, .76))
        radius, height, glow = .252, .351, .29
        m.tris[:] = [tri for tri in m.tris if tri[0] != 'Unlit quartz']
    shadow, mid, bright = [m.mat('Crystal '+str(i), rgb, glow)
                           for i, rgb in enumerate(colors)]

    def cut(t, r, h):
        angle = t*tau/12
        return radius*r*sin(angle), height*h, radius*r*cos(angle)

    for i in range(12):
        m.face(bright if i % 2 else mid, cut(i, 1, -.05), cut(i+1, 1, -.05),
               cut(i+1, 1, .05), cut(i, 1, .05))
        for s in (-1, 1):
            a, b = cut(i, 1, .05*s), cut(i+1, 1, .05*s)
            c, d = cut(i+.5, .54, .65*s), cut(i-.5, .54, .65*s)
            e = cut(0, 0, s)
            m.face(mid if i%2 else shadow, *[a, b, c][::s])
            m.face(bright if i%2 else mid, *[a, c, d][::s])
            m.face(mid if s < 0 else bright, *[d, c, e][::s])


def offering(m):
    # Leave the priest's six rays legible around a fine solar collar.
    edge = m.mat('Solar collar', (.95, .43, .088), .45)
    glint = m.mat('Opal fire', (1., .85, .51), .92)
    m.ring(edge, (0, 0, .042), (0, 0, 1), .195, .019, 48)
    m.ring(glint, (0, 0, .043), (0, 0, 1), .216, .006, 48)
    for i in range(6):
        a = (i+.5)*tau/6
        m.gem(glint, (.214*cos(a), .214*sin(a), .045), (.018, .019, .018), 6)


def build(art):
    summit(art('hollow-mountains/Doors'))
    banners(art('hollow-mountains/Relief'))
    terra(art('hollow-mountains/Heart'))
    offering(art('chapel/offering'))
    quartz(art('chapel/light'), True)
    for i in range(15):
        quartz(art(f'chapel/rod-{i}'), False)

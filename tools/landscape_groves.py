"""Ground cover fitted to the exposed edges of the Forest and Valley meshes."""

from collections import defaultdict
from math import cos, sin, tau, hypot
from random import Random

from forest_props import source


class Bank:
    def __init__(self, mesh, seed):
        self.m = mesh
        self.rng = Random(seed)
        self.u = self.rng.uniform
        self.heath = mesh.mat("Heath", (.085, .143, .049))
        self.moss = mesh.mat("Soft moss", (.139, .209, .068))
        self.loam = mesh.mat("Loam", (.204, .162, .084))
        self.ochre = mesh.mat("Ochre", (.305, .214, .108))
        self.dark = mesh.mat("Bracken", (.027, .095, .056))
        self.fern = mesh.mat("Wood fern", (.058, .228, .104))
        self.tip = mesh.mat("Sap", (.239, .393, .101))
        self.stone = mesh.mat("Fieldstone", (.194, .2, .165))
        self.flower = mesh.mat("Windflower", (.751, .691, .464))
        self.pollen = mesh.mat("Saffron", (.72, .354, .063))

    def mound(self, x, y, z, a, r, h, rock=False):
        # The lip sinks below the turf. Break up the perimeter and incline
        # the crown so adjacent lobes never make a stack of level discs.
        def point(t, size, level):
            u = r * cos(t) * size
            v = r * sin(t) * size * .58
            return x+u*cos(a)-v*sin(a), y+level, z+u*sin(a)+v*cos(a)
        rim, shoulder = [], []
        n = 7 if rock else 11
        for j in range(n):
            t = tau*j/n
            s = self.u(.86, 1.19)
            rim.append(point(t, s, min(-.033, -.42*h)))
            shoulder.append(point(t, s*.68, h*(.58+.2*sin(t+.4))))
        low, cap = (self.loam, self.stone) if rock else (self.heath, self.moss)
        for i in range(n):
            self.m.face(low, rim[i-1], shoulder[i-1], shoulder[i], rim[i])
            self.m.face(cap, shoulder[i], shoulder[i-1], point(.23,.17,h))

    def tuft(self, x, y, z, h):
        a = self.u(0,tau)
        for i in range(7):
            t = a + 2.4*i
            c, s = cos(t), sin(t)
            w, reach = h*self.u(.055,.101), h*self.u(.28,.81)
            height = h*self.u(.54,1.08)
            l = (x-w*s,y-.037,z+w*c)
            r = (x+w*s,y-.037,z-w*c)
            mid = (x+c*reach*.24,y+height*.59,z+s*reach*.24)
            tip = (x+c*reach,y+height,z+s*reach)
            self.m.face(self.dark, l, r, mid)
            self.m.face(self.fern, l, mid, tip)
            self.m.face(self.tip if i in (1,5) else self.fern, mid, r, tip)

    def fronds(self, x, y, z, radius):
        """Three arching stems with opposed, tapering pairs of leaflets."""
        phase = self.u(0,tau)
        for j in range(3):
            a = phase + j*2.4
            r = radius * self.u(.76,1.16)
            c, s = cos(a), sin(a)

            def p(t, side=0, lift=0):
                h = 1.53*t - 1.14*t*t + lift
                return x+r*(t*c-side*s), y+r*h, z+r*(t*s+side*c)
            for i in range(7):
                t = i/7
                u = (i+1)/7
                self.m.face(self.fern, p(t,-.014), p(t,.014), p(u,.012), p(u,-.012))
                if i == 0:
                    continue
                width = .24*(1-t**2)
                for side in (-1,1):
                    heel = p(t)
                    spine = p(t+.042, side*width*.51, .042)
                    end = p(t+.118, side*width, .027)
                    self.m.face(self.fern, heel, spine, end, p(t+.01,side*width*.61))
                    self.m.face(self.tip if i>3 else self.fern, heel, p(t+.11), end, spine)

    def blooms(self, x, y, z, h):
        for j in range(3):
            a = 2.4*j
            k = h*self.u(.66,1.12)
            px, py, pz = x+.33*h*cos(a), y+k, z+.33*h*sin(a)
            self.m.tube(self.fern, (x,y-.02,z), (px,py,pz), .013*k,.01*k,3)
            for i in range(5):
                def petal(t,w,v):
                    return px+k*w*cos(t), py+k*v, pz+k*w*sin(t)
                t = i*tau/5 + a
                self.m.face(self.flower, (px,py,pz), petal(t+.58,.104,.027),
                            petal(t,.176,.078), petal(t-.58,.104,.022))
            self.m.gem(self.pollen, (px,py+.027*k,pz), (.05*k,.04*k,.05*k), 5)

    def drift(self, x, y, z, a, r, flowers=False):
        self.mound(x,y,z,a,r,.125*r)
        self.fronds(x,y+.04*r,z,.64*r)
        for i in range(5):
            d = self.u(-.81,.81)*r
            w = self.u(-.25,.25)*r
            u, v = x+d*cos(a)-w*sin(a), z+d*sin(a)+w*cos(a)
            self.tuft(u,y+.025*r,v,r*self.u(.17,.41))
            if i == 0:
                self.mound(u,y+.012*r,v,a+.75,r*.282,.173*r,True)
            if flowers and i==1:
                self.blooms(u,y+.032*r,v,.37*r)

    def leaf_fall(self,x,y,z,r):
        for j in range(5):
            t = self.u(0,tau)
            u,v = x+self.u(-r,r), z+self.u(-r,r)
            s = self.u(.053,.119)
            h = y + self.u(.004,.01)
            def p(a,b,k):
                return (u+s*(a*cos(t)-b*sin(t)),h+s*k,v+s*(a*sin(t)+b*cos(t)))
            self.m.face(self.ochre if j%2 else self.moss,p(-1,0,0),p(0,.39,.056),p(1,0,.109))
            self.m.face(self.loam,p(-1,0,0),p(1,0,.109),p(0,-.39,.083))


def verge(b, points, valley=False):
    # Each cross section starts at the exact edge of the existing road.
    # Bind all three strips to its local slope and vary the wear by distance.
    prev = None
    phase = b.u(0,tau)
    for i, (x,y,z,nx,nz) in enumerate(points):
        wave = sin(phase+i*.43) + .58*sin(i*1.62)
        w = (.67 if valley else 1.0) * (.43 + .119*wave + b.u(-.055,.055))
        row = [(x+d*w*nx,y+dy,z+d*w*nz)
               for d,dy in [(-.88,-.018),(-.31,.019),(.14,.032),(.64,.024),(1.16,-.05)]]
        if prev:
            for j, mat in enumerate((b.ochre,b.loam,b.moss if wave>.43 else b.heath,b.heath)):
                quad = [prev[j],row[j],row[j+1],prev[j+1]]
                a,c,d = quad[:3]
                if (c[2]-a[2])*(d[0]-a[0]) < (c[0]-a[0])*(d[2]-a[2]):
                    quad.reverse()
                b.m.face(mat,*quad)
        prev = row
        if b.rng.random() < (.24 if valley else .26):
            b.tuft(x+.18*w*nx,y,z+.18*w*nz,b.u(.127,.326))
        if valley and b.rng.random()<.097:
            b.fronds(x,y,z,b.u(.34,.59))


def valley(m):
    b = Bank(m, 811)
    # Sanctuary floor centres are 18.20 m above the courtyard. Keep the
    # compass, doorway, broken crossing and crouch passage free of stems.
    for i,(x,z,a,r) in enumerate([
        (-3.55,68.22,.3,.91),(-2.98,67.68,1.56,.68),(-3.61,66.03,.33,.96),
        (-2.55,64.76,1.1,.71),(3.38,68.56,1.9,1.06),(2.68,67.65,.5,.66),
        (3.23,65.59,1.53,1.19),(2.67,64.72,.68,.58),(-2.04,66.23,2.09,.46)]):
        b.drift(x,18.193,z,a,r,i%3==1)
    # The graded path has five samples per cross section. The two outer
    # samples include the small roll of the bank beyond the walkable strip.
    rows = defaultdict(set)
    for material in range(4,8):
        for tri in source("models/forestwalk/TrailFit",material):
            for x,y,z in tri:
                rows[z].add((x,y))
    for side in (-1,1):
        segment = []
        for z, row in sorted(rows.items()):
            if 34.0<z<38.0 or 50.1<z<53.35:
                if segment:
                    verge(b,segment,True)
                    segment = []
                continue
            x,y = sorted(row)[0 if side<0 else -1]
            segment.append((x,y,z,side,0))
        verge(b,segment,True)

    # The old stone stair ends on the wide village paving. Plant along
    # the outer shopfronts and in the lee of the gate, well off the lane.
    for i,(x,z,a,r) in enumerate([
        (-2.41,8.32,.23,.88),(2.69,8.03,.51,1.16),(3.99,8.35,.2,.729),
        (7.88,4.02,1.24,.91),(-8.29,3.04,1.34,1.06),(-7.93,-.55,1.47,.72),
        (-7.83,-4.18,1.13,1.18),(7.95,-4.96,1.69,1.38),(8.24,-6.38,.89,.72),
        (6.44,-7.79,.28,1.49),(4.98,-7.89,.39,.71),(-6.91,-7.78,.06,1.64),
        (-4.94,-7.94,.37,.93),(-2.96,-8.23,1.48,.68),(3.11,-8.21,1.09,.89),
        (3.83,-1.56,1.33,.56),(3.94,1.73,.92,.69),(-1.38,.63,1.22,.54),
        (1.22,-.74,2.3,.69),(-1.24,-.74,1.61,.44)]):
        b.drift(x,-.004,z,a,r,i%3!=2)
        if i%2:
            b.leaf_fall(x*.88,.001,z*.93,.41)


OAK = (-7.8,-41.5,5.7)
CLEARINGS = [OAK,(-5,38,3.45),(-.5,18.1,3.45),(-21.7,-5.8,3.45),(20.3,-23.2,3.45)]


def clearing(b, x, z, radius, finale=False):
    # Where paths cross the rim, bury the turf below both dirt surfaces.
    # Use distance to the actual segment rather than its sample points.
    segments = []
    if not finale:
        tris = source("models/forgotten-forest/Earth",1)
        for (a,d,c),(_,_,e) in zip(tris[::2],tris[1::2]):
            if a[1]>=0:
                break
            u, v = (a[0]+d[0])*.5, (a[2]+d[2])*.5
            dx, dz = (c[0]+e[0])*.5-u, (c[2]+e[2])*.5-v
            if hypot(u-x,v-z) < radius+4+hypot(dx,dz):
                segments.append((u,v,dx,dz))

    def buried(px,pz):
        distance = 3.
        for u,v,dx,dz in segments:
            t = max(0,min(1,((px-u)*dx+(pz-v)*dz)/(dx*dx+dz*dz)))
            distance = min(distance,hypot(px-u-dx*t,pz-v-dz*t))
        return .09*max(0,min(1,(1.94-distance)*1.87))

    # The original clearing is a 24-sided disc. Every lobe crosses its
    # rim, carrying the grass inwards with shallow ridges of warmer soil.
    n = 96 if finale else 60
    phase = b.u(0,tau)
    rows = []
    for i in range(n):
        a = i*tau/n
        wave = .45*sin(3*a+phase)+.31*cos(7*a)+.22*sin(11*a+1.7)
        reach = (.82 + .33*wave + b.u(-.14,.14)) * radius/3.45
        if finale and sin(a)>.41:
            reach *= .53
        edge = radius - reach*.36
        def p(d,h):
            r = edge + reach*d
            px,pz = x+r*cos(a),z+r*sin(a)
            return px, h-buried(px,pz), pz
        rows.append([p(-.84,-.021),p(-.39,.022+.012*wave),p(.08,.039),
                     p(.48,.049+.017*wave),p(.99,.026),p(1.34,-.069)])
    for i,row in enumerate(rows):
        for j,mat in enumerate([b.ochre,b.loam,b.heath,b.moss if i%9<3 else b.heath,b.heath]):
            b.m.face(mat,rows[i-1][j],row[j],row[j+1],rows[i-1][j+1])


def trail_sides():
    # The first 2 faces of each quad identify both sides; later fans are
    # separate clearing discs. Discard crossing edges inside another route.
    tris = source("models/forgotten-forest/Earth",1)
    runs = []
    for first,second in zip(tris[::2],tris[1::2]):
        if first[0][1]>=0:
            break
        a,b,c = first
        d = second[2]
        if not runs or runs[-1][-1] != (a,b):
            runs.append([(a,b)])
        runs[-1].append((d,c))
    sections = [((a[0]+b[0])*.5,(a[2]+b[2])*.5) for run in runs for a,b in run]
    for run in runs:
        for side in (0,1):
            segment = []
            for row in run:
                x,y,z = row[side]
                u,_,v = row[1-side]
                near = any((x-a)**2+(z-b)**2 < (r+.06)**2 for a,b,r in CLEARINGS)
                crossed = any((x-a)**2+(z-b)**2 < 1.54**2 for a,b in sections)
                if near or crossed:
                    if len(segment)>1:
                        yield segment
                    segment = []
                    continue
                w = hypot(x-u,z-v)
                segment.append((x,y,z,(x-u)/w,(z-v)/w))
            if len(segment)>1:
                yield segment


def first_fork(b):
    # The right-hand loop has a bare central island. Its near end is the
    # sharp meeting of two independent road ribbons, visible from the cabin.
    # Wrap the tip with a low stone outcrop and clump the taller fronds
    # behind the memory stone so its carved diamond stays legible.
    for i,(x,z,a,r) in enumerate([
        (3.49,22.73,.39,.73),(4.31,22.52,.1,1.03),(3.17,21.82,1.6,.68),
        (5.61,22.81,.1,.62),(6.71,22.31,-.46,.94),(7.91,20.88,1.48,.79),
        (7.56,18.43,.83,1.03),(6.01,17.01,.59,.82),(4.54,17.19,2.56,.98),
        (3.02,17.76,2.2,.64),(4.03,19.01,1.39,.62),(5.35,20.64,2.3,1.28),
        (-.61,22.52,1.51,.89),(-1.38,21.12,.48,.97),(-2.22,20.83,.15,.66),
        (10.82,23.49,1.86,1.39),(11.86,20.34,1.22,1.45),(11.12,16.23,.82,1.11)]):
        b.drift(x,-.006,z,a,r,i in (0,2,5,8,11,13,16))
        b.leaf_fall(x-.14,.007,z+.4,.42)
    for i,(x,z,r) in enumerate([(3.49,22.96,.34),(3.87,22.83,.41),(4.26,22.95,.2),
                                 (6.96,22.36,.49),(7.43,22.02,.34),(7.78,21.94,.17),
                                 (5.02,17.01,.42),(5.39,16.98,.21),(-.81,22.39,.4)]):
        b.mound(x,-.004,z,.1+.61*i,r,.54*r,True)
    # Short grass and flowers come in small groups along the exposed
    # outer arc. Leave pack trees and the open middle of the route alone.
    for x,z in [(8.1,19.51),(5.08,22.76),(4.21,17.04),(8.38,14.17),(10.1,15.03),
                (11.77,18.91),(11.62,21.41),(9.7,24.97),(1.11,14.18)]:
        b.blooms(x,-.009,z,b.u(.21,.33))
        for j in range(5):
            b.tuft(x+b.u(-.36,.36),-.014,z+b.u(-.32,.32),b.u(.15,.31))



def forest(m):
    b = Bank(m, 293)
    for x,z,r in CLEARINGS:
        clearing(b,x,z,r)
    for segment in trail_sides():
        verge(b,segment)
        if len(segment)>4:
            for j in range(2,len(segment)-1,9):
                x,y,z,u,v = segment[j]
                b.fronds(x,y,z,b.u(.47,.83))
                if b.u(0,1)<.4:
                    b.leaf_fall(x-.52*u,y+.006,z-.52*v,.29)
    for i,(x,z,a,r) in enumerate([
        # Entrance and little stand, clear of both characters and whistle.
        (-6.84,38.58,.31,.99),(-6.78,37.52,1.44,1.14),(-4.12,37.46,1.3,.68),
        (-5.52,34.62,1.14,.63),(-5.83,33.8,.41,.88),(-2.97,40.15,.1,.76),
        # The forks keep their open approach even as the relief is hidden.
        (-3.45,19.45,1.54,.87),(2.8,19.83,.22,.91),(-1.12,18.25,1.14,.44),
        (-20.01,-3.12,2.12,1.3),(-21.29,-6.49,.12,.64),(-26.3,-4.04,1.51,.84),
        (19.36,-23.23,1.13,.84),(22.02,-20.23,1.41,1.08),(23.22,-24.73,2.0,1.08),
        # Root flares and edges, away from the sliding roots and stands.
        (-10.36,-41.32,1.71,1.06),(-5.02,-41.37,.23,1.02),(-12.87,-39.83,1.35,1.29),
        (-11.25,-37.37,.4,1.23),(-3.39,-38.92,1.5,.98),(-8.97,-39.89,1.39,.52),
        (-6.64,-39.63,.88,.43),(-2.44,-42.17,1.9,1.17)]):
        b.drift(x,0,z,a,r,i%4==0)
        b.leaf_fall(x+.46,.007,z+.41,.54)
    first_fork(b)


def heart(m):
    b = Bank(m, 404)
    clearing(b,400,0,5.7,True)
    # A scalloped bank just beneath the irregular pond. Sink the near lip
    # into the sand so that the water never reads as a floating flat disc.
    rows = []
    for i in range(52):
        a = tau*i/52
        shape = 1+.05*sin(a*5)+.032*cos(a*7)
        def bank(r,h):
            return 401+1.56*r*shape*cos(a),h,4.5+.91*r*shape*sin(a)
        rows.append([bank(.85,.023),bank(1.016,.06),bank(1.17,.037),
                     bank(1.31+.1*sin(7*a),-.03)])
    for i,row in enumerate(rows):
        for j,mat in enumerate([b.loam,b.heath,b.loam]):
            b.m.face(mat,rows[i-1][j],row[j],row[j+1],rows[i-1][j+1])
    # Layers frame the reunion from the fixed end camera. Avoid planting
    # in front of the falling leaf and the centre of the expanding ripple.
    for i,(x,z,a,r) in enumerate([
        (-1.32,1.61,.68,.65),(1.19,1.83,.89,.61),(-2.34,.86,1.04,1.02),
        (2.54,.42,.9,1.1),(-3.51,.61,.23,1.56),(3.81,.06,.74,1.67),
        (-4.68,1.72,1.12,1.29),(4.94,1.64,.89,1.77),(-4.42,3.06,.17,1.39),
        (4.61,3.45,1.89,1.14),(-3.52,4.61,.54,1.25),(3.98,4.87,2.2,1.23),
        (-1.59,4.78,.76,.79),(-.98,5.29,.19,.74),(-2.52,5.78,.75,1.45),
        (3.12,5.76,1.96,.91),(-2.95,6.72,.47,1.66),(4.41,6.29,1.24,1.6),
        (-6.38,-.95,1.7,2.25),(-6.33,2.33,.69,1.62),(6.8,.65,.91,1.87),
        (6.03,-1.65,.17,2.32),(-5.1,-2.19,.73,1.76),(3.46,-3.24,1.16,2.1)]):
        b.drift(400+x,0,z,a,r,i%3!=2)
        b.leaf_fall(400+x*.88,.013,z,.41)
    for side in (-1,1):
        for i in range(6):
            x = 400+side*b.u(4.1,8.7)
            z = b.u(-4.6,3.8)
            r = b.u(.84,1.97)
            b.mound(x,0,z,i,r,.29*r,True)
            b.fronds(x-.41*r,0,z+.35*r,.84*r)

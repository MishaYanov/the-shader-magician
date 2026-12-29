"""Gardens rooted in the basalt banks, foundry courts and clock bridge."""
from math import cos, sin, tau
from random import Random


def caverns(m):
    rng = Random(147)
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
        # Place the colony on the rock, with trailing ivy down its face.
        m.put("boulder",x,y-.17*s,z-.22*s,.51*s,rng.random()*tau)
        m.put("fern",x,y+.16*s,z+.13*s,.55*s,rng.random()*tau)
        if i%3!=1:
            m.put("ivy",x,y+.1*s,z+.28*s,.57*s,0.)
        for j in (-1,0,1):
            m.put("cap",x+j*.17*s,y+(.15-.052*abs(j))*s,z+.07*s,
                  (.87-.23*abs(j))*s,rng.random()*tau)


def city(m):
    rng = Random(351)
    # Rest the planters inside shop collision footprints or beyond the road boundary.
    for side in (-1, 1):
        for x, z, r in [(3.74,13.36,.447), (8.24,5.58,.44), (11.71,-5.77,.45),
                        (15.98,5.6,.482), (15.3,-6.03,.47), (22.41,-11.4,.455),
                        (6.0,-13.34,.49), (27.83,9.1,.71), (27.85,-4.71,.56)]:
            x *= side
            m.put("urn", x,-.012,z,r*15.,rng.random()*tau)
            m.put("fern",x,r*.97,z,r*1.72,rng.random()*tau)
            for j in (-1,0,1):
                m.put("pink" if j else "white",x+r*j*.37,r*.96,z,r*rng.uniform(1.5,2.),rng.random()*tau)

    # Ivy rooted on the south eave vertices of the oven, workshops and lodges.
    for x,y,z in [(-2.802,2.515,13.002), (-18.031,2.948,10.438),
                  (16.075,2.751,10.402), (-19.766,3.532,-6.37),
                  (20.608,2.861,-5.842), (-8.496,2.358,-5.413),
                  (-11.657,2.137,10.951), (11.23,2.358,-5.619), (11.371,2.137,10.907)]:
        for j in (-1,0,1):
            m.put("ivy",x+.22*j,y,z+.04,rng.uniform(.49,.91),rng.uniform(-.13,.13))

    # Wild growth in the broken fountain's low slate rim.
    for a in [.26, .42, 1.26, 2.64, 2.86, 3.85, 5.11, 5.24, 5.42]:
        p = 2.79*cos(a), .142, 2.79*sin(a)
        m.put("fern",*p,rng.uniform(.38,.60),a)


def ascent(m):
    rng = Random(819)
    # Outboard of the three lanes, at the foot of each existing lantern pier.
    for side in (-1,1):
        for d in (0,8,16,24,40,48,56,64):
            y, z = d*.25, -d
            x = side*5.57
            m.put("boulder",x,y-.23,z,.52,d*.4)
            m.put("fern",x,y+.083,z,.85,d*.7)
            if d%16 == 0:
                m.put("ivy",x,y+.08,z+.42,.64,0.)
            for j in (-1,0,1):
                m.put("blue" if j else "white",x,y+.08,z+.23*j,rng.uniform(.88,1.29),rng.random()*tau)

    # The two causeways scroll and converge. Only the fixed -15 m vault ridge
    # carries roots, well behind the moving skyline, actors and spell exchange.
    for offset, y, s in [(-17.04,-4.25,2.63), (-9.94,-2.72,1.47), (-7.1,-1.41,2.15),
                         (5.68,-3.70,1.74), (7.1,-1.79,2.69), (11.36,-2.42,1.5),
                         (17.04,-4.22,3.26)]:
        x = 200 + offset
        p = x, y-.12, -14.94
        m.put("boulder",x,y-.39*s,-15.14,.57*s,offset)
        m.put("fern",*p,s*.94,offset)
        for j in (-1,0,1):
            m.put("white" if j else "blue",x+j*.22*s,y-.13,-14.83,s*.84,rng.random()*tau)

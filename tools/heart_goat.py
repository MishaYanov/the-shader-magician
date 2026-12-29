"""Rebuild the mountain and homecoming goat on the existing eleven-joint rig.

Run from the game root in background Blender with --python tools/heart_goat.py.
Regenerates only the goat and its matching corruption states before catalog refresh.
"""
from math import cos, sin, radians, tau
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from art_pass import Mesh
from encounter_rigs import rig, ROOT
from null_animals import skins


def sculpt():
    m = Mesh.__new__(Mesh)
    m.tris, m.materials = [], {}
    m.doc = dict(asset=dict(version="2.0"), scene=0, scenes=[dict(nodes=[0])],
                 nodes=[dict(mesh=0)], meshes=[dict(name="Goat")])
    coat = m.mat("Cashmere", (.57, .437, .296))
    chalk = m.mat("Snow guard hairs", (.88, .745, .549))
    tawny = m.mat("Cinnamon", (.312, .182, .101))
    dusk = m.mat("Umber", (.111, .055, .039))
    black = m.mat("Slate", (.022, .013, .014))
    eye = m.mat("Eye", (.64, .281, .042))
    horn = m.mat("Horn", (.163, .119, .085))

    def loft(mat, rows, vertical=False, sides=12, belly=None, ridge=None):
        # Continuous cross sections in increasing Y (legs, throat) or Z.
        rings = []
        for x, y, z, w, h in rows:
            ring = []
            for i in range(sides):
                a = tau*i/sides
                ring.append((x+w*cos(a), y, z-h*sin(a)) if vertical
                            else (x+w*cos(a), y+h*sin(a), z))
            rings.append(ring)
        m.face(mat, *reversed(rings[0]))
        for a,b in zip(rings,rings[1:]):
            for i in range(sides):
                s = sin(tau*(i-.5)/sides)
                color = belly if belly and s < -.66 else ridge if ridge and s > .86 else mat
                m.face(color, a[i-1], a[i], b[i], b[i-1])
        m.face(mat, *rings[-1])

    def blob(mat, center, r):
        x,y,z = center
        w,h,d = r
        loft(mat, [(x,y+h*sin(t),z,w*cos(t),d*cos(t)) for t in (-1.46,-.87,-.4,.12,.64,1.13,1.48)], True, 9)

    loft(coat, [(0,.85,-.761,.082,.106),(0,.84,-.68,.206,.213),
                (0,.82,-.526,.274,.288),(0,.81,-.258,.29,.287),
                (0,.83,.017,.29,.299),(0,.848,.204,.258,.344),
                (0,.871,.359,.208,.294),(0,.914,.438,.13,.17)],
         sides=16, belly=chalk,ridge=tawny)
    loft(coat, [(0,.796,.245,.226,.217),(0,.992,.285,.244,.234),
                (0,1.143,.335,.196,.217),(0,1.279,.40,.156,.165),
                (0,1.408,.464,.125,.139)], True,14, belly=chalk,ridge=tawny)
    # White throat, flared ruff and short upright tail.
    loft(chalk,[(0,.604,.417,.025,.024),(0,.87,.414,.151,.098),
                (0,1.048,.458,.159,.088),(0,1.224,.498,.118,.074),
                (0,1.328,.517,.079,.047)],True)
    m.tube(chalk,(0,.948,-.626),(0,1.139,-.828),.105,.061,10)
    m.tube(tawny,(0,1.124,-.805),(0,1.174,-.884),.067,.008,9)
    # Broad brow narrowing to the bridge, separate jaw, chin and nose plane.
    loft(chalk, [(0,1.39,.313,.136,.14),(0,1.418,.425,.182,.185),
                 (0,1.408,.559,.177,.189),(0,1.367,.68,.137,.154),
                 (0,1.306,.792,.106,.102),(0,1.28,.876,.092,.069)], sides=14, ridge=coat)
    loft(coat, [(0,1.265,.485,.141,.085),(0,1.212,.692,.104,.065),
                (0,1.197,.812,.087,.044),(0,1.208,.865,.071,.028)], sides=10)
    blob(black,(0,1.282,.865),(.092,.056,.055))
    for i in range(-2,3):
        m.tube(chalk if i%2 else coat,(.034*i,1.189,.731),(.027*i,.974+.019*abs(i),.652+.01*i),
               .048,.006,7)
    for side in (-1,1):
        x = side*.199
        for rear, anchor in [(False,.232),(True,-.551)]:
            knee = anchor+(-.104 if rear else .034)
            thigh = anchor+(.111 if rear else -.042)
            # Cloven toes, fetlock, angular hock and the fleshy upper leg.
            for toe in (-1,1):
                u=x+toe*.031
                loft(black,[(u,.006,anchor+.031,.035,.084),(u,.04,anchor+.035,.036,.09),
                            (u,.098,anchor,.028,.054)], True,8)
            loft(dusk,[(x,.067,anchor,.047,.055),(x,.144,anchor-.024,.051,.052),
                       (x,.264,(knee+anchor)/2-.017,.036,.043),
                       (x,.358,knee,.056,.066),(x,.427,knee,.051,.052)], True,9)
            loft(tawny,[(x,.375,knee,.051,.048),(x,.467,knee+.012,.066,.076),
                        (x,.565,thigh,.075,.097),(x,.71,anchor,.078,.105)], True,9)
            loft(coat,[(x,.511,thigh,.055,.084),(x,.627,thigh,.095,.131),
                       (x,.764,anchor,.114,.182),(.158*side,.917,anchor,.131,.16),
                       (.128*side,1.041,anchor,.082,.083)],True,11)
        # Splayed ears, dark cheek stripe and gold iris with horizontal pupil.
        base=(.121*side,1.455,.426)
        tip=(.391*side,1.54,.317)
        m.tube(coat,base,(.256*side,1.519,.379),.055,.076,10)
        m.tube(coat,(.256*side,1.519,.379),tip,.076,.008,10)
        m.tube(tawny,(.203*side,1.484,.46),(.359*side,1.543,.355),.037,.008,8)
        m.tube(tawny,(.166*side,1.431,.515),(.116*side,1.291,.763),.057,.02,8)
        blob(dusk,(.168*side,1.422,.588),(.022,.052,.069))
        blob(eye,(.185*side,1.423,.596),(.016,.035,.041))
        blob(black,(.2*side,1.421,.598),(.007,.011,.032))
        blob(chalk,(.206*side,1.435,.613),(.006,.007,.008))
        m.tube(dusk,(.109*side,1.243,.717),(.075*side,1.226,.87),.007,.009,6)
        for j in range(5):
            y=1.237-.086*j
            m.tube(chalk if j%2 else coat,(side*(.126+.022*j),y,.403-.022*j),
                   (side*(.187+.021*j),y-.16,.328-.043*j),.068,.006,7)
        # Swept chamois horns. Their roots and recurved tips stay entirely
        # within the neck influence so a charged head toss keeps the seam.
        def curve(t):
            return (side*(.091+.152*t),1.516+.416*sin(t*1.82),.504+.071*t-.453*t*t)
        for j in range(20):
            t=j/20
            a,b=curve(t),curve(t+.05)
            r=.086*(1.-t)**.81
            m.tube(horn if j<15 else black,a,b,r,.086*(.95-t)**.81 if j<19 else .002,10)
            if j%2==0 and j<16:
                m.tube(dusk,a,curve(t+.018),r*1.07,r*1.05,10)
        for j in range(5):
            m.tube(tawny,(.19*side,1.026-j*.054,.21-j*.082),
                   (.253*side,.93-j*.048,.115-j*.087),.044,.005,7)

    c,s=cos(radians(70)),sin(radians(70))
    def rotate(p):
        x,y,z=p
        return c*x+s*z,y,-s*x+c*z
    m.tris=[(mat,rotate(a),rotate(b),rotate(corner)) for mat,a,b,corner in m.tris]
    raw,parts,geometry,triangles=m.encode()
    print('Goat',parts,geometry,triangles,flush=True)
    return rig(raw,True)


if __name__ == "__main__":
    (ROOT / 'models/encounters/Goat.glb').write_bytes(sculpt())
    skins.bake("goat",*skins.SOURCES["goat"])

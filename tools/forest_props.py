import struct,json
from pathlib import Path

def source(path, prim=0):
    b=(Path('assets')/(path+'.glb')).read_bytes()
    n=struct.unpack_from('<I',b,12)[0]
    doc=json.loads(b[20:20+n])
    def rows(i):
        a=doc['accessors'][i]
        v=doc['bufferViews'][a['bufferView']]
        assert not v.get('byteStride')
        start=28+n+v.get('byteOffset',0)+a.get('byteOffset',0)
        fmt='<'+{5121:'B',5123:'H',5125:'I',5126:'3f'}[a['componentType']]
        return list(struct.iter_unpack(fmt,b[start:start+a['count']*struct.calcsize(fmt)]))
    primitives=doc['meshes'][0]['primitives']
    faces=[]
    for p in primitives if prim is None else [primitives[prim]]:
        verts=rows(p['attributes']['POSITION'])
        ix=[v for v, in rows(p['indices'])]
        faces.extend([verts[i] for i in ix[j:j+3]] for j in range(0,len(ix),3))
    return faces

from math import cos, sin, tau

WOOD=(.15,.058,.024)
DARK=(.057,.023,.011)

def timber(oak):
    # Fit the imported basal flare to the existing trunk collider. Taper
    # the graft back into its matching tree above the carving.
    tree='06001' if oak else '01001'
    pieces=[]
    for face in source('models/forestwalk/WoodSMTree'+tree):
        if min(y for x,y,z in face)>3.2: continue
        pts=[]
        for x,y,z in face:
            y=max(-.18,y*(2.25 if oak else 1.21))
            f=max(0,min(1,(y-.12)/(6.6 if oak else 3.5)))
            width=(2.64 if oak else 1.45)*(1-.69*f*f)
            x=(x+(.14 if oak else 0))*width
            z=(z+(.22 if oak else -.065))*width
            # Shave only the front face for the raised gold carving.
            z=min(z,2.025 if oak else .504)
            if oak:
                x=max(-2.09,min(2.09,x))
                z=max(-2.02,z)
            pts.append((x,y,z))
        pieces.append((WOOD,pts))
    return pieces

def stump():
    return [(WOOD if sum(p[1] for p in t)<1.56 else (.44,.221,.075),
             [(1.15*x,1.58*y,1.15*z) for x,y,z in t])
            for t in source('library/nature/trees/stylized-village/SM_TrunkTree')]

def roots(restored):
    pieces=[]
    root=source('library/nature/trees/stylized-nature/SM_Twisted_root_1')
    if restored:
        # Leave the face of the restored carving and both exits clear.
        for j in (0,4,5,6,7):
            a=tau*j/8
            for t in root:
                pts=[]
                for x,y,z in t:
                    r=2+.37*x
                    pts.append((r*cos(a)-z*.53*sin(a),y*1.23,r*sin(a)+z*.53*cos(a)))
                pieces.append((DARK if j%2 else WOOD,pts))
    else:
        for side,height,depth in [(1,.72,-.3),(-1,.56,.55),(1,.35,.2),(-1,.29,.05)]:
            for t in root:
                pieces.append((DARK if height<.4 else WOOD,
                    [(side*(2.14+x*1.18),height*y-.06,depth+side*z*.62) for x,y,z in t]))
    return pieces

def carved_pair(gold):
    # Twin relief sculptures frame the spell, sharing an asymmetric star.
    figures=[]
    for side in (-1,1):
        mesh='MagicianNull' if side<0 else 'MagicianOriginal'
        # Preserve all the character material groups. Carve on a small
        # grid to shed sub-millimetre trim and seat both soles on cut logs.
        cx=side*1.025
        for color,t in stump():
            figures.append((color,[(cx+x*.72,y,.13+z*.72) for x,y,z in t]))
        for t in source('models/magician/'+mesh,prim=None):
            points=[(cx+round(x*72)/144,.865+round(y*72)/144,.13+round(z*72)/144)
                    for x,y,z in t]
            if len(set(points))==3:
                figures.append((DARK if side<0 else WOOD,points))
    for i in range(8):
        a=tau*i/8+.17
        r=.2 if i%2 else .297
        figures.append((gold,[(0,2.45,.5),(.113*cos(a-.4),2.45+.113*sin(a-.4),.5),
                     (r*cos(a),2.45+r*sin(a),.5),(.113*cos(a+.4),2.45+.113*sin(a+.4),.5)]))
    return figures

def locks(rings):
    mesh=[]
    prev=None
    for y,z,w,d in rings:
        row=[(w*cos(i*tau/8),y,z+d*sin(i*tau/8)) for i in range(8)]
        if prev:
            for j in range(8):
                mesh.append((DARK,[prev[j-1],prev[j],row[j],row[j-1]]))
        prev=row
    return mesh

def bay():
    # Retarget the bundle's ungulate geometry for the bay. Preserve the
    # foot plane and +Z facing expected by the encounter and fallen pose.
    pieces=[]
    for t in source('models/creatures/GardenDeer'):
        if max(y for x,y,z in t)>1.535: continue
        pts=[]
        for x,y,z in t:
            bulk=max(0,min(1,(y-.4)*2))
            muzzle=max(0,min(1,(z-.92)*4))
            pts.append((x*(1.24+bulk*.61),.033+1.22*y-.11*muzzle,z*1.13+.075*muzzle))
        x,y,z=[sum(v)/3 for v in zip(*t)]
        shade=(.262,.084,.027)
        if y<.25 or z>1.16:shade=DARK
        elif y>1.425 and .936<z<1.01 and abs(x)>.094:shade=(.012,.007,.004)
        elif z>.982 and y>1.32 and abs(x)<.025:shade=(.62,.41,.25)
        pieces.append((shade,pts))
    pieces+=locks([(1.54,.46,.14,.12),(1.8,.7,.147,.19),(1.95,.94,.141,.15),(1.96,1,.024,.03)])
    pieces+=locks([(1.37,-.82,.08,.09),(1.17,-1.01,.117,.13),(.8,-1.14,.118,.094),
                   (.47,-1.18,.136,.097),(.27,-1.29,.013,.019)])
    for s in (-1,1):
        for c,t in locks([(1.88,.93,.064,.073),(2.04,.912,.051,.048),(2.137,.941,.005,.003)]):
            pieces.append((c,[(x+s*(.081+(y-1.88)*.25),y,z) for x,y,z in t]))
    return pieces

def whistle():
    # Turned wooden bird call with brass collars and a dark finger hole.
    parts=locks([(-.19,0,.026,.026),(-.105,0,.038,.038),(-.084,0,.065,.065),
                 (.123,0,.065,.065),(.17,0,.048,.048),(.18,0,.002,.002)])
    return [((.82,.469,.118) if i//8 in (1,3) else (.25,.072,.017),
            [(y,z-.032,x) for x,y,z in t]) for i,(c,t) in enumerate(parts)]

def models(gold):
    return dict(Waypost=timber(False), OldOak=timber(True), Roots=roots(False),
                Bark=roots(True), Stump=stump(), CarvedPair=carved_pair(gold),
                Bay=bay(), Whistle=whistle())

"""Bake the oak, three Textura reveals and their interchangeable boughs.

Run from the game root before refreshing the model catalog. The original
Blender timber and exact Grimoire outlines are in authoring/art-pass.
"""
from math import sin, cos, pi, tau, hypot
from pathlib import Path

from art_pass import Mesh
from art_woodcraft import grain, bough

ROOT = Path('assets/models/forgotten-forest')
HEIGHTS = (1.02, 1.52, 2.02)


def between(m, a, b, material):
    for i in range(len(b)):
        m.face(material, a[i-1], a[i], b[i], b[i-1])


def wood(m):
    # Preserve the imported crown and silhouette. Cut back only the front
    # below the new chisel work, including the old decorative bark shards.
    grain(m)
    def shave(p):
        x,y,z = p
        if abs(x)<1.45 and y<3.6:
            z=min(z,1.825)
        return x,y,z
    m.tris = [(k,shave(a),shave(b),shave(c)) for k,a,b,c in m.tris]
    body=m.mat("Heartwood",(.202,.076,.028))
    curl=m.mat("Curled grain",(.269,.109,.043))
    dark=m.mat("Walnut",(.128,.046,.019))
    cleft=m.mat("Bark fissure",(.042,.013,.007))
    light=m.mat("Fresh chisel",(.47,.229,.088),.055)
    mid=m.mat("Carved bevel",(.328,.144,.055))
    knot=m.mat("Endgrain",(.107,.028,.011))

    def front(x,y):
        # Width and twist vary continuously, including where the face turns
        # back into the basal flare. There is no border around the carving.
        r=abs(x)
        taper=max(0,y-2.39)
        w=max(0,r-.22)
        x+=w*(.071*sin(y*3.9+x*2.6)+.038*cos(y*2.1)-.092*x*taper)
        x+=w*x*.25*max(0,.97-y)**2
        z=2.074+.006*cos(x*25+y*2)+.004*sin(x*47-y*2)
        z-=.069*r*r+1.8*max(0,r-.69)**2+.245*taper*taper
        z+=min(w,.31)*(.056*sin(x*31+y*2)+.056*cos(1.57*y-x))
        return x,y,z

    # The central strip is one surface punctured by three funnel-shaped
    # sockets. Stitch each outer loop to the neighbouring bark by position.
    for y in HEIGHTS:
        last=None
        for r,z,mat in ((.032,1.918,knot),(.091,1.924,knot),(.097,1.935,cleft),
                        (.104,2.033,dark),(.116,2.043,mid),(.127,2.049,cleft),
                        (.144,2.077,light),(.153,2.079,mid),(.174,2.073,body),
                        (.184,2.072,curl),(None,None,body)):
            loop=[]
            for j in range(32):
                a=tau*j/32
                if r is None:
                    k=.25/max(abs(sin(a)),abs(cos(a)))
                    p=front(k*sin(a),y+k*cos(a))
                else:
                    k=r*(1.+.012*sin(5*a+2*y))
                    p=(k*sin(a),y+k*cos(a),z)
                loop.append(p)
            if last is None:
                m.face(mat,*reversed(loop))
            else:
                between(m,last,loop,mat)
            last=loop
        # Keep the rubbed stem readable on the Heart's oak as well, where
        # there is no separate Textura reveal entity.
        for side in (-1,1):
            m.tube(dark,(0,y+.146*side,2.067),(0,y+.25*side,2.067),.038,.034)
            m.tube(mid,(0,y+.147*side,2.082),(0,y+.25*side,2.082),.017,.013)

    def strip(xs,ys,outer):
        for j in range(1,len(xs)):
            a,b=xs[j-1:j+1]
            shade=(dark,body,curl,body,body,mid,body,dark,body,curl,body)[j%11] if outer else body
            for lo,hi in zip(ys,ys[1:]):
                m.face(shade,front(a,lo),front(b,lo),front(b,hi),front(a,hi))
    edge=[.25*sin(i*pi/16)/cos(i*pi/16) for i in range(-4,5)]
    bottom=[-.17,.07,.27,.47,.62,.77]
    top=[2.27,2.42,2.61,2.78,3.,3.35,3.69,4.25]
    ys=bottom[:-1]+[y+v for y in HEIGHTS for v in edge[:-1]]+top
    strip(edge,bottom,False)
    strip(edge,top,False)
    # Continuous whiskers curl round the scars. The tips pinch to nothing.
    for sign in (-1,1):
        xs=[sign*x for x in (.25,.304,.333,.389,.471,.491,.548,.625,.667,.71,.802,.923,1.014,1.122,1.293,1.47)]
        strip(xs if sign==1 else xs[::-1],ys,True)
        for j in range(24):
            x=.164+.038*j
            lo=-.04+.6*(.5+.5*sin(j*5.1)) if j%3 else 1.55+.31*cos(j*4.)
            hi=3.51-.38*sin(j*2.41) if j%4 else 1.39+.33*cos(j)
            if hi<lo:lo,hi=hi,lo
            def ribbon(t,k):
                y=lo+(hi-lo)*t
                peel=.043*sum(max(0.,1-abs(y-v)/.25)**2 for v in HEIGHTS)
                dx=.016*sin(y*4+j*.42)+.013*cos(y*2.17+sign)
                width=(.011 if j%3 else .025)*sin(t*pi)
                p=front(sign*(x+dx+peel+width*k),y)
                return p[:2]+(p[2]+(.016 if k==0 else .004),)
            for i in range(15):
                t,u=i/15,(i+1)/15
                for k,mat in ((1,dark if j%3 else cleft),(-1,curl if j%3 else mid)):
                    m.face(mat,ribbon(t,0),ribbon(t,k),ribbon(u,k),ribbon(u,0))
        # Knots break up the straight fibrous grain above and below.
        for x,y,r in ((.455,2.86,.112),(.688,1.12,.061),(.355,.52,.055)):
            y+=sign*.144
            for j in range(4):
                ring=[]
                for i in range(20):
                    a=i*tau/20
                    k=r*(.31+j*.198)
                    p=front(sign*(x+k*cos(a)),y+1.91*k*sin(a))
                    ring.append((*p[:2],p[2]+.023-.004*j))
                if j==0:m.face(knot,*ring)
                else:between(m,old,ring,(knot,mid,dark,curl)[j])
                old=ring


def socket(index):
    m=Mesh.__new__(Mesh)
    m.tris,m.materials=[],{}
    m.doc=dict(asset=dict(version='2.0'),scene=0,scenes=[dict(nodes=[0])],
               nodes=[dict(mesh=0)],meshes=[dict(name='Socket'+str(index))])
    jade=m.mat("Textura",(.092,.734,.534),.49)
    mint=m.mat("Mint edge",(.42,.934,.633),.45)
    sap=m.mat("Sleep sap",(.013,.137,.094),.24)
    # One common aperture for every branch. No terminal contour in the hole.
    for r,w,z,c in ((.129,.023,.008,jade),(.13,.005,.011,mint),(.094,.009,-.032,sap)):
        m.ring(c,(0,0,z),(0,0,1),r,w,32)
    m.tube(sap,(0,0,-.132),(0,0,-.124),.089,.086,24)
    m.ring(jade,(0,0,-.122),(0,0,1),.068,.009,20)
    for sign in [-1,1]:
        a=(0,.119*sign,.023)
        b=(0,.25*sign,.023)
        m.tube(sap,a,b,.036,.03,8)
        m.tube(jade,(0,a[1],.041),(0,b[1],.041),.026,.022,8)
        m.tube(mint,(0,a[1],.065),(0,b[1],.062),.006,.005,6)
    if index==1:
        # The same open root diamond appears on the reference rubbing.
        diamond=[(0,-.246,.031),(.129,-.378,.031),(0,-.51,.031),(-.129,-.378,.031)]
        for i,p in enumerate(diamond):
            m.tube(jade,p,diamond[i-1],.023,.023,8)
            m.gem(jade,p,(.023,.025,.022))
    return m


def limb(m):
    gold=m.tris[0][0]
    bough(m)
    raw=m.mat("Raw sapwood",(.926,.651,.305),.24)
    bark=m.mat("Bough cambium",(.284,.115,.034))
    growth=m.mat("Chisel marks",(.549,.269,.075))
    # A tapered tenon fits the same bore on all three levels. Only a loose
    # branch exposes its end grain; the raw collar is buried on insertion.
    m.tube(bark,(0,0,-.177),(0,0,-.061),.077,.089,20)
    m.tube(raw,(0,0,-.061),(0,0,.006),.089,.075,20)
    m.tube(raw,(0,0,-.18),(0,0,-.177),.074,.075,20)
    for r in (.027,.049,.069):
        m.ring(growth,(0,0,-.181),(0,0,-1),r,.005,20)
    for j in range(9):
        a=j*tau/9
        x,y=.084*sin(a),.084*cos(a)
        m.tube(growth,(x,y,-.122),(x,y,-.022),.005,.002,5)
    # The original gold and jade outlines stay exact and open. Expose a
    # pale chamfer on the sides, around both the outer edge and the cutout.
    side=1 if m.name.endswith('2') else -1
    m.tube(gold,(side*.2,.055,.019),(side*.2,.055,.027),.033,.034,12)
    original=m.tris
    m.tris=[t for t in original if t[0]!="Lost wax"]
    for k,a,b,c in original:
        if k!="Lost wax": continue
        p=[a,b,c]
        lower=lambda q: (*q[:2],-.016)
        hi=[q for q in p if q[2]>.020]
        if len(hi)!=2:continue
        v,w=hi
        m.face(raw,lower(v),lower(w),(*w[:2],.014),(*v[:2],.014))
        m.face(k,(*v[:2],.014),(*w[:2],.014),w,v)
    return m


def bake():
    m=Mesh('forgotten-forest/OldOak')
    wood(m)
    models={'OldOak':m}
    for i in range(1,4):
        models[f'Socket{i}']=socket(i)
        models[f'Bough{i}']=limb(Mesh(f'forgotten-forest/Bough{i}'))
    for name,m in models.items():
        data,count,digest,triangles=m.encode()
        print(name,count,triangles,digest)
        (ROOT/(name+'.glb')).write_bytes(data)


if __name__=='__main__':
    bake()

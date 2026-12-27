"""Objects shared by the valley, lake and final return to the tree. Units are metres."""
from math import sin, cos, pi, tau, sqrt


def star(m,p,metal,glint,r):
    x,y,z=p
    for i in range(8):
        a=i*pi/4
        d=r*(.7 if i%2 else 1.)
        def point(u,v,h):
            return (x+u*cos(a)-v*sin(a),y+u*sin(a)+v*cos(a),z+h)
        tip=point(d,0,0)
        centre=point(0,0,r*.22)
        m.face(metal,centre,point(r*.22,-r*.145,0),tip)
        m.face(glint,centre,tip,point(r*.22,r*.145,0))


def dial(m):
    # A pierced gold rose holding three drops of pigment over a vitreous dial.
    m.tris=[]
    brass=m.mat("Sun brass",(.84,.382,.066),.13)
    honey=m.mat("Champagne",(.99,.76,.23),.46)
    blue=m.mat("Lapis",(.015,.028,.087))
    opal=m.mat("Opal",(.49,.91,1.),.68)
    pigments=[m.mat("Royal",(.037,.29,1.),.46),m.mat("Marigold",(1.,.56,.03),.52),
              m.mat("Rose",(.95,.033,.104),.57)]
    m.tube(blue,(0,0,-.012),(0,0,.009),.105,.101,32)
    for z,r,w,mat in [(.0095,.104,.009,brass),(.010,.094,.0025,opal),
                      (.006,.122,.004,honey),(.001,.142,.003,brass),(.012,.063,.003,brass)]:
        m.ring(mat,(0,0,z),(0,0,1),r,w,48)
    for i in range(16):
        a=tau*i/16
        c,s=cos(a),sin(a)
        m.gem(honey,(.112*c,.112*s,.008),(.01,.01,.006),5)
        if i%2==0:
            star(m,(.131*c,.131*s,.013),brass,honey,.017 if i%4 else .024)
    for i,mat in enumerate(pigments):
        a=i*tau/3+pi/2
        x,y=cos(a)*.071,sin(a)*.071
        m.tube(brass,(x,y,.011),(x,y,.017),.027,.024,10)
        m.gem(mat,(x,y,.02),(.02,.022,.013),8)
        m.gem(opal,(x-.007,y+.005,.029),(.003,.004,.003))
    star(m,(0,0,.018),brass,honey,.055)
    m.gem(opal,(0,0,.031),(.012,.013,.008))


def bottle(m,mana):
    # The same bottle has a translated, larger bake for the overhead city camera.
    glass,liquid,pale,brass,cork,light=list(m.materials)[:6]
    pts=[p for mat,*t in m.tris if mat==glass for p in t]
    x,y,z=[.5*(min(d)+max(d)) for d in zip(*pts)]
    k=(max(v[0] for v in pts)-x)/(.153 if mana else .238)
    y=min(v[1] for v in pts)+.24*k
    def at(h,r=0.,a=0.):
        return (x+k*r*cos(a),y+k*h,z+k*r*sin(a))
    edge=m.mat('Gold leaf',(.93,.58,.13),.19)
    inlay=m.mat('Ink',(.025,.029,.071))
    def band(h0,h1,r0,r1,mat):
        m.tube(mat,at(h0),at(h1),r0*k,r1*k,12)
    # A shallow crown on the cork, wire fastening and a tiny luminous stone.
    neck=.095 if mana else .068
    band(.223,.238,neck,.91*neck,brass)
    band(.238,.245,.91*neck,.71*neck,edge)
    m.gem(liquid,at(.247),(.041*k,.034*k,.041*k))
    band(.137,.148,neck+.009,neck+.011,edge)
    band(.115,.129,neck+.01,neck+.01,inlay)
    shoulder=.184 if mana else .212
    # Fitted metal claws curl over the glass. Match the squat red and tall blue profiles.
    for i in range(4):
        a=pi/4+pi*i/2
        for sign in [-1,1]:
            p=at(.13,neck+.005,a)
            for j in range(1,6):
                t=j/5
                q=at(.13-.143*t,neck+(shoulder-neck)*t+.026*sin(pi*t),a+sign*.28*sin(t*pi))
                m.tube(edge,p,q,.007*k,.007*k,5)
                p=q
        # Radial bezels, anchored at the shoulder, visible from either approach.
        p=at(-.016,shoulder,a)
        m.gem(brass,p,(.03*k,.048*k,.03*k))
        m.gem(light,at(-.016,shoulder+.017,a),(.017*k,.029*k,.017*k))
    for i in range(8):
        a=tau*i/8
        m.gem(edge,at(-.327,.219,a),(.013*k,.007*k,.013*k),5)


def moon(m):
    # Face the lake rather than the camera, so reflections share the same silhouette.
    m.tris=[]
    frost=m.mat('Glacier',(.42,.79,.97),.66)
    shell=m.mat('Pearl',(.85,.94,1.),.78)
    nacre=m.mat('Opaline',(.61,.83,1.),.69)
    silver=m.mat('Silver arc',(.36,.72,1.),.92)
    gold=m.mat('Gilt meridian',(1.,.67,.23),.78)
    n=32
    for j in range(16):
        def point(i,j):
            a,b=tau*i/n,pi*j/16-pi/2
            return (8.35*cos(b)*cos(a),8.35*sin(b),8.35*cos(b)*sin(a))
        for i in range(n):
            mat=frost if j<5 else nacre if j<9 or (j<12 and sin(i*.72+j)>.43) else shell
            m.face(mat,point(i,j),point(i,j+1),point(i+1,j+1),point(i+1,j))
    # The observatory's broken outer dial repeats the eight points of the staff.
    for r,w,mat in [(9.,.165,silver),(10.15,.122,gold),(10.43,.116,silver)]:
        m.ring(mat,(0.,0.,0.),(1,.23,.29),r,w,96)
    for i in range(32):
        a=tau*i/32
        u,v=9.62*cos(a),9.62*sin(a)
        p=(-.277*u-.208*v,.976*v,.961*u-.062*v)
        big=i%4==0
        m.gem(gold if big else silver,p,(.16,.56,.26) if big else (.07,.12,.09),6)
    m.ring(gold,(0,0,0),(0.4,1,-.48),12.3,.19,96)


def float_lantern(m):
    brass=m.mat('Lure wire',(.87,.45,.064),.2)
    light=m.mat('Fireglass',(1.,.72,.19),.73)
    dark=m.mat('Lacquer',(.016,.037,.075))
    for y,r,h,mat in [(-.034,.078,.012,brass),(.037,.076,.01,brass),(.086,.057,.021,dark),(.17,.043,.01,brass)]:
        m.tube(mat,(0,y,0),(0,y+h,0),r,r*.96,12)
    for i in range(4):
        a=pi*i/2
        x,z=cos(a),sin(a)
        m.tube(brass,(.056*x,.097,.056*z),(.035*x,.176,.035*z),.005,.004,6)
        m.gem(light,(.077*x,0,.077*z),(.009,.021,.009))
    m.ring(brass,(0,-.137,0),(0,0,1),.032,.009,14)


def maple(m):
    # Scarlet maple with a folded centre, a vein for each lobe and a curved petiole.
    m.tris.clear()
    sun = m.mat('Vermilion', (1.,.17,.024), .34)
    ruby = m.mat('Ruby', (.68,.028,.012), .40)
    peach = m.mat('Amber veins', (1.,.59,.095), .5)
    rib = m.mat('Petiole', (.42,.17,.032))
    base = (0.,-.095,.014)
    for sign in (-1,1):
        last = (0.,.208,.014)
        for i,(x,y,h) in enumerate([
            (.035,.113,.001),(.067,.147,-.018),(.057,.050,-.012),
            (.156,.113,-.004),(.15,.046,-.018),(.204,.042,-.036),
            (.117,-.035,-.019),(.161,-.079,-.014),(.041,-.077,.002),
            (.044,-.129,.012),(0.,-.108,.01)]):
            p = (sign*x,y,h)
            m.face(ruby if (sign>0)^(i%2==0) else sun,base,last,p)
            if i in (0,4,6,8):
                m.tube(peach,base,last,.005,.001,5)
            last=p
    m.tube(rib,base,(.004,-.17,.002),.009,.006,6)
    m.tube(rib,(.004,-.17,.002),(.026,-.236,-.005),.006,.003,6)


def spring(m):
    # Keep the central landing point and ripple animation clear.
    ink,water=list(m.materials)[:2]
    m.tris=[]
    jade=m.mat('Deep water',(.019,.099,.135),.17)
    leaf=m.mat('Lily',(.075,.29,.18))
    petal=m.mat('Petal',(.75,.51,.72),.21)
    gold=m.mat('Pollen',(.99,.67,.12),.74)
    for i in range(52):
        def edge(j,s):
            a=tau*j/52
            r=1.+.05*sin(a*5)+.032*cos(a*7)
            return (s*1.56*r*cos(a),.055,s*.91*r*sin(a))
        m.face(jade,(0,.055,0),edge(i+1,.93),edge(i,.93))
        m.face(ink,edge(i,.93),edge(i+1,.93),edge(i+1,1),edge(i,1))
    for x,z,r in [(-1.,-.26,.18),(-1.18,.07,.11),(.9,.39,.142),(.67,.54,.082),(-.49,.7,.13)]:
        for i in range(1,12):
            a,b=tau*i/12,tau*(i+1)/12
            m.face(leaf,(x,.065,z),(x+r*cos(b),.068,z+r*sin(b)),(x+r*cos(a),.068,z+r*sin(a)))
        if r>.14:
            for j in range(8):
                a=tau*j/8
                m.gem(petal,(x+.052*cos(a),.098,z+.052*sin(a)),(.031,.053,.03),5)
            m.gem(gold,(x,.132,z),(.041,.038,.041))
    for z,x,w in [(-.51,-.47,.21),(-.55,-.26,.13),(.48,-.65,.12),(.41,-.53,.22),(.29,.47,.17)]:
        m.gem(water,(x,.059,z),(w,.001,.009),4)


    # Leave an open foreground for the maple and its two ripples. A pair of
    # rocky banks follow the actual waterline. The taller irises grow behind.
    moss=m.mat('River moss',(.24,.43,.14))
    shadow=m.mat('Reeds',(.025,.18,.114))
    stone=m.mat('Wet slate',(.088,.115,.16))
    quartz=m.mat('Bank stone',(.31,.308,.29))
    def pebble(x,z,r,j):
        sides=7
        def p(i,s,h):
            a=tau*i/sides
            k=r*s*(.99+.12*sin(4*a+j))
            return x+cos(a)*k,r*h,z+.78*sin(a)*k
        for i in range(sides):
            a,b=p(i,1.,.15),p(i+1,1.,.15)
            c,d=p(i+1,.63,.58),p(i,.63,.58)
            m.face(stone,a,b,c,d)
            m.face(stone,a,p(i,1.,-.39),p(i+1,1.,-.39),b)
            m.face(moss if j%4==0 else quartz,c,d,p(0,0,.7))
    def blades(x,z,h,j):
        for k in range(9):
            a=2.4*k+j
            c,s=cos(a),sin(a)
            r=h*(.32+.16*sin(3*a))
            y=h*(.69+.31*cos(4*a))
            w=.09*h
            l=(x-w*s,-.024,z+w*c)
            b=(x+w*s,-.024,z-w*c)
            mid=(x+r*c*.29,.52*y,z+r*s*.29)
            tip=(x+r*c,.89*y,z+r*s)
            m.face(shadow,l,b,mid)
            m.face(leaf,l,mid,tip)
            m.face(moss if k%3==0 else shadow,b,tip,mid)
        if j%3==0:
            for k in range(3):
                a=j+k*2.4
                tx,tz=x+.11*cos(a),z+.11*sin(a)
                top=h*(.74+.14*k)
                m.tube(shadow,(x,0,z),(tx,top,tz),.009,.006,4)
                for i in range(5):
                    ang=i*tau/5
                    m.gem(petal,(tx+.047*cos(ang),top,tz+.047*sin(ang)),(.037,.048,.033),4)
                m.gem(gold,(tx,top+.043,tz),(.027,.03,.027),4)
    for j in range(30):
        if j in (3,4,5,6,7,9,10,18,22,26,27):
            continue
        a=(j+.11*sin(j*3.1))*tau/30
        x,_,z=edge(a*52/tau,1.05)
        r=.125+.08*cos(a*4)+.066*sin(j)**2
        pebble(x,z,r,j)
        if j%2==0 or j%3==0:
            blades(x*1.14,z*1.18,.27+.21*abs(cos(j)),j)
    # Settle the banks into the two sides of the forest clearing.
    for i,(x,z,r) in enumerate([(-2.05,-.62,.52),(-2.63,-.74,.26),(-3.16,-1.01,.44),
            (-3.73,-1.98,.86),(-3.48,-2.57,.42),(-4.04,-1.15,.29),
            (1.14,-1.16,.38),(1.88,-1.35,.54),(2.42,-1.53,.31),
            (2.68,-2.1,.65),(2.04,-2.24,.43),(2.26,.23,.18)]):
        pebble(x,z,r*.66,i+3)
        for j in range(3):
            a=i+2.4*j
            blades(x+.25*cos(a),z+.26*sin(a),r*(.81+.24*sin(a)),i*3+j)


def build(art):
    dial(art('tutorial/ChromaSigil'))
    for name in ('tutorial/HealthPotion','tutorial/ManaPotion','city/health','city/mana'):
        bottle(art(name),'mana' in name.lower())
    moon(art('lake/moon'))
    float_lantern(art('lake/float'))
    maple(art('heart/leaf'))
    spring(art('heart/pool'))

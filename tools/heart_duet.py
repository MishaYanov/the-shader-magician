"""The sky over the Heart. Blender coordinates, X right, Z up. All layers use local pivots.
The two courses have identical 6 m repeats. The far skyline repeats every 36 m.
"""
from collections import defaultdict
from math import sin, cos, tau, pi
from random import Random

import bpy
import numpy as np


def enamel(name, rgb, light=0.):
    m = bpy.data.materials.new('Duet ' + name)
    m.use_nodes = True
    shader = m.node_tree.nodes.get('Principled BSDF')
    shader.inputs['Base Color'].default_value = (*rgb, 1.)
    shader.inputs['Emission Strength'].default_value = light
    return m.name


def firmament(shape):
    # Bake a gradient with two polar curtains, dust lanes and the last eclipse.
    # The sky dome would rotate around the camera. This panel stays behind the city.
    name = enamel('Vesper', (1.,1.,1.))
    m = bpy.data.materials[name]
    tex = m.node_tree.nodes.new('ShaderNodeTexImage')
    w,h = 1536,768
    img = bpy.data.images.new('Vesper sky',width=w,height=h,alpha=False)
    y,x = np.mgrid[-23:25:h*1j,-48:48:w*1j]
    rgb = np.empty((h,w,4),np.float32)
    stops = [(-23,(13,14,37)),(-5,(66,52,110)),(.2,(241,141,127)),
             (3,(166,92,154)),(7,(66,55,128)),(14,(20,30,74)),(25,(7,13,42))]
    for i in range(3):
        rgb[:,:,i] = np.interp(y+.38*np.sin(.33*x+y*.45),[p for p,c in stops],[c[i] for p,c in stops])
    for phase in (0,1.7):
        curtain = y-10.5-2.3*np.sin(.14*x+phase)-1.4*np.sin(.25*x+.8*phase)
        power = np.exp(-np.abs(curtain)*np.where(curtain>0,.49,2.25))
        power *= (.49+.07*np.cos(x*5.+y)+.07*np.cos(11.*x+y*2)+.27*np.sin(.33*x+phase))
        rgb[:,:,:3] += power[:,:,None]*np.array([4,102,86])
    r = np.hypot(x+11.6,y-8.6)
    rgb[:,:,:3] += np.exp(-abs(r-3.1)*.53)[:,:,None]*np.array([133,78,36])
    rgb[:,:,:3] += np.exp(-abs(r-3.1)*3.2)[:,:,None]*np.array([95,97,67])
    rgb[:,:,3] = 255
    img.pixels.foreach_set(np.clip(rgb/255,0,1).ravel())
    img.update()
    tex.image = img
    m.node_tree.links.new(tex.outputs[0],m.node_tree.nodes.get('Principled BSDF').inputs['Base Color'])
    o = shape('Sky', [(-48,22,-23),(48,22,-23),(48,22,25),(-48,22,25)], [(0,1,2,3)], name)
    layer = o.data.uv_layers.new()
    for loop, pair in zip(layer.data,[(0,0),(1,0),(1,1),(0,1)]):
        loop.uv = pair
    return o


def build(shape):
    ink = enamel('Ink',(.014,.018,.055))
    lapis = enamel('Lapis',(.038,.066,.16))
    shale = enamel('Shale',(.095,.115,.23))
    blue = enamel('Violet slate',(.16,.17,.32))
    lip = enamel('Chiseled edge',(.32,.33,.48))
    bronze = enamel('Bronze',(.53,.22,.075))
    gold = enamel('Sun metal',(.98,.56,.17),.38)
    dawn = enamel('Dawn', (1.,.66,.23),1.1)
    ice = enamel('Phosphor',(.13,.79,.89),1.)
    core = enamel('Core',(.95,.92,.67),1.)
    red = enamel('Thorn',(.91,.054,.21),.86)
    wine = enamel('Garnet',(.3,.011,.08))
    haze = [enamel('Ridge '+str(i),c) for i,c in enumerate(
        [(.39,.175,.31),(.22,.109,.245),(.11,.073,.176),(.057,.053,.141)])]
    groups = defaultdict(lambda:([],[]))
    def face(mat,*v):
        points,faces = groups[mat]
        faces.append(tuple(range(len(points),len(points)+len(v))))
        points.extend(v)
    def flush():
        parts = [shape('Duet',pts,polys,m) for m,(pts,polys) in groups.items()]
        groups.clear()
        return parts
    def panel(mat,y,*xz):
        face(mat,*[(x,y,z) for x,z in xz])
    def facet(mat,x,y,z,w,h):
        panel(mat,y,(x-w,z),(x,z-h),(x+w,z),(x,z+h))
    def ring(mat,x,y,z,r,width,n=72):
        def point(i,d):
            a=tau*i/n
            return x+d*cos(a),z+d*sin(a)
        for i in range(n):
            panel(mat,y,point(i,r),point(i+1,r),point(i+1,r-width),point(i,r-width))
    def mould(x,y,lo,hi,a,b,mat,n=8):
        def edge(z,r):
            return [(x+r*cos(tau*i/n),y+r*sin(tau*i/n),z) for i in range(n)]
        bot,top=edge(lo,a),edge(hi,b)
        for i in range(n):
            face(mat,bot[i-1],bot[i],top[i],top[i-1])
        face(mat,*top)
        face(mat,*bot[::-1])
    def ledge(mat,x,y,z,w,d,h,bevel=.04):
        a,b,c=w/2,d/2,min(bevel,w*.2,d*.2)
        plan=[(-a+c,-b),(a-c,-b),(a,-b+c),(a,b-c),(a-c,b),(-a+c,b),(-a,b-c),(-a,-b+c)]
        bot=[(x+u,y+v,z-h) for u,v in plan]
        top=[(x+u,y+v,z) for u,v in plan]
        face(mat,*top)
        face(mat,*bot[::-1])
        for i in range(8):
            face(mat,bot[i-1],bot[i],top[i],top[i-1])
    rng=Random(781)
    # Stars and surveyor's arcs behind the eclipse.
    for i in range(520):
        x,z=rng.uniform(-36,36),rng.uniform(.5,20)
        r=rng.uniform(.012,.045)
        facet(core if i%4 else ice,x,21.7,z,r,r*1.25)
        if i%17==0:
            facet(dawn,x,21.65,z,r*4,r*.57)
            facet(dawn,x,21.65,z,r*.65,r*6)
    x,z=-11.1,8.35
    ring(ink,x,20.,z,3.00,2.99,100)
    for r,w,m in [(3.,.135,core),(3.085,.055,dawn),(3.34,.026,gold),(4.47,.021,gold)]:
        ring(m,x,19.92,z,r,w,112)
    for i in range(48):
        a=tau*i/48
        arm=.51 if i%6==0 else .11
        def orbit(s,r):
            return x+r*cos(a)-s*sin(a),z+r*sin(a)+s*cos(a)
        panel(dawn,19.87,orbit(-.05,3.42),orbit(0,3.42+arm),orbit(.05,3.42))
    facet(core,x+2.22,19.85,z-2.04,.083,.91)
    facet(core,x+2.22,19.85,z-2.04,.57,.08)
    for k,mat in enumerate(haze):
        y=18-k
        def ridge(i):
            x=i*1.42
            return x,-.64-k*1.19+1.18*cos(.37*x+k)+rng.uniform(-.9,1.74)
        a=ridge(-34)
        for i in range(-33,35):
            b=ridge(i)
            panel(mat,y,(a[0],-27),(b[0],-27),b,a)
            if i%2==0:
                panel(haze[min(3,k+1)],y-.07,a,(a[0]+.4,a[1]-.6),((a[0]+b[0])/2,-10))
            a=b
    vault=flush()+[firmament(shape)]
    # A second layer slides at a fraction of the paving speed. Identical copies
    # on both sides make the reset invisible, even in an ultrawide window.
    for period in range(-2,3):
        rng.seed(287)
        offset=36*period
        for j in range(9):
            x=offset+j*4
            y=10+rng.random()*2.3
            z=-3.65+rng.random()*3.3
            size=rng.uniform(.36,1.05)
            if j in (3,7):
                z+=3.75
                size=1.29
            for i in range(3):
                dx=(i-1)*size*.88
                top=z-abs(dx)*rng.uniform(.7,2.7)
                width=(.59 if i==1 else .32)*size
                X=x+dx
                Y=y+i*.44
                mould(X,Y,-17,top,width*1.38,width,haze[3],7)
                mould(X,Y,top-.08,top+.03,width*1.21,width*1.21,haze[1],7)
                mould(X,Y,top,top+width*2.75,width*1.32,.035,lapis,7)
                mould(X,Y,top+width*2.7,top+width*3.52,.044,.012,gold,5)
                for h in range(5):
                    if rng.random()<.55:
                        facet(gold,X,Y-width*1.33,top-.39-h*.57,.046,.13)
            for i in range(12):
                a,b=pi*i/12,pi*(i+1)/12
                def pt(r,p):
                    return x+2+2.3*r*cos(p),-5.1+2.7*r*sin(p)
                panel(haze[3],12.6,pt(.9,a),pt(1,a),pt(1,b),pt(.9,b))
        for i in range(135):
            x=offset+rng.uniform(0,36)
            y=rng.uniform(4,9)
            z=rng.uniform(-7,9)
            r=rng.uniform(.014,.041)
            facet(gold if i%3 else ice,x,y,z,r,r*1.42)
    city=flush()
    def course(light):
        for i in range(-18,19):
            x=i*1.5
            ledge(ink,x,0,-.093,1.43,1.73,.23,.13)
            ledge(bronze,x,0,-.083,1.42,1.82,.051,.11)
            ledge(shale if i%2 else blue,x,0,0,1.477,1.86,.105,.11)
            for sign in [-1,1]:
                edge=sign*.872
                ledge(light,x,edge,.008,1.19,.051,.015)
                ledge(lip,x,edge*.78,.006,1.32,.032,.012)
                ledge(gold,x,edge,-.165,.91,.07,.026)
            facet(light,x,-.918,-.18,.081,.086)
            if i%4==0:
                for j in [-1,1]:
                    panel(bronze,-.71,(x,-.83),(x+j*1.13,-.28),(x+j*.59,-.28),(x,-.48))
                mould(x,0,-.57,-.22,.25,.61,lapis)
                mould(x,0,-.65,-.57,.21,.31,gold)
                mould(x,0,-.81,-.65,.036,.21,lapis)
                facet(light,x,-.04,-.88,.052,.096)
            else:
                mould(x,0,-.41,-.27,.22,.48,lapis,6)
        return flush()
    near=course(ice)
    far=course(dawn)
    # Jump the canines. Each has a darker shoulder, a polished facet and a light edge.
    ledge(wine,0,0,.045,2.,1.82,.086)
    for i in range(5):
        x=(i-2)*.391
        h=.73-abs(i-2)*.086
        for j in [-1,1]:
            y=j*.46
            top=(x+.1*(i-2),y,h)
            face(red,(x-.225,y-.21,.03),(x-.058,y-.32,.035),top)
            face(wine,(x-.058,y-.32,.035),(x+.205,y-.215,.035),top)
            face(ink,(x+.205,y-.215,.035),(x,y+.2,.03),top)
            face(wine,(x,y+.2,.03),(x-.225,y-.21,.03),top)
    for sign in (-1,1):
        ledge(red,sign*1.,0,.069,.06,1.86,.09)
    gap=flush()
    # A hanging, twin-bladed seal with the bottom 1.18 metres left open.
    for sign in (-1,1):
        y=sign*.78
        outline=[(-.66,2.38),(-.37,2.18),(0,2.56),(.37,2.18),(.66,2.38),
                 (.52,1.76),(.26,1.51),(0,1.19),(-.26,1.51),(-.52,1.76)]
        for k,p in enumerate(outline):
            panel(lapis if k%2 else ink,y,p,outline[k-1],(0,1.89))
            face(bronze, (p[0],y,p[1]),(p[0],0,p[1]),
                 (outline[k-1][0],0,outline[k-1][1]),(outline[k-1][0],y,outline[k-1][1]))
        for h,mat in [(1.39,gold),(1.68,dawn)]:
            for s in (-1,1):
                panel(mat,y-.017,(0,h),(s*.422,h+.402),(s*.41,h+.54),(0,h+.17))
        facet(core,0,y-.021,2.14,.067,.108)
    ledge(dawn,0,0,1.28,.087,1.59,.07)
    return {'vault':vault,'spindle':city,'wheel-null':near,'wheel-original':far,
            'gap':gap,'arch':flush()}

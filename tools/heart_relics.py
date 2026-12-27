"""Relics for the twin wheels. Blender local coordinates, Z up."""
from math import cos, sin, tau
from mathutils import Matrix

def relics(shape,box):
    def jewel(r,h,colors,at=(0,0,0),sides=7):
        # A twisted crown, narrow girdle and tapered pavilion catch different light.
        points=[]
        for z,w,twist in [(-1,.045,0),(-.34,.88,.35),(.22,1,0),(.44,.83,.1),(.95,.18,.5)]:
            for i in range(sides):
                a=tau*(i+twist)/sides
                points.append((at[0]+r*w*cos(a),at[1]+r*w*sin(a),at[2]+z*h))
        faces=[[] for _ in colors]
        faces[0].append(tuple(reversed(range(sides))))
        faces[-1].append(tuple(range(sides*4,sides*5)))
        for j in range(4):
            for i in range(sides):
                a=j*sides+i
                b=j*sides+(i+1)%sides
                faces[(i+j)%2].append((a,b,b+sides))
                faces[2 if j==2 or (i+j)%6==1 else (i+1)%2].append((a,b+sides,a+sides))
        return [shape('facet',points,f,m) for f,m in zip(faces,colors)]
    def rim(radius,depth,angle,mat):
        pts=[]
        for i in range(40):
            a=i*tau/40
            for w in [radius-depth,radius]:
                pts.append((w*cos(a),w*sin(a)*sin(angle),w*sin(a)*cos(angle)))
        return shape('halo',pts,[(i,i+1,(i+3)%80,(i+2)%80) for i in range(0,80,2)],mat)
    sun=('Brass','Light','White')
    frost=('Indigo','Ice','White')
    prism=jewel(.54,1.47,sun)+[rim(.79,.035,t,m) for t,m in [(.58,'Ice'),(-.58,'Brass')]]
    for side in (-1,1):
        prism+=jewel(.082,.22,frost,(side*.8,0,0))
    glow=jewel(.26,.5,frost)+[rim(.39,.024,.45,'Light')]
    fire=jewel(.32,.36,('Blush','Light','White'))
    for i in range(5):
        a=tau*i/5
        fire+=jewel(.076,.19,sun,(.27*cos(a),.27*sin(a),.18+.09*cos(2*a)),5)
    # Rebated bridge tiles with a repeating asymmetric gold edge and a luminous seam.
    bridge=[]
    for i in range(-2,3):
        x=.68*i
        for z,w,l,h,m in [(-.11,.55,2.12,.12,'Indigo'),(-.012,.65,2.27,.09,'Brass'),(.104,.625,2.30,.142,'Ash')]:
            bridge.append(box((x,0,z),(w,l,h),m))
        for side in (-1,1):
            bridge.append(box((x,side*1.015,.18),(.60,.064,.02),'Light'))
            for s in (-1,1):
                edge=box((0,0,0),(.31,.028,.014),'Brass')
                edge.matrix_world=Matrix.Translation((x+s*.13,side*.77,.181))@Matrix.Rotation(s*side*.59,4,'Z')
                bridge.append(edge)
    result=dict(prism=prism,glow=glow,fire=fire,bridge=bridge)
    for name,w,h in [('barrier',1.15,2.8),('clamp',1.7,.88)]:
        pieces=[]
        for sign in (-1,1):
            pieces.extend([box((0,0,sign*h*.46),(w,.68,h*.08),'Indigo'),
                           box((0,0,sign*h*.41),(w*.9,.69,h*.026),'Blush')])
            for i in range(5):
                x=(i-2)*w*.19
                length=h*(.33-.049*(i%2))
                pieces+=jewel(.11*w,length,('Obsidian','Indigo','Blush'),(x,.08*sin(i),sign*h*.22),5)
        result[name]=pieces
    return result

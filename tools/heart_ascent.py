"""Authored ascent, in Blender coordinates. The reflected half starts at Y=69."""
from math import sin, cos, pi, tau
from pathlib import Path
import bpy
from mathutils import Matrix,Vector

def build(shape,box,cols):
    cache={}
    def asset(name,at,dims,angle=0):
        if name not in cache:
            path=next(Path('assets/library').rglob(name+'.glb')) if name.startswith('SM_') else Path('assets/models/lake')/(name+'.glb')
            bpy.ops.object.select_all(action='DESELECT')
            bpy.ops.import_scene.gltf(filepath=str(path.resolve()))
            src,=[o for o in bpy.context.selected_objects if o.type=='MESH']
            cache[name]=src
        src=cache[name]
        lo,hi=[Vector(map(f,zip(*src.bound_box))) for f in (min,max)]
        size=hi-lo
        o=src.copy()
        o.matrix_world=Matrix.Translation(at)@Matrix.Rotation(angle,4,'Z')@Matrix.Diagonal([*(a/b for a,b in zip(dims,size)),1])@Matrix.Translation(-(lo+hi)/2)
        return o
    def gem(at,w,h,mat):
        x,y,z=at
        pts=[(x+w*cos(i*pi/3),y+w*sin(i*pi/3),z) for i in range(6)]+[(x,y,z+h),(x,y,z-h)]
        return shape('prism',pts,[(i,(i+1)%6,k) for i in range(6) for k in (6,7)],mat)
    base=[o for o in cols[1] if o.name.startswith(('Wheel','Flower hub','Seed'))]
    lamps=[]
    def lantern(x,y,z,i):
        # Recut the village crystal silhouette with the mirror's two enamel colours.
        stone=asset('SM_Stylized_Crystal_01_CrystalA',(x,y,z+.19),(.54,.5,.86),i*2.4)
        stone.data=stone.data.copy()
        stone.data.materials.clear()
        for name in ('Indigo','Ice','Light'):
            stone.data.materials.append(bpy.data.materials[name])
        for face in stone.data.polygons:
            light=face.normal.dot(Vector((.46,-.54,.70)))
            face.material_index=2 if light>.72 else int(light>-.15)
        lamps.append(stone)
        for sign in (-1,1):
            lamps.append(gem((x+.32*sign,y,z+.17+.09*sign),.045,.11,'Light'))
    road=[]
    gate=[]
    city=[o for o in cols[5] if o.name.startswith(('Cliff','Roof','Still fleck'))]
    for lane in [-1,0,1]:
        x=3.25*lane
        for k in range(-5,4):
            dest=base if k<0 else road
            y=(k+.5)*1.6+(64 if k>=0 else 0)
            dest.append(asset('SM_Basic_slab',(x,y,(-.18 if k<0 else 15.82)),(3.48,1.85,.38),pi*(k%2)))
        for i in range(48):
            y=(i+.5)*4/3
            gap={0:7,1:11,-1:13}[lane]*8/3
            if abs(y-gap)<1.1:
                for sign in (-1,1):
                    road.append(gem((x+sign*1.36,y,y/4+.12),.11,.28,'Blush'))
                continue
            road.append(asset('SM_Stone_Stair',(x,y,y/4),(3.22,4/3,1/3)))
            for j in range(2):
                edge=y+j*2/3
                for sign in [-1,1]:
                    road.append(box((x+sign*1.47,edge-1/3,edge/4+.009),(.042,.655,.012),'Ice' if lane==0 else 'Brass'))
                if abs(edge-gap)<2.1:
                    road.append(box((x,edge-.05,edge/4+.013),(3.1,.09,.016),'Blush'))
    # Loft a continuous stone bed beneath the irregular slabs.
    for offset,height in [(-4.,-.14),(71.9,15.84)]:
        count=4 if offset<0 else 8
        for i in range(count):
            road.append(asset('SM_Stone_Stair',(0,offset-count+1+2*i,height),(9.95,2.02,.12)))
    # Carved bridge piers echo the alternating warm and cool clockwork.
    for sign in [-1,1]:
        for i in range(9):
            y=8*i
            x=5.26*sign
            z=y/4
            road.append(asset('SM_Bridge_handrail_column_1',(x,y,z+.33),(.72,.72,2.88),pi/2))
            lantern(x,y,z+2.08,i)
            if i<8:
                rail=box((x,y+4,z+1.77),(.14,8.28,.16),'Brass')
                rail.matrix_world=Matrix.Translation((x,y+4,z+1.77))@Matrix.Rotation(.24497866,4,'X')@Matrix.Translation((-x,-y-4,-z-1.77))
                road.append(rail)
            if i%2==0:
                city.append(asset('SM_Stone_pillar',(sign*6.9,y,z-9.),(4.7,4.6,18.),i*.6))
        for i,y in enumerate([16,54]):
            x=sign*(15. if i==0 else 19.)
            z=y*.25
            city.append(asset('SM_Stone_pillar',(x,y,z-11.),(8.5,8.,21.),i))
            city.append(asset('SM_Stylized_TowerGuard',(x,y,z+3.2),(7.,7.,11.),sign*pi/2))
        gate.append(asset('SM_Bridge_handrail_column_1',(sign*6.8,69.,17.2),(1.85,1.85,9.6)))
    # A recessed mirror with a solid dark back. The moving figure occupies
    # the space between the front bezel and this backing, above the reflected landing.
    for i in range(6):
        for lane in [-1,0,1]:
            gate.append(asset('SM_Basic_slab',(lane*3.25,70.4+i*1.6,15.8),(3.48,1.86,.38)))
    def arc(r,w,y,start,end,mat,n=96):
        pts=[]
        for i in range(n+1):
            a=start+(end-start)*i/n
            for rad in (r-w,r):
                pts.append((cos(a)*rad,y,sin(a)*rad))
        return shape('arc',pts,[(i,i+1,i+3,i+2) for i in range(0,2*n,2)],mat)
    iris=[]
    for r,w,d,mat in [(7.7,.84,0,'Indigo'),(7.76,.11,-.01,'Brass'),(7.53,.04,-.02,'Ice'),(7.04,.15,-.03,'Brass'),(6.82,.044,-.04,'Ice')]:
        iris.append(arc(r,w,d,0,tau,mat))
    for i in range(72):
        a=i*tau/72
        iris.append(arc(7.44,.29 if i%3==0 else .13,-.055,a,a+.016,'Light' if i%3==0 else 'Brass',2))
    for i in range(7):
        a=i*tau/7
        iris.append(arc(6.61,.05,0,a,a+.63,'Light',18))
        iris.append(arc(6.43,.025,.04,a+.21,a+.66,'Ice',14))
        gem_part=gem((0,0,0),.25,.58,'Ice' if i%2 else 'Light')
        gem_part.matrix_world=Matrix.Translation((7.24*cos(a),-.21,7.24*sin(a)))@Matrix.Rotation(pi/2-a,4,'Y')
        iris.append(gem_part)
    # Reflect the last pair of piers and inset a silver seam at the glass.
    for side in [-1,1]:
        for y in [64.,74.]:
            gate.append(asset('SM_Bridge_handrail_column_1',(side*4.65,y,16.46),(.68,.68,2.88),pi/2))
            lantern(side*4.65,y,18.21,y)
        for x in (1.63,4.42):
            gate.append(box((side*x,69.,16.03),(.026,10.,.012),'Brass'))
    gate.append(box((0,69.,16.034),(9.6,.036,.018),'Ice'))
    # Midnight field beyond the reflected landing. Swept arcs frame a clear centre.
    rim=[(12.2*cos(a*tau/96.),81.,22.+12.2*sin(a*tau/96.)) for a in range(96)]
    gate.append(shape('midnight',rim,[tuple(range(96))],'Obsidian'))
    for i in range(14):
        start=i*tau/7 + .12*(i//7)
        pts=[]
        for j in range(45):
            t=j/44
            a=start+t*1.52
            r=3.75+t*7.6
            w=(.21 if i<7 else .044)*sin(t*pi)
            for d in [0,w]:
                pts.append(((r+d)*cos(a),80.5-i*.012,22.+(r+d)*sin(a)))
        gate.append(shape('comet',pts,[(k,k+1,k+3,k+2) for k in range(0,88,2)],'Indigo' if i<7 else 'Ice'))
    for i in range(152):
        a=i*2.4
        r=1.+(i*17%101)*.10
        k=.013+.003*(i%9)
        gate.append(gem((r*cos(a),80.1,22.+r*sin(a)),k,k*2,'Ice' if i%4 else 'Light'))
    # Echo is the same cut-glass creature introduced at Mirror Lake.
    echo=[asset('echo',(0,0,0),(1.04,.83,1.52))]
    return dict(threshold=base,steps=road,lanterns=lamps,city=city,clock=gate,mirror=iris,echo=echo)

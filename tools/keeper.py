"""The Stillwind Keeper, a carved barn owl and an enamel mantle.

Run build(output_directory) in an empty Blender file with Game Engine Static
GLB registered. The two mesh origins match the shipped Chroma tracks. All
sculpt coordinates below are (right, forward, height) from the courtyard.
"""
from pathlib import Path
from math import pi, cos, sin, tau, sqrt, exp
import bpy
import bmesh
from mathutils import Vector

V = Vector
STONE = 'Moonstone'
BONE = 'Ivory'
SAND = 'Honey stone'
BRONZE = 'Brushed bronze'
INK = 'Slate'
GOLD = 'Gilt'
SUN = 'Crown'
ICE = 'Pearl'
BLUE = 'Lapis'
DARK = 'Indigo'
SKY = 'Cornflower'
RED = 'Vermilion'
ROSE = 'Rose'
PALETTE = {
    STONE: ('C2B6A3', .05, .56), BONE: ('FFF1CE', .07, .43),
    SAND: ('9C8066', .09, .59), INK: ('242B43', .24, .32),
    BRONZE: ('AE6830', .46, .36), GOLD: ('EBA646', .5, .32),
    SUN: ('FFBC17', .21, .34), ICE: ('FFF1C8', .12, .26),
    BLUE: ('1251C5', .10, .42), DARK: ('112E76', .15, .5),
    SKY: ('338FFF', .08, .35), RED: ('E51438', .06, .38),
    ROSE: ('FF4854', .05, .37), 'Iris': ('B16B21', .29, .29),
    'Obsidian': ('10152A', .15, .19), 'Garnet': ('900C2C', .1, .35)
}


def material(name):
    hexcode, metal, rough = PALETTE[name]
    color = tuple((int(hexcode[i:i+2], 16)/255.)**2.2 for i in (0, 2, 4)) + (1.,)
    m = bpy.data.materials.new(name)
    m.diffuse_color = color
    m.use_nodes = True
    bs = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bs.inputs['Base Color'].default_value = color
    bs.inputs['Roughness'].default_value = rough
    bs.inputs['Metallic'].default_value = metal
    return m


def curve(points, count):
    """Cubic interpolation with duplicated endpoints."""
    p = [V(x) for x in points]
    p = [p[0]] + p + [p[-1]]
    result = []
    for i in range(len(p)-3):
        a,b,c,d = p[i:i+4]
        for j in range(count):
            t = j/count
            result.append((2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+
                           (-a+3*b-3*c+d)*t**3)*.5)
    return result+[p[-1]]


class Carving:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.slots = {}
        self.colors = []

    def shell(self, rings, mat, loop=False, transverse=False):
        n = len(rings[0])
        start = len(self.vertices)
        for ring in rings:
            assert len(ring)==n
            self.vertices.extend(ring)
        def face(indices, stripe):
            self.faces.append(indices)
            name = mat if isinstance(mat,str) else mat[stripe]
            self.colors.append(self.slots.setdefault(name,len(self.slots)))
        for j in range(len(rings)-1+int(loop)):
            k=start+n*j
            l=start+n*((j+1)%len(rings))
            for i in range(n):
                end=(i+1)%n
                face((k+i,k+end,l+end,l+i),i if transverse else j)
        if not loop:
            end=start+n*(len(rings)-1)
            face(tuple(reversed(range(start,start+n))),0)
            face(tuple(range(end,end+n)),-1)

    def oval(self, mat, p, size, n=16, m=9, tilt=0.):
        x,y,z=p
        w,d,h=size
        rows=[]
        for j in range(m+1):
            a=(j/m-.5)*(pi-.018)
            row=[]
            for i in range(n):
                b=tau*i/n
                u,v=w*cos(a)*sin(b), h*sin(a)
                row.append((x+u*cos(tilt)+v*sin(tilt),y+d*cos(a)*cos(b),z+v*cos(tilt)-u*sin(tilt)))
            rows.append(row)
        self.shell(rows,mat)

    def turn(self, mat, profile, n=48, wave=None):
        rings=[]
        for z,r in profile:
            def at(a):
                radius = r+(wave(a,z) if wave else 0)
                return (radius*sin(a),radius*cos(a),z)
            rings.append([at(tau*i/n) for i in range(n)])
        self.shell(rings,mat)

    def stroke(self, mat, path, width, sides=7, loop=False):
        points = [V(p) for p in path]
        rings=[]
        for i,p in enumerate(points):
            before = points[i-1] if loop or i else p
            after = points[(i+1)%len(points)] if loop or i+1<len(points) else p
            axis = (after-before).normalized()
            if i==0 or loop:
                guide = V((0,1,0)) if abs(axis.y)<.92 else V((0,0,1))
            a=axis.cross(guide).normalized()
            guide=a.cross(axis).normalized()
            r=width(i/(len(points)-1)) if callable(width) else width
            rings.append([p+r*(a*sin(tau*j/sides)+guide*cos(tau*j/sides)) for j in range(sides)])
        self.shell(rings,mat,loop)

    def plume(self,mat,path,width,depth,side_axis=(1,0,0),div=4):
        line=curve(path,div)
        rings=[]
        for j,p in enumerate(line):
            t=j/(len(line)-1)
            r=.018+sin(pi*t)**.72*(1.27-.55*t)
            axis=(line[min(j+1,len(line)-1)]-line[max(0,j-1)]).normalized()
            normal=axis.cross(V(side_axis)).normalized()
            right=normal.cross(axis)
            rings.append([p+r*(width*right*cos(tau*i/10)+depth*normal*sin(tau*i/10)) for i in range(10)])
        self.shell(rings,mat)

    def object(self, name, pivot, source_id):
        mesh=bpy.data.meshes.new('Valley '+name)
        mesh.from_pydata([(x,-y,z) for x,y,z in (V(p)-V(pivot) for p in self.vertices)],[],self.faces)
        mesh.update()
        for key in self.slots:
            mesh.materials.append(material(key))
        for poly,slot in zip(mesh.polygons,self.colors):
            poly.material_index=slot
            poly.use_smooth=True
        assert not mesh.validate(verbose=True)
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        mesh['game_engine_mesh_id']=source_id
        obj=bpy.data.objects.new(name+' Export',mesh)
        bpy.context.scene.collection.objects.link(obj)
        print(name,len(mesh.vertices),len(mesh.loop_triangles),len(mesh.materials))
        return obj


def plinth(s):
    # Fluted ivory drum with a dark bronze throat and petal capitals.
    s.turn(STONE,[(0,1.365),(.008,1.41),(.032,1.45),(.085,1.45),(.134,1.40),(.165,1.30),(.18,1.27)],64)
    s.turn([SAND,GOLD,BRONZE,BONE,STONE,INK,INK],[(.15,1.28),(.18,1.3),(.204,1.3),(.227,1.26),(.25,1.24),(.305,1.12),(.335,1.12),(.365,1.08)])
    s.turn(STONE,[(.35,1.07),(.39,1.055),(.45,1.018),(.5,.97),(.98,.94),(1.035,.96),(1.085,1.01)],128,
           lambda a,z:.026*cos(24*a)*sin((z-.35)*pi/.735))
    s.turn([INK,GOLD,INK,BRONZE,SAND,BONE,STONE,INK,GOLD,BONE,STONE],
           [(1.05,1.),(1.08,1.04),(1.105,1.055),(1.145,1.055),(1.176,1.09),(1.202,1.13),(1.22,1.21),
            (1.26,1.24),(1.29,1.24),(1.31,1.24),(1.337,1.21),(1.35,1.16)],64)
    for k in range(12):
        a=k*tau/12
        def at(rad,z,offset=0.):
            return rad*sin(a+offset),rad*cos(a+offset),z
        s.plume(SAND,[at(.99,.4),at(1.,.64),at(.976,1.04)],.090,.039,(cos(a),-sin(a),0.),3)
        for sign in (-1,1):
            s.stroke(GOLD,curve([at(1.014,.51),at(.997,.69,.077*sign),at(.968,.86,.13*sign),at(.99,1.06,.26*sign)],4),.013,6)
        s.oval(BRONZE,at(1.015,.76),(.049,.049,.099),8,4)
    s.turn([INK,BRONZE,GOLD],[(.325,1.108),(.361,1.126),(.39,1.11),(.411,1.053)])


def owl(s):
    # The breast tapers into the feet. Retain a notch of unpainted stone
    # between the two folds of the blue mantle.
    s.oval(STONE,(0,.025,2.24),(.822,.718,.878),38,21)
    s.oval(BONE,(0,.468,2.18),(.55,.287,.713),25,15)
    for j in range(4):
        z=2.36-.16*j
        for k in range(4-j%2):
            x=.17*(k-(3-j%2)/2)
            y=.47+.29*sqrt(max(0.,1.-(x/.55)**2-((z-2.18)/.713)**2))
            s.plume(STONE if (k+j)%3 else BONE,[(x,y-.025,z+.09),(x,y+.025,z),(x,y-.012,z-.16)],.095,.033,div=3)
    for side in (-1,1):
        for j in range(3):
            x=side*(.255+.127*j)
            s.plume(SAND,[(x,.29,1.56),(x,.55,1.514),(x,.68,1.394)],.085,.109,div=4)
            s.plume(BRONZE,[(x,.52,1.504),(x,.68,1.451),(x+.014*side,.75,1.357)],.051,.056,div=3)
        # Layered flight feathers at the outer shoulder and tail.
        for layer in range(2):
            for j in range(6):
                a=1.39+.326*j
                x=side*sin(a)
                y=cos(a)
                lift=.15*cos(a)
                s.plume(STONE if (j+layer)%3 else BONE,
                        [(x*.78,y*.71,2.64+lift+layer*.14),
                         (x*(1.012+.07*layer),y*(1.01+.09*layer),2.13+lift+layer*.33),
                         (x*(1.16+.025*layer),y*1.11-.16,1.53+lift+layer*.57)],
                        .183,.096,(cos(a),-side*sin(a),0.),5)
    # Round skull and paired heart-shaped discs behind the eyes.
    s.oval(STONE,(0,.025,3.375),(.883,.69,.704),44,25)
    for side in (-1,1):
        def p(x,d,z):
            return (side*x,d,z)
        s.plume(STONE,[p(.38,.04,3.71),p(.668,.0,3.852),p(.88,-.09,4.0),p(1.02,-.17,4.165)],
                .193,.24,(1,0,-side*.78),6)
        for j in range(3):
            s.plume(BONE if j==0 else STONE,
                    [p(.47,.41,3.56+.08*j),p(.805,.243,3.54+.093*j),
                     p(1.015-j*.019,-.015,3.64+.116*j)],.082,.065,(0,0,1),4)
        s.oval(SAND,p(.335,.476,3.415),(.48,.225,.483),31,18,side*.145)
        s.oval(BONE,p(.328,.509,3.429),(.467,.222,.469),32,18,side*.153)
        # A fan of short sculpted barbs follows the contour of the face.
        for j in range(14):
            a=-2.28+j*.217
            def ray(r,d):
                return p(.337+r*cos(a),d,3.462+r*sin(a))
            s.plume(BONE if j%3 else STONE,
                    [ray(.25,.694),ray(.36,.667),ray(.462+.044*sin(3.6*a),.548)],
                    .052,.038,(-side*sin(a),0,cos(a)),3)
        # Deep concentric sockets, inset amber irises and obsidian pupils.
        for key,r,d,h in [(SAND,.271,.697,.06),(BRONZE,.251,.726,.052),
                          (INK,.228,.751,.056),('Iris',.194,.778,.059),
                          ('Obsidian',.151,.811,.048)]:
            s.oval(key,p(.337,d,3.458),(r,h,r*1.055),28,12)
        for j in range(12):
            a=tau*j/12
            s.oval(GOLD,p(.337+.172*cos(a),.807,3.458+.18*sin(a)),(.008,.006,.021),6,4,pi/2-side*a)
        s.oval(BONE,(side*.337-.043,.854,3.532),(.039,.017,.043),12,7)
        s.oval(BONE,(side*.337+.048,.849,3.398),(.014,.01,.016),8,5)
        # The crest sweeps from the beak to the ear, leaving the eye open.
        for j in range(3):
            crest=[p(.018,.802,3.39+j*.061),p(.126,.777,3.633+j*.044),
                   p(.397,.703,3.77+j*.044),p(.712,.498,3.799+j*.043),
                   p(.947-j*.05,.161,3.938+j*.053)]
            s.plume(BONE if j!=1 else STONE,crest,.073,.067,(0,0,1),5)
        s.stroke(GOLD,curve([p(.045,.804,3.51),p(.216,.803,3.706),p(.492,.683,3.78),p(.728,.496,3.813)],5),
                 lambda t:.006+.012*sin(pi*t))
    # Hooked, swept beak, broad at the bridge and tapering past the chin.
    rings=[]
    for z,d,w,r in [(3.467,.75,.016,.033),(3.39,.785,.093,.093),(3.309,.789,.125,.158),
                    (3.237,.832,.101,.15),(3.145,.885,.061,.095),(3.076,.914,.018,.03),(3.061,.903,.004,.005)]:
        rings.append([(w*cos(tau*i/20),d+r*sin(tau*i/20),z) for i in range(20)])
    s.shell(rings,[SAND,BRONZE,GOLD,GOLD,BRONZE,INK])


def cloak(h):
    # A double-sided bell of folded enamel. Folds are strongest on the free
    # hem and converge on the neckline. The reverse also needs to read.
    def at(a,t,offset=0.):
        a=a+.056*t*t+.046*sin(3*a)*t
        pleat=.065*cos(12*a+.68*t)*(.23+.77*t)
        r=.637+.379*(1.-(1.-t)**3)+.085*t*t+pleat+offset
        d=.603+.225*(1.-(1.-t)**4)+.072*t*t+pleat*.76+offset
        return (r*sin(a),d*cos(a),2.984-1.275*t-.07*t*sin(3*a+.62)-.10*sin(t*pi)*cos(2*a)+.055*t*cos(6*a))
    def sample(u,t,offset=0.):
        edge=.153+.275*t+.018*sin(pi*t)
        return at(edge+(tau-2*edge)*u,t,offset)
    # Close across the lining to avoid open or single-sided hems.
    rings=[]
    for i in range(97):
        u=i/96
        rings.append([sample(u,k/15) for k in range(16)]+[sample(u,k/15,-.061) for k in range(15,-1,-1)])
    h.shell(rings,[DARK,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,BLUE,SKY,BLUE,ICE]+[DARK]*16,transverse=True)
    for t,mat,w in [(.023,ICE,.02),(.124,SKY,.012),(.904,ICE,.012),(.97,DARK,.022),(.993,ICE,.022)]:
        h.stroke(mat,[sample(i/144,t,.014) for i in range(145)],w,6)
    for sign in [-1,1]:
        def panel(a,t,offset=.025):
            return sample(a if sign<0 else 1-a,t,offset)
        for u,mat,w in [(0.,ICE,.028),(.012,SKY,.018),(.026,ICE,.009)]:
            h.stroke(mat,[panel(u,k/40) for k in range(41)],w)
        # Three pale sewn waves echo the blue bucket even in grayscale.
        for j in range(3):
            h.stroke(ICE,[panel(.045+i/36*.129,.62+.059*j+.021*cos(4*pi*i/36),.022) for i in range(37)],.0105,6)
        for j in range(4):
            u=.056+.034*j
            h.stroke(ICE,[panel(u-.006*cos(i*tau/4),.834+.029*sin(i*tau/4),.025) for i in range(4)],.011,5,True)
        # A swept raised collar leading into the red brooch.
        path=curve([(0,.856,2.657),(sign*.414,.79,2.723),(sign*.848,.352,2.802),
                    (sign*.796,-.43,2.807),(sign*.482,-.69,2.858),(0,-.723,2.862)],7)
        h.stroke(DARK,path,.093,12)
        h.stroke(ICE,[p+V((0,.034,-.076)) for p in path],.019)
        h.stroke(SKY,[p+V((0,.064,.03)) for p in path],.026)


def regalia(h):
    # Scalloped diadem with a swept rim and inset lozenges. The centre
    # finial is highest so it reads as a crown from the bench below it.
    h.turn([GOLD,BRONZE,SUN,SUN,ICE],[(3.878,.471),(3.915,.573),(3.956,.615),
           (4.012,.62),(4.062,.635),(4.087,.637)],64)
    def crown(a,t):
        rise=(.5+.5*cos(8*a))**2
        z=4.064+t*(.069+(.264+.14*cos(a)**6)*rise)
        r=.622+(z-4.064)*.308
        return V((r*sin(a),r*cos(a),z))
    n=160
    rims = [[crown(tau*i/n,t) for i in range(n)] for t in (0,.5,1)]
    inside = [[V((v.x*.955,v.y*.955,v.z)) for v in row] for row in reversed(rims)]
    h.shell(rims+inside,[SUN,SUN,ICE,GOLD,GOLD])
    h.stroke(ICE,[crown(tau*i/n,.99) for i in range(n)],.018,6,True)
    for k in range(8):
        a=k*tau/8
        tip=crown(a,1.)
        h.oval(SUN,tip,(.048,.048,.057),12,7)
        h.oval(ICE,tip+V((.012*sin(a),.012*cos(a),.022)),(.024,.024,.025),10,6)
        def pos(s,r,z):
            return V((sin(a)*r+s*cos(a),cos(a)*r-s*sin(a),z))
        lozenge=[pos(-.070,.695,4.17),pos(0,.731,4.31),pos(.070,.695,4.17),pos(0,.667,4.102)]
        h.stroke(GOLD,lozenge,.019,7,True)
        h.oval(ICE,pos(0,.699,4.182),(.032,.032,.062),9,5)
        for i in [-1,1]:
            h.stroke(SUN,curve([pos(i*.062,.666,4.07),pos(i*.148,.65,4.151),
                                pos(i*.237,.629,4.115),pos(i*.27,.641,4.24)],4),
                     lambda t:.02-.01*t,7)
            h.oval(SUN,pos(i*.27,.641,4.24),(.027,.027,.04),10,6)
        for j in [-1,0,1]:
            b=a+j*tau/24
            h.stroke(ICE,[(.631*sin(b-.048),.631*cos(b-.048),3.972),
                          (.64*sin(b+.051),.64*cos(b+.051),4.046)],.009,5)
    # Cupped petal whorls, a warm centre and dotted cream stamens.
    c=V((0.,.938,2.667))
    h.oval('Garnet',c,(.265,.131,.265),22,11)
    for j,(num,radius,d) in enumerate([(6,.372,.023),(6,.256,.105),(5,.166,.16)]):
        for k in range(num):
            a=tau*(k/num+j*.072)
            direction=V((sin(a),0,cos(a)))
            cross=V((cos(a),0,-sin(a)))
            rings=[]
            for i in range(10):
                u=i/9
                r=radius*(.045+.955*u)
                w=radius*(.035+.513*sin(pi*u)**.81)*(.6+.63*u)
                offset=c+direction*r+V((0,d+.061*sin(pi*u)+.047*u**4,0))
                ring=[]
                for l in range(10):
                    theta=l*tau/10
                    ring.append(offset+cross*w*cos(theta)+V((0,.026*sin(theta)+w*.42*cos(theta)**2,0)))
                rings.append(ring)
            h.shell(rings,['Garnet',RED,RED,RED,RED,RED,RED,ROSE,ROSE])
    h.oval(ICE,c+V((0,.235,0)),(.092,.062,.092),18,10)
    for j in range(8):
        a=tau*j/8
        h.oval(ICE,c+V((.126*sin(a),.269,.126*cos(a))),(.021,.023,.021),9,6)


def build(out):
    if len(bpy.data.objects) or bpy.context.mode!='OBJECT':
        raise RuntimeError('Use an empty Blender scene in Object Mode')
    if bpy.context.scene.unit_settings.scale_length!=1.:
        raise ValueError('Unit scale must be 1')
    out=Path(out)
    out.mkdir(parents=True,exist_ok=True)
    s,h=Carving(),Carving()
    plinth(s)
    owl(s)
    cloak(h)
    regalia(h)
    parts=[(s,'Keeper',(0.,0.,2.30349994),'97df92e5-1fc9-46c6-b7e0-63d65479dc4e'),
           (h,'Hints',(0.,-.013204992,3.176650527),'0b9dec05-b976-483f-b9f4-0ab8fe5f04eb')]
    for data,name,pivot,source_id in parts:
        obj=data.object(name,pivot,source_id)
        bpy.ops.object.select_all(action='DESELECT')
        obj.select_set(True)
        bpy.context.view_layer.objects.active=obj
        bpy.context.view_layer.update()
        assert bpy.context.selected_objects==[obj]
        # Reduce the small fillets on a disposable export mesh. The
        # authoring file retains the original continuous carving.
        source = obj.data
        source.name = 'Original '+name
        obj.data = source.copy()
        obj.data.name = 'Valley '+name
        simplify = obj.modifiers.new('Fillets','DECIMATE')
        simplify.ratio = .39
        simplify.use_collapse_triangulate = True
        bpy.ops.object.modifier_apply(modifier=simplify.name)
        assert obj.data['game_engine_mesh_id']==source_id
        assert bpy.ops.export_scene.game_engine_glb(filepath=str(out/(name+'.glb')))=={'FINISHED'}
        exported = obj.data
        obj.data = source
        bpy.data.meshes.remove(exported)
        source.name = 'Valley '+name
        x,y,z=pivot
        obj.location=(x,-y,z)
    bpy.context.view_layer.update()
    bpy.ops.wm.save_as_mainfile(filepath=str(out/'Keeper.blend'),check_existing=False)

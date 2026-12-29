"""Assemble the chase from the approved side-view study before chunking.
Keep the entrance, practice ledge and final shelf at their authored scale.
"""
from pathlib import Path

HOURGLASS = 14.85
WAKE = 26
# Each pair is an open interval. Blue bears walking, violet bears hover.
SPANS = [(10,14,False),(19,24,True),
         (36,44,False),(49,58,True),(66,75,False),(80,90,True),
         # Keep hovering over the first climber ridge. The next ridge
         # lies between two walking spans with matching violet gates.
         (108,118,True),(123,132,False),(139,149,False),(154,163,True),(170,181,False),
         (200,210,True),(215,225,False),(231,241,True),(247,257,False),(263,272,True)]
WALLS = [(7,False),(16,True),(32,False),(77,False),(95,False),
         (121,True),(137,True),(152,False),(166,True),(186,False),
         (213,True),(229,False),(245.8,True),(262,False),(274,True)]
HURDLES = [62,104.5,135.5,196,244,260]
DROP = 278
OFFSET = DROP-116

def write_route():
    def vals(rows):
        return ',\n'.join('    ('+', '.join(str(x).lower() if isinstance(x,bool) else str(float(x)) for x in row)+')' for row in rows)
    Path('gameplay/areas/crystal-caverns/cavern_course.rs').write_text(
        '// Generated from the same intervals as the Blender bake by tools/cavern_course.py.\n'
        f'pub const HOURGLASS:f32={HOURGLASS};\n'
        f'pub const WAKE:f32={WAKE}.;\n'
        f'pub const DROP:f32={DROP}.;\n'
        f'pub const SPANS:[(f32,f32,bool);{len(SPANS)}]=[\n{vals(SPANS)},\n];\n'
        f'pub const WALLS:[(f32,bool);{len(WALLS)}]=[\n{vals(WALLS)},\n];\n'
        f'pub const HURDLES:[f32;{len(HURDLES)}]=[{", ".join(str(float(x)) for x in HURDLES)}];\n')

def extend(gather,center):
    import bpy
    from mathutils import Matrix, Vector
    write_route()
    # Re-use linked meshes, never stretch the approach or the side-view character.
    def shift(o,x):
        o.matrix_world = Matrix.Translation((x,0,0)) @ o.matrix_world
    def copy(o,matrix):
        c=o.copy()
        o.users_collection[0].objects.link(c)
        c.matrix_world=matrix @ o.matrix_world
        return c
    def tile(source,start,end,lo,hi):
        scale=(hi-lo)/(end-start)
        trans=Matrix.Translation((lo-scale*start,0,0)) @ Matrix.Diagonal((scale,1.,1.,1.))
        for o in source:copy(o,trans)
    terrain=gather('Basalt')
    glass=gather('Shift')
    bank=[o for o in terrain if 44<=center(o)[0]<49 and center(o)[1]>-4]
    shelf=min(terrain,key=lambda o:abs(center(o)[0]-40)+abs(center(o)[1]+4.6))
    bridges=[[o for o in glass if a-.1<center(o)[0]<b+.1] for a,b in [(36,44),(49,58)]]
    gates=[[o for o in glass if a-.12<center(o)[0]<a+1.65] for a in [7,16]]
    assert bank and all(bridges) and min(map(len,gates)) >= 30
    for o in terrain+glass:
        x=center(o)[0]
        if x>=116:shift(o,OFFSET)
        elif x>=58:o.hide_render=True
    def shore(a,b):
        n=max(1,round((b-a)/5))
        for j in range(n):
            tile(bank,44,49,a+(b-a)*j/n,a+(b-a)*(j+1)/n)
    end=58
    for a,b,purple in SPANS[4:]:
        shore(end,a)
        tile(bridges[purple],49 if purple else 36,58 if purple else 44,a,b)
        copy(shelf,Matrix.Translation(((a+b)/2-40,0,0)))
        end=b
    shore(end,DROP)
    for x,purple in WALLS[3:]:
        tile(gates[purple],0,1,x-(16 if purple else 7),x-(16 if purple else 7)+1)
    # Keep the full outline visible as the hero phases through. Behind the
    # running plane, compensate for the fixed lens pitch to keep contact.
    bpy.context.view_layer.update()
    for o in gather("Shift"):
        if any(x-.09<center(o)[0]<x+1.7 for x,_ in WALLS):
            o.location.y+=2.45
            o.location.z-=.204
    for o in gather("Before"):
        if center(o)[1]>-2 and not o.name.startswith(('Pose','book')):
            o.location.y+=2.45
            o.location.z-=.204
    for o in gather("After"):
        if center(o)[0]>130.4:
            o.location.y+=2.45
            o.location.z-=.204
    # Flush local depth offsets before translating each matrix into its final chamber.
    bpy.context.view_layer.update()
    for label in ['Before','After','Stillwater']:
        for o in gather(label):shift(o,OFFSET)
    # Different layer offsets avoid lining up pillars, teeth and gardens.
    for label,cut in [('Geode',105),('Minerals',109)]:
        parts=gather(label)
        for o in parts:
            x=center(o)[0]
            if o.name.startswith('Glacial horizon'):
                o.scale.x=2.1
            elif x>=cut:shift(o,OFFSET)
            elif x>=cut-81:
                for j in (1,2):
                    obj=copy(o,Matrix.Translation((81*j,0,0)))
                    if label=='Geode':
                        obj.location.z+=(-.7 if j==1 else .55) if center(o)[1]>4 else -.36*j
                    elif center(o)[2]<-2 and j==2:
                        obj.location.z+=.5
    # Gold ridges are solid in either mode, with a low lip to jump over.
    ore=next(o for o in gather('Minerals') if o.name.startswith('cr.'))
    for x in HURDLES:
        for y in (-.65,.65):
            o=copy(ore,Matrix.Identity(4))
            o.rotation_euler=(0,0,0)
            o.dimensions=(.74,1.45,.65)
            o.location=Vector((x,y,.24))-o.matrix_basis.to_3x3()@(sum(map(Vector,o.bound_box),Vector())/8)
            for slot in o.material_slots:
                slot.link='OBJECT'
                slot.material=bpy.data.materials['CC.Sun']
    bpy.context.view_layer.update()

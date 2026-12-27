"""Small props that share the Heart's cut, metalwork and enamel palette.
Run build_heart.py -- --keepsakes-only after rebaking Mountains or Chapel.
"""
from math import sin, cos, tau, atan2
from mathutils import Matrix

def build(shape):
    def lathe(profile,n=10):
        parts=[]
        for (a,r,d,_),(b,s,e,mat) in zip(profile,profile[1:]):
            pts=[(w*cos(tau*i/n),v*sin(tau*i/n),z) for z,w,v in [(a,r,d),(b,s,e)] for i in range(n)]
            faces=[(i,(i+1)%n,(i+1)%n+n,i+n) for i in range(n)]
            if r==0: faces=[(0,c,d) for a,b,c,d in faces]
            if s==0: faces=[(a,b,n) for a,b,c,d in faces]
            parts.append(shape('setting',pts,faces,mat))
        return parts

    # Stone spiral with an inset concha and a softly projecting lobe.
    ear=[]
    for side in (-1,1):
        loops=[]
        for r,depth in [(1.,0),(.91,.043),(.76,.058),(.66,.037),(.54,.02),(.41,.035),(.23,.018),(.01,.01)]:
            loop=[]
            for i in range(20):
                a=tau*i/20
                z=.19+.19*r*sin(a)
                x=.141*r*cos(a)*(.84+.24*sin(a))+.023*sin(a)
                loop.append((x,side*depth,z))
            loops.append(loop)
        for a,b,m in zip(loops,loops[1:],['Ash','Brass','Ash','Indigo','Ash','Ash','Indigo']):
            ear.append(shape('carving',a+b,[(i,(i+1)%20,20+(i+1)%20,i+20) for i in range(20)],m))
        ear.append(shape('hollow',loops[-1],[tuple(range(20))],'Indigo'))
    result={'hollow-mountains/Fragment':ear}
    # Bevelled metal cutting edge, octagonal grip with two ferrules and a strike cap.
    tool=lathe([(-.39,0,0,None),(-.389,.067,.004,'Ice'),(-.34,.062,.022,'Ash'),
                (-.30,.043,.034,'Ash'),(-.04,.039,.04,'Indigo'),(-.03,.066,.066,'Brass'),
                (.005,.066,.066,'Brass'),(.017,.057,.057,'Light'),(.23,.058,.058,'Ash'),
                (.244,.063,.063,'Brass'),(.267,.063,.063,'Brass'),(.278,.056,.056,'Indigo'),
                (.31,.056,.056,'Ash'),(.327,.068,.068,'Brass'),(.346,.068,.068,'Brass'),
                (.35,0,0,'Ash')],8)
    for obj in tool:
        obj.matrix_world=Matrix.Rotation(.38,4,'Z')@Matrix.Rotation(-1.49,4,'X')
    result['chapel/chisel']=tool
    for index in range(6):
        angle=2.9732-index*.561
        parts=lathe([(-.15,0,0,None),(-.09,.042,.035,'Brass'),(-.064,.062,.05,'Light'),
                     (-.038,.061,.05,'White'),(.057,.04,.032,'Light'),(.15,0,0,'White')],6)
        for obj in parts:
            obj.matrix_world=Matrix.Translation((.61*cos(angle),0,.61*sin(angle)))@Matrix.Rotation(atan2(cos(angle),sin(angle)),4,'Y')
        result['chapel/ray-'+str(index)]=parts
    return result

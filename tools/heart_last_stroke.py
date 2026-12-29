"""Bake the Last Stroke props into the existing Heart scene. Run at game root."""
from copy import deepcopy
from hashlib import sha256
from math import cos, pi, sin, tau
from pathlib import Path
from uuid import uuid5, NAMESPACE_URL
import json

from art_pass import Mesh
from city_lamplight import geometry, read

ROOT = Path("assets")
SCENE = ROOT / "scenes/heart-of-creation.json"
CATALOG = ROOT / "asset-catalog.json"


class Relic(Mesh):
    def __init__(self, name):
        self.doc = dict(asset=dict(version="2.0", generator="The Shader Magician"),
            scene=0, scenes=[dict(nodes=[0])], nodes=[dict(name=name,mesh=0)], meshes=[dict(name=name)])
        self.tris, self.materials = [], {}
        self.mat("Sable", (.018,.012,.044))
        self.mat("Blue steel", (.066,.087,.19))
        self.mat("Gilt", (.79,.34,.075), .15)
        self.mat("Pearl", (1,.78,.32), .7)
        self.mat("Moon", (.24,.8,1), .79)
        self.mat("Rose", (1,.076,.29), .59)
        self.mat("Azure", (.027,.27,.54), .45)
        self.mat("Ash", (.29,.29,.34))
        self.mat("Chalk", (.62,.61,.65))
        self.mat("Hide", (.094,.068,.104))

    def arc(self, mat, center, radius, width, start=0., sweep=tau, n=72):
        x,y,z=center
        def pt(i,r):
            a = start+sweep*i/n
            return (x+cos(a)*r,y+sin(a)*r,z)
        for i in range(n):
            self.face(mat,pt(i,radius),pt(i+1,radius),pt(i+1,radius-width),pt(i,radius-width))

    def ray(self, mat, a, r1, r2, z, width, y=0.):
        self.tube(mat,(r1*cos(a),y+r1*sin(a),z),(r2*cos(a),y+r2*sin(a),z),width,width*.6,6)


def glass(m):
    # The glass intersects the landing, with matching blue stones on both sides.
    for side in (-1,1):
        m.tube("Moon",(0,.055,0),(side*5.25,.055,0),.038,.018)
        for depth in (-1.43,1.43):
            x=side*2.43
            for mat,lo,hi,b,t in [("Blue steel",0,.25,.43,.31),("Gilt",.25,.33,.31,.34),
                                  ("Sable",.33,1.02,.29,.18),("Pearl",1.02,1.08,.19,.26),
                                  ("Blue steel",1.08,1.18,.26,.17)]:
                m.tube(mat,(x,lo,depth),(x,hi,depth),b,t)
            m.gem("Azure",(x,1.52,depth),(.22,.46,.22))
            m.gem("Moon",(x,1.58,depth+.035),(.09,.38,.19))
            m.arc("Gilt",(x,1.56,depth+.18),.31,.02,n=28)
        for i in range(7):
            m.tube("Moon",(side*(2.40+.06*i),.08,0),(side*(2.25+.06*i),.55+i*.105,0),.019,.004)
    for mat,r,w in [("Blue steel",2.62,.142),("Gilt",2.48,.042),("Moon",2.4,.018),("Moon",2.68,.025)]:
        m.arc(mat,(0,1.57,0),r,w,-.61,pi+1.22)
    for i in range(60):
        a=tau*i/60
        if sin(a)<-.58:
            continue
        m.ray("Pearl" if i%5==0 else "Gilt",a,2.48,2.19 if i%5==0 else 2.36,.041,.036 if i%5==0 else .018,1.57)
    for i in range(5):
        x=(i-2)*.67
        m.gem("Moon",(x,1.8+(5-i)*.36,.02),(.018,.15,.017))
    # Broken clock hands at one minute to midnight, above the twin's hat.
    for a in (1.57,1.68):
        m.ray("Pearl",a,.05,.92,.06,.04,3.04)
    m.gem("Gilt",(0,3.05,.06),(.116,.149,.1))


def iris(m):
    # Folded petals, light caught at the tip, in front of a broken brass dial.
    for i in range(8):
        a=tau*i/8
        def point(u,v,z):
            return (cos(a)*u-sin(a)*v, sin(a)*u+cos(a)*v,z)
        root=point(.145,0,.085)
        tip=point(1.,0,.014)
        ridge=point(.54,0,.226)
        for side in (-1,1):
            outer=point(.72,side*.207,.025)
            mid=point(.44,side*.164,.058)
            c="Azure" if side<0 else "Moon"
            m.face(c,root,mid,ridge)
            m.face(c,mid,outer,ridge)
            m.face("Pearl" if i%2==0 else "Gilt",ridge,outer,tip)
            m.tube("Gilt",outer,tip,.012,.02,5)
            m.tube("Gilt",mid,outer,.011,.013,5)
        m.arc("Pearl",(0,0,-.08),1.092,.024,a+.073,tau/8-.146,9)
        m.gem("Moon",point(1.086,0,-.08),(.048,.05,.045))
    m.tube("Gilt",(0,0,0),(0,0,.16),.25,.198,16)
    m.tube("Pearl",(0,0,.16),(0,0,.26),.187,.12,12)


def manacle(m):
    # Two diamond-cut jaws. The player's fracture is a rose zigzag across the joint.
    for s in (-1,1):
        m.arc("Sable",(0,0,0),.764,.237,.055+(s+1)*pi/2,pi-.11,23)
        m.arc("Blue steel",(0,0,.045),.731,.131,.08+(s+1)*pi/2,pi-.16,22)
        m.arc("Rose",(0,0,.055),.578,.019,.088+(s+1)*pi/2,pi-.176,22)
        for i in range(3):
            x=s*(.88+i*.405)
            m.arc("Sable",(x,0,0),.287,.102,n=10)
            m.arc("Blue steel",(x,0,.015),.278,.03,n=10)
            m.gem("Rose",(x,.209,.06),(.056,.13,.053))
        for a in (.34,.76,1.19):
            for j in (-1,1):
                m.ray("Blue steel",a*j+(s+1)*pi/2,.73,.92,.055,.11)
    m.tube("Sable",(-.77,0,.158),(.77,0,.158),.165,.165,8)
    line=[(-.14,.38),(.095,.115),(-.086,.035),(.152,-.42)]
    for a,b in zip(line,line[1:]):
        m.tube("Rose",(*a,.342),(*b,.342),.046,.03)
    for x in (-.62,.62):
        m.gem("Gilt",(x,0,.34),(.067,.083,.052))


def veil(m):
    # Split obsidian film. Leave the tips of the flower visible around it.
    for i in range(12):
        a=i*tau/12
        def p(a,r,z):
            return (cos(a)*r,sin(a)*r,z)
        m.face("Sable" if i%2==0 else "Blue steel",(0,0,.08),p(a,.82,.02),p(a+tau/12,.82,.02))
        m.ray("Sable",a,.67,.98,.038,.076)
    m.arc("Rose",(0,0,.075),.71,.021)
    line=[(-.28,.81),(.02,.34),(-.087,.115),(.076,.04),(-.046,-.17),(.23,-.78)]
    for a,b in zip(line,line[1:]):
        m.tube("Rose",(*a,.116),(*b,.116),.024,.034)


def hand(m):
    # Back of the left hand from the first-person lens. Local Y points into the fingers.
    for mat,y,hi,a,b,z in [("Sable",-.76,-.21,.122,.093,.036),("Blue steel",-.21,-.105,.111,.104,.015),
                             ("Gilt",-.12,-.105,.109,.107,.015),("Hide",-.106,-.075,.103,.085,.015),
                             ("Ash",-.079,-.047,.062,.054,0)]:
        m.tube(mat,(0,y,z),(0,hi,z),a,b,12)
    m.gem("Moon",(0,-.165,.125),(.024,.035,.013))
    # Flatten the wrist into the metacarpals and stagger knuckles across the palm.
    def section(center,w,d,angle=0.):
        x,y,z=center
        return [(x+w*cos(a)*cos(angle),y-w*cos(a)*sin(angle),z+d*sin(a)) for a in (i*tau/14 for i in range(14))]
    def skin(rows):
        for a,b in zip(rows,rows[1:]):
            for j in range(len(a)):
                m.face("Ash",a[j-1],b[j-1],b[j],a[j])
        m.face("Ash",*rows[-1])
    skin([section((x,y,z),w,d) for x,y,z,w,d in [
        (0,-.078,0,.057,.051),(-.004,-.020,0,.053,.037),
        (.004,.021,0,.065,.036),(.004,.057,-.003,.076,.035),
        (.001,.095,-.006,.079,.033), (0,.116,-.007,.074,.028),(0,.129,-.008,.061,.016)]])
    for i,(x,h,lean) in enumerate([(-.057,.102,-.031),(-.021,.134,-.012),(.018,.144,.004),(.055,.129,.023)]):
        r=[.017,.019,.020,.019][i]
        base=.095 if i==0 else .109
        def joint(t):
            return (x+lean*t,base+h*t,-.006+.007*t-.049*t*t)
        skin([section(joint(t),r*size,r*size*.92,lean*5) for t,size in
              [(0,1.23),(.15,1.03),(.36,.89),(.46,.99),(.55,.89),(.69,.83),
               (.76,.88),(.9,.76),(.966,.57),(1,.15)]])
        a,b,c=joint(.826)
        m.gem("Chalk",(a,b,c+r*.76),(r*.62,.013,.005),10)
    skin([section((x,y,z),r,r*.86,a) for x,y,z,r,a in [
        (.023,.008,-.006,.028,.78),(.062,.037,-.015,.034,.92),
        (.081,.057,-.02,.026,.81),(.105,.078,-.022,.021,.69),
        (.119,.097,-.027,.021,.5),(.128,.119,-.035,.017,.29),(.133,.131,-.043,.006,.23)]])
    # A broken gold arc now follows the hand through the glass.
    m.arc("Gilt",(0,.056,.032),.035,.004,.2,pi*1.24,26)
    m.gem("Moon",(.002,.056,.036),(.009,.012,.003))


def save(path,doc):
    path.write_bytes((json.dumps(doc,ensure_ascii=False,indent=2)+"\n").encode())


def bake():
    scene=json.loads(SCENE.read_bytes())
    cat=json.loads(CATALOG.read_bytes())
    base=next(e for e in scene['entities'] if e['key']=='heart-clamp')
    for name,build in [('silver-glass',glass),('iris',iris),('manacle',manacle),('veil',veil),('reach-hand',hand)]:
        obj=Relic(name)
        build(obj)
        raw,count,signature,triangles=obj.encode()
        key='heart-'+name
        path='models/heart/'+name+'.glb'
        asset=next((a for a in cat['assets'] if a['path']==path),None)
        if asset is None:
            uid=str(uuid5(NAMESPACE_URL,'magician/heart/'+name))
            mesh=str(uuid5(NAMESPACE_URL,'magician/heart/'+name+'#0'))
            asset=dict(id=uid,path=path,kind='model',revision=0,fingerprint='',bytes=0,
                meshes=[dict(name=name,index=0,primitives=count,identity=dict(id=mesh,geometry_sha256=signature))])
            cat['assets'].append(asset)
        if not any(e['key']==key for e in scene['entities']):
            uid=asset['id']
            mesh=asset['meshes'][0]['identity']['id']
            item=deepcopy(base)
            item.update(key=key,name='Last stroke / '+name)
            item['components'][0]['data'].update(model_path=path,asset_id=uid,mesh_id=mesh)
            scene['entities'].append(item)
            scene['organization']['root_membership'][key]=scene['organization']['root_membership'][base['key']]
        if asset['fingerprint']!=sha256(raw).hexdigest():
            asset.update(fingerprint=sha256(raw).hexdigest(),revision=asset['revision']+1,bytes=len(raw))
            asset['meshes'][0]['identity']['geometry_sha256']=signature
            asset['meshes'][0]['primitives']=count
        # The catalog can already be tracked on a machine without the local bakes.
        target=ROOT/path
        if not target.is_file() or target.read_bytes()!=raw:
            target.parent.mkdir(parents=True,exist_ok=True)
            target.write_bytes(raw)
        print(name,triangles)
    save(CATALOG,cat)
    save(SCENE,scene)


if __name__=='__main__':
    bake()

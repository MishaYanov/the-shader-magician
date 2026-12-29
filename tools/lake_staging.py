"""Rearticulate the Blender lake bake without changing asset or mesh IDs.

Run after build_lake.py, before the project's catalog refresh. Keep original
texture bytes, vertex normals and UV seams when splitting moving parts.
"""
import json
import struct
from math import sin, cos, pi
from pathlib import Path
from art_pass import Mesh, unit, cross, sub


def clasp(m, center, radius, width, material):
    x, y, z = center
    def point(t):
        return (x + radius*cos(t), y + radius*sin(t), z)
    for j in range(16):
        a = (.12 + 1.76*j/16)*pi
        m.tube(material, point(a), point(a+1.76*pi/16), width, width, 6)


def hand(m):
    cuff = m.mat('Silk cuff', (.018,.18,.24))
    skin = m.mat('Offering glove', (.39,.68,.74))
    trim = m.mat('Bronze clasp', (.93,.49,.12))
    paper = m.mat('Moon vellum', (.84,.65,.36))
    ink = m.mat('Midnight ink', (.013,.042,.084))
    # Local wrist at (0,0,0). Thumb splays to the right of four cupped fingers.
    m.tube(cuff,(0,-.15,.10),(0,.045,-.04),.14,.115,12)
    m.tube(trim,(0,.016,-.019),(0,.048,-.041),.124,.125,12)
    m.tube(skin,(0,.045,-.04),(0,.21,-.13),.082,.107,12)
    for i,h in enumerate((.32,.407,.43,.38)):
        a = (i-1.5)*.052
        b = (a*1.33,h-.063,-.163)
        m.tube(skin,(a,.18,-.13),b,.035,.027)
        m.tube(skin,b,(a*1.31,h,-.198),.027,.015)
    m.tube(skin,(.061,.108,-.085),(.163,.213,-.18),.046,.038)
    m.tube(skin,(.163,.213,-.18),(.147,.27,-.228),.038,.019)
    clasp(m,(0,.255,-.236),.096,.012,trim)
    # Dark engraving on BOTH faces. Leave a thin gutter between the two inks.
    for k in (-1,1):
        z = k*.004
        m.face(paper,(-.193,-.257,z),(.176,-.257,z),(.195,-.229,z),(.195,.233,z),
               (.161,.265,z),(-.174,.265,z),(-.193,.24,z))
        def rule(a,b,r=.005):
            m.tube(ink,(*a,z*2),(*b,z*2),r,r,6)
        for side in [-1,1]:
            rule((side*.171,-.23),(side*.171,.23))
            rule((-.17,side*.228),(.169,side*.228))
            for i in range(3):
                w=(.119,.076,.103)[i]
                y=side*(.141+.025*i)
                rule((-w,y),(w,y))
        clasp(m,(0,0,z*2),.104,.009,ink)
        rule((0,-.084),(0,.057),.009)
        rule((-.041,.026),(0,.075),.009)
        rule((0,.075),(.041,.026),.009)


def bake(name):
    path = Path('assets/models/lake') / (name+'.glb')
    raw = path.read_bytes()
    size, = struct.unpack_from('<I',raw,12)
    g = json.loads(raw[20:20+size])
    if g['asset'].get('generator') == 'Mirror Lake articulated':
        return
    g['asset']['generator'] = 'Mirror Lake articulated'
    blob = raw[28+size:]
    buf = bytearray()
    views,access,parts = [],[],[]
    def read(i,fmt):
        a=g['accessors'][i]
        v=g['bufferViews'][a['bufferView']]
        o=v['byteOffset']
        return list(struct.iter_unpack('<'+fmt,blob[o:o+v['byteLength']]))
    def emit(data,target=None):
        v=dict(buffer=0,byteOffset=len(buf),byteLength=len(data))
        if target: v['target']=target
        views.append(v)
        buf.extend(data)
        buf.extend(bytes(-len(buf)%4))
        return len(views)-1
    def array(rows,fmt):
        data=b''.join(struct.pack('<'+fmt,*r) for r in rows)
        index=fmt=='I'
        a=dict(bufferView=emit(data,34963 if index else 34962),count=len(rows),
               componentType=5125 if index else 5126,type='SCALAR' if index else 'VEC'+fmt[0])
        if fmt=='3f':
            a.update(min=list(map(min,zip(*rows))),max=list(map(max,zip(*rows))))
        access.append(a)
        return len(access)-1
    def part(mat,p,n,uv,ids):
        if not ids: return
        remap={}
        ix=[(remap.setdefault(i,len(remap)),) for i in ids]
        attrs=dict(POSITION=array([p[i] for i in remap],'3f'),
                   NORMAL=array([n[i] for i in remap],'3f'),
                   TEXCOORD_0=array([uv[i] for i in remap],'2f'))
        parts.append(dict(material=mat,attributes=attrs,indices=array(ix,'I')))
    for i,prim in enumerate(g['meshes'][0]['primitives']):
        a=prim['attributes']
        p=read(a['POSITION'],'3f')
        n=read(a['NORMAL'],'3f')
        uv=read(a['TEXCOORD_0'],'2f')
        ids=[k for k, in read(prim['indices'],'I')]
        def split(key,count):
            groups=[[] for _ in range(count)]
            for j in range(0,len(ids),3):
                tri=ids[j:j+3]
                groups[key(tri)].extend(tri)
            return groups
        if name.startswith('span'):
            count=3 if name.endswith('3') else 5
            width=len(p)//count
            assert width*count==len(p)
            # Vary the submerged plinth height without tilting the walkable cap.
            def stone(k,x,y,z):
                dip=.26*max(0,1-abs(x)/1.15)
                if i==1:
                    y-=.036*(1+sin(1.7*k+int(name[-1])))
                return (x,y-dip,z)
            p=[stone(j//width,*pt) for j,pt in enumerate(p)]
            for group in split(lambda tri:tri[0]//width,count):
                assert min(group)//width==max(group)//width
                part(i,p,n,uv,group)
            continue
        if name=='mage':
            if i>=48: continue
            # Retire the original closed fist and book. The articulated glove
            # overlaps the end of the robe at the original left wrist.
            ids=split(lambda tri:int(all(x<-.218 and .73<y<1.28 and z<-.25
                                         for x,y,z in (p[t] for t in tri))),2)[0]
        if name=='echo':
            # Classify whole disconnected patches by shared XYZ boundaries.
            group={}; owner={}
            for j in range(0,len(ids),3):
                pts={tuple(round(v,4) for v in p[k]) for k in ids[j:j+3]}
                for k in {owner[a] for a in pts if a in owner}: pts.update(group.pop(k))
                group[j]=pts
                for v in pts: owner[v]=j
            sleeve={k for k,pts in group.items() if min(y for _,y,_ in pts)<-.9 or min(z for _,_,z in pts)<-.35}
            for chunk in split(lambda tri:int(owner[tuple(round(v,4) for v in p[tri[0]])] in sleeve),2):
                part(i,p,n,uv,chunk)
            continue
        if name=='shore' and i in (4,5,10,11):
            p=[(x,y-(.15 if i>=10 and x>-1 else .26*max(0,1-abs(x)/1.15) if i<10 else 0),z) for x,y,z in p]
        if name=='island' and i in (6,7):
            p=[(x+1.36,y,z+.63) if x<11 else (x,y,z) for x,y,z in p]
        part(i,p,n,uv,ids)
    if name in ('mage','shore'):
        m=Mesh.__new__(Mesh)
        m.materials={}; m.tris=[]
        if name=='mage':
            hand(m)
        else:
            brass=m.mat('Empty pier clasp',(.86,.42,.095),.32)
            clasp(m,(-.055,.434,.46),.124,.016,brass)
            m.tube(brass,(-.055,.226,.46),(-.055,.348,.46),.046,.03)
        for mat,desc in m.materials.items():
            p=[]; n=[]
            for key,a,b,c in m.tris:
                if key==mat:
                    n.extend([unit(cross(sub(b,a),sub(c,a)))]*3)
                    p.extend((a,b,c))
            part(len(g['materials']),p,n,[(0.,0.)]*len(p),list(range(len(p))))
            g['materials'].append(desc)
    for image in g.get('images',[]):
        old=g['bufferViews'][image['bufferView']]
        o=old['byteOffset']
        image['bufferView']=emit(blob[o:o+old['byteLength']])
    g.update(bufferViews=views,accessors=access,buffers=[dict(byteLength=len(buf))])
    g['meshes'][0]['primitives']=parts
    data=json.dumps(g,separators=(',',':')).encode()
    data+=b' '*(-len(data)%4)
    print(name,len(parts),[p['material'] for p in parts])
    path.write_bytes(struct.pack('<4sIII4s',b'glTF',2,28+len(data)+len(buf),len(data),b'JSON')+data
                     +struct.pack('<I4s',len(buf),b'BIN\0')+buf)


if __name__=='__main__':
    for asset in ('mage','echo','span-1','span-2','span-3','shore','island'):
        bake(asset)

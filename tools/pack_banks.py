"""Batch licensed plants at authored roots. Pillow is only needed at bake time."""
from collections import defaultdict
from functools import cache
from io import BytesIO
from math import hypot

from PIL import Image

from art_pass import cross, sub, unit
from mountain_botany import AlpineBank, SOURCES, read_pack, supplied
from texture_ground import TILES

PACK = {
    **SOURCES,
    "pink": ("nature/flowers/wildwood/SM_Flowers_Pink_01.glb", (1.,1.,1.)),
    "clover": ("nature/flowers/wildwood/SM_Clovers_02.glb", (.76,.91,.81)),
    "lilies": ("terrain/water/wildlands/SM_Water_Lielies_3.glb", (.68,.87,.77)),
    "ivy": ("nature/ground-cover/stylized-nature/SM_Single_ivy_stem.glb", (.22,.51,.31)),
    "cap": ("nature/mushrooms/wildwood/SM_Mushroom_Yellow_01.glb", (.32,.85,1.)),
    "boulder": ("terrain/rocks-and-ground/wildwood/SM_Boulder_05.glb", (.42,.58,.84)),
    "urn": ("props/kitchen-and-food/stylized-village/SM_Pot1.glb", (.91,.74,.52)),
}
LEAVES = "textures/nature/trees/wildlands/T_Grass_leaves_OcclusionRoughness_SSS__1_.png"
GRASS = "textures/nature/ground-cover/wildwood/T_Grass_Mask_RSO.png"


def png(im):
    data = BytesIO()
    im.save(data, format="PNG", compress_level=9)
    return data.getvalue()


def masked(raw, path, channel, size):
    rgb = Image.open(BytesIO(raw)).convert("RGB").resize((size, size), Image.Resampling.LANCZOS)
    coverage = Image.open(BytesIO(supplied(path))).getchannel(channel)
    # Wildlands uses a high white relief for the two leaves sampled by this mesh.
    if path == LEAVES:
        coverage = coverage.point(lambda v: 255 if v >= 205 else 0)
    rgb.putalpha(coverage.resize(rgb.size, Image.Resampling.LANCZOS))
    return png(rgb)


def lily_texture(image):
    return masked(image, LEAVES, "R", 256)


@cache
def compact(raw, size):
    im = Image.open(BytesIO(raw))
    im.thumbnail((size,size), Image.Resampling.LANCZOS)
    return png(im)


@cache
def sample(key):
    v, indices, image, label, material, mask, tint = read_pack(key, *PACK[key])
    return v, indices, compact(image, 256 if mask else 128), label, material, mask, tint


class Bed(AlpineBank):
    def __init__(self, name):
        self.name = name
        self.plants = []
        self.edges = defaultdict(list)

    def sample(self, key):
        if key not in self.edges:
            return sample(key)
        # Retain the contours fitted to the terrain. Use world-space UVs so
        # streamed sections and successive Chroma rings have the same phase.
        turf = key == "turf"
        path, span, _ = TILES["grass" if turf else "dirt"]
        image = compact(supplied("textures/" + path), 128)
        tint = (.47,.56,.37) if turf else (.58,.46,.34)
        vertices = []
        for a,b,c in self.edges[key]:
            n = unit(cross(sub(b,a),sub(c,a)))
            if n[1] < 0:
                n, b, c = tuple(-v for v in n), c, b
            vertices.extend((p,n,(p[0]/span,p[2]/span)) for p in (a,b,c))
        return vertices, range(len(vertices)), image, path, key, False, tint


class Plots:
    def __init__(self, name):
        self.name = name
        self.beds = {}

    def bed(self, x, z):
        # Classify complete plants, never individual triangles. A flower
        # spanning two rings must not change colour one petal at a time.
        if self.name == "colorless-valley":
            tag = next(t for t in (5,9,14,20,27,34,39) if min(39,hypot(x,z)) <= t)
        elif self.name == "crystal-caverns":
            tag = max(0,int(x//54))
        elif self.name == "heart-of-creation":
            tag = int(x>100)
        elif self.name in ("forgotten-forest","chapel-of-light"):
            tag = int((z+60)//30)
        else:
            tag = 0
        if tag not in self.beds:
            self.beds[tag] = Bed(f"{self.name}-{tag}")
        return self.beds[tag]

    def put(self, key, x, y, z, size, yaw):
        self.bed(x,z).plants.append((key,x,y,z,size,yaw))

    def face(self, key, *pts):
        for i in range(1,len(pts)-1):
            tri = pts[0],pts[i],pts[i+1]
            x,_,z = (sum(c)/3 for c in zip(*tri))
            self.bed(x,z).edges[key].append(tri)

    def batches(self):
        for tag, bed in sorted(self.beds.items()):
            for key in bed.edges:
                bed.plants.append((key,0.,0.,0.,1.,0.))
            yield bed, tag

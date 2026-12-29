"""Fit the village pack lanterns to the Hollow Mountains summit after masonry.

The summit shares a mesh with the gate. Keep its glyph, roof trim, material
slots, mesh identity and all gameplay anchors intact. Return bytes only.
"""
from functools import cache
from math import cos, radians, sin
from pathlib import Path

from keeper_import import require
from landscape_meadow import _rows
from mountain_fixtures import place, prop_atlas, supplied
from mountain_masonry import streams, texture
from mountain_restoration import decode, encode

SUMMIT = "Ridge04_11_8"
SOURCE = "props/lighting/stylized-village/SM_Stylized_Lamp_A.glb"
ORIGIN = (27., 0., -27.)
STAMP = "summitLanterns"

# The first four bases use the collision centres in mountains::clear. The
# first tread ends on uneven rock, lower to the right. Sink each foot into
# that shoulder and align the light line above it. The last pair stood
# inside the gate pillars. Pull just those two onto the flat landing.
POSTS = (
    ((25.79, 13.30, -26.76), 1.00, 18),
    ((30.67, 12.54, -26.76), 1.26, -18),
    ((25.96, 14.00, -28.98), 1.00, 27),
    ((30.84, 14.00, -28.98), 1.00, -27),
    ((25.96, 14.00, -30.72), 1.00, 42),
    ((30.84, 14.00, -30.72), 1.00, -42),
)


@cache
def _panels():
    """Identify whole glass triangles, leaving the bars on the source atlas."""
    source = supplied(SOURCE)[0]
    panes, housing = set(), set()
    for j in range(0, len(source), 3):
        tri = [p for p, _, _ in source[j:j+3]]
        if all(z > .6 and y < 2.5 for _, y, z in tri):
            housing.add(j)
            if all(2.040 < y < 2.345 for _, y, _ in tri):
                panes.add(j)
    require((len(source), len(panes), len(housing)) == (1521, 8, 136),
            "the supplied village lamp changed, review its glass and roof")
    return panes, housing


def _lamp(wood, light, anchor, scale, yaw, crown=False):
    # Model origin is between the pole and the chain. For the two tower
    # caps seat just the closed lantern housing on the existing stone tops.
    pivot = .831 if crown else -.818
    a = radians(yaw)
    x, y, z = anchor
    at = (x - sin(a)*pivot*scale[2], y - (1.999*scale[1] if crown else 0.),
          z - cos(a)*pivot*scale[2])
    rows = list(place(SOURCE, ORIGIN, at, scale, yaw=yaw))
    panes, housing = _panels()
    for j in range(0, len(rows), 3):
        if crown and j not in housing:
            continue
        (light if j in panes else wood).extend(rows[j:j+3])


def summit_lights(path, raw):
    """Apply after mountain_masonry.repair and before computing the catalog digest."""
    if Path(path).stem != SUMMIT:
        return raw
    doc, views = decode(raw)
    extras = doc["asset"].setdefault("extras", {})
    if extras.get(STAMP) == 1:
        return raw
    parts = doc["meshes"][0]["primitives"]

    def original(slot, count):
        part = parts[slot]
        indices = list(_rows(doc, views, part["indices"]))
        require(len(indices) == count and all(i == k for i, (k,) in enumerate(indices)),
                f"unexpected summit primitive {slot}")
        return list(zip(*(_rows(doc, views, part["attributes"][key])
                          for key in ("POSITION", "NORMAL", "TEXCOORD_0")), strict=True))

    light = [v for v in original(6, 5616) if abs(v[0][0] - 1.4) < 1.1]
    original(7, 3960)
    trim = [v for v in original(8, 672) if v[0][1] > 18.]
    require((len(light), len(trim)) == (336, 168), "gate glyph or roof trim changed")
    wood = []
    for at, height, yaw in POSTS:
        _lamp(wood, light, at, (.95, height, .84), yaw)
    for x in (23.95, 32.85):
        _lamp(wood, light, (x, 21.91, -32.36), (3.45,)*3, 0., crown=True)
    # The existing warm emissive gate material lights only the panes. Keep
    # the textured chain, ironwork and shaft dark against the blue mist.
    atlas = texture(doc, views, supplied(SOURCE)[1], prop_atlas(SOURCE))
    doc["materials"][parts[7]["material"]]["pbrMetallicRoughness"] = dict(
        baseColorTexture=atlas, baseColorFactor=[1., 1., 1., 1.],
        metallicFactor=0., roughnessFactor=.82)
    streams(doc, views, parts[6], light)
    streams(doc, views, parts[7], wood, indexed=True)
    streams(doc, views, parts[8], trim)
    extras[STAMP] = 1
    extras["summitLampSource"] = "library/" + SOURCE
    return encode(doc, views)

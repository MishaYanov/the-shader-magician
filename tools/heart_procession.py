"""Seven witnesses to the climb. Static, catalog-backed scenery only."""

from math import cos, sin


# World-space centres of the capstones, in travel order. The corresponding
# forecourts alternate outside the gilded handrails, facing down the stair.
ANCHORS = (
    (-8.9, 3.70, -10.),
    (8.8, 5.65, -18.),
    (-9.3, 8.05, -26.),
    (8.7, 9.95, -34.),
    (-9.5, 11.64, -42.),
    (8.9, 14.02, -50.),
    (-10.4, 15.36, -58.),
)


def dress(scene, catalog):
    """Place the memories along the first-person route, before the mirror."""
    membership = scene["organization"]["root_membership"]
    occupied = {e["key"] for e in scene["entities"]}

    def court(index, title, width, depth):
        x, y, z = ANCHORS[index]
        yaw = .51 if x < 0 else -.51
        c, s = cos(yaw), sin(yaw)

        def place(suffix, model, scale, right=0., up=0., front=0., turn=0.):
            key = "heart-procession-" + title + "-" + suffix
            if key in occupied:
                raise ValueError(f"Duplicate landmark {key}")
            occupied.add(key)
            path = "models/" + model + ".glb"
            a = catalog[path]
            mesh = a["meshes"][0]
            renderer = dict(kind="mesh_renderer", model_path=path, asset_id=a["id"],
                            mesh_index=mesh["index"], mesh_id=mesh["identity"]["id"])
            component = dict(id="mesh", schema_version=1, enabled=True, data=renderer)
            position = [x + c*right + s*front, y + up, z - s*right + c*front]
            size = list(scale) if isinstance(scale, tuple) else [scale]*3
            transform = dict(position=position, rotation=[0., yaw+turn, 0.], scale=size)
            name = (title+" / "+suffix).replace("-", " ").title()
            scene["entities"].append(dict(key=key, name=name, transform=transform,
                                          components=[component]))
            membership[key] = "world"
            return scene["entities"][-1]

        # The broad stepped slab covers the irregular quarry stone crown.
        # Its pale walking surface is at local y=.175, underside at -.17.
        place("pier", "hollow-mountains/Column0",
              (width*.455, 1., depth*.424), up=-.80)
        place("cap", "heart/bridge", (width/1.685, 2.51, depth/1.15), up=-.43925)
        return place

    # The Keeper faces the foot of the stair, painted crown still intact.
    valley = court(0, "valley", 1.84, 1.67)
    # The Valley keeps painted details separate for the Chroma reveal.
    # At the Heart the whole memory is already restored.
    keeper = valley("keeper", "stillwind/Keeper", 1.11, up=2.54)
    enamel = valley("enamel", "stillwind/Hints", 1.)
    del membership[enamel["key"]]
    enamel["parent"] = keeper["key"]
    enamel["transform"].update(position=[0., .8731505870819092, -.013204991817474365],
                               rotation=[0., 0., 0.])

    # Carry the solved carving with the tree. Preserve the same local
    # thickness and clearance as the oak at the far end of the finale.
    forest = court(1, "forest", 1.79, 1.65)
    oak = .755
    forest("oak", "forgotten-forest/OldOak", oak)
    forest("crown", "forestwalk/WoodSMTree06001", (.303, .365, .303), turn=.46)
    for i in range(3):
        forest("branch-"+str(i+1), f"forgotten-forest/Bough{i+1}", oak,
               up=(1.02+.5*i)*oak, front=2.095*oak)

    # Terra's carved heart nests between two extra stepped quarry shafts.
    mountain = court(2, "mountains", 1.44, 1.39)
    mountain("low", "hollow-mountains/Column1", (.414, 1., .496), -2.02, -.76, -.13)
    mountain("high", "hollow-mountains/Column2", (.39, 1., .48), 1.99, .75, -.23)
    mountain("heart", "hollow-mountains/Heart", 2.04, up=1.93)

    # Crown a real chapel rod with the sun dial. The side crystals make a
    # triptych and keep the thin brass silhouette legible against the sky.
    chapel = court(3, "chapel", 1.83, 1.29)
    chapel("staff", "chapel/rod-0", (1.46, 1.53, 1.46), up=3.14, front=-.42)
    chapel("sun", "chapel/seal", 1.89, up=2.62, front=.10)
    for i, x in enumerate((-1.42, 1.42)):
        chapel("spire-"+str(i+1), "chapel/rod-1", (.69, .896, .69), x, 1.82, -.55)

    # The gemcutter's Velora stone retains its gold rays. Smaller prismatic
    # points share the stone ledge and sit behind the luminous girdle.
    cavern = court(4, "caverns", 2.06, 1.65)
    cavern("velora", "caverns/stone", (2.97, 3.61, 3.17), -.25, 1.82, .35)
    cavern("west-crystal", "heart/prism", (.68, 1.10, .83), -1.49, 1.51, -.88)
    cavern("east-crystal", "heart/prism", (.61, .76, .74), 1.37, 1., -.74)

    # A low belfry. Both stone posts support a brass lintel, with the bell
    # attached at its crown and the blue reflection ring behind the chime.
    lake = court(5, "lake", 1.84, 1.42)
    for i, x in enumerate((-1.54, 1.54)):
        lake("jamb-"+str(i+1), "hollow-mountains/Column0", (.159, .16, .24),
             x, 3.40, -.08)
    lake("lintel", "heart/bridge", (1.19, 1.33, .59), up=3.596)
    lake("bell", "lake/bell", 2.63, up=2.133)

    # The original City clock is authored in street coordinates. Recenter
    # its masonry footprint on the plinth, keeping midnight facing the run.
    city = court(6, "city", 2.43, 2.24)
    city("clock", "city/district-10", .674, up=-.025, front=11.60*.674)

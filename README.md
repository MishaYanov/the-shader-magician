# The Shader Magician

A short, low-poly first-person puzzle adventure. A magician wakes in a world drained of color, with his Grimoire scrambled. Find the missing shaders, use them as spells, and restore the world one region at a time.

![First-person art study of the magician's staff and floating Grimoire](authoring/magician/v2.5/fps/Reference-flat.jpg)

## Current build - v2.5.0 · Wayfarer

The Windows campaign now spans eight regions, two endings and a playable epilogue.

| Chapter | Shader | Playable mechanics |
| --- | --- | --- |
| Colorless Valley | Chroma | Sample pigments, paint seals, restore the village and encounter the corrupted deer. |
| Forgotten Forest | Textura | Compare markings with the Grimoire, navigate three forks and rebuild the ancient carving. |
| Hollow Mountains | Terra | Raise and lower stone platforms, choose a mountain route and solve the bridge. |
| Chapel of Light | Lumina | Connect the light rods, heal and revive fallen animals. |
| Crystal Caverns | Velora | Hover across crystals during a side-scrolling chase. |
| Mirror Lake | Specula | Reflect attacks and ring the bells. |
| Eternal City | Ignis | Dodge the bull and ignite the foundry in a top-down encounter. |
| Heart of Creation | Aeternum | Climb the stairs and synchronize two parallel runners. |

Wayfarer revises animal encounters, replaces scenery across the campaign and adds a soundtrack and chapter-specific sound effects. Each restored region changes the world. The fate of the animals affects the ending.

### Play the game

[Download the Windows x64 ZIP](https://github.com/MishaYanov/the-shader-magician/releases/download/v2.5.0/The-Shader-Magician-2.5.0-Windows-x64.zip) | [Release notes and checksum](https://github.com/MishaYanov/the-shader-magician/releases/tag/v2.5.0)

Wayfarer uses a separate save slot from v0.2.0. It shares progress with the local Wayfarer playtest.

Extract the ZIP, keep its files together and run `game.exe`. The packaged game requires Windows x64 and a graphics driver supporting Vulkan 1.3. The source checkout and engine editor are used for development.

## Controls

| Key | Action |
| --- | --- |
| W A S D / mouse | Move / look and aim |
| Space / C / Shift | Jump / crouch / sprint |
| Left / right mouse button | Attack / defend |
| F | Interact |
| Q / A and D | Open or close the Grimoire / turn pages |
| E | Skip an introduction or switch attack spells in Hollow Mountains |
| A / D at an unfinished Terra crossing | Select the previous / next group of three stones |
| Left / right click with Terra at the bank | Raise / lower the selected group one step |
| 1 / 2 | Health / mana potion |
| W / S in the final duel | Upper magician's spells |
| Left / right mouse button in the final duel | Lower magician's spells |
| Space / C in the final duel | Jump / slide with the lower magician |
| Esc | Pause menu |

## Engine and development

Built with [Game Engine](https://github.com/MishaYanov/GameEngine), the companion game engine project. It provides the Windows Editor, scene compiler, reusable Rust runtime and Vulkan renderer.

The game owns its campaign scripts, native host, art and sound integration. To open the authoring project, load `project.json` in a compatible engine Editor. To build a standalone copy, use the game-specific packager and follow the [build and export instructions](implementation/build-and-export.md).

The public checkout contains source code, scene data and original authoring work. A complete source build additionally requires the locally provisioned third-party models and sound files described in the [asset licenses and credits](licenses/README.md).

## Project documentation

- [Game design and scope](.design/README.md) — mechanics, regions and the 1.0 design baseline. Contains story and puzzle spoilers.
- [Implementation guide](implementation/README.md) — architecture, data contracts, coordination and verification.
- [Milestone progress](implementation/progress/README.md) — current chapter status and playtest evidence.
- [Asset licenses and credits](licenses/README.md) — source packs, sound credits and distribution status.

This is a work in progress.

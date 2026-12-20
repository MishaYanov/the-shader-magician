# The Shader Magician · Asset licenses and credits

The project uses original game code and art together with third-party model and audio libraries. This page documents the sources identified so far and the status of their permissions. It does not grant a license to reuse any third-party content.

No project-wide source-code license has been declared in this repository. The companion [Game Engine repository](https://github.com/MishaYanov/GameEngine) is maintained separately. Refer to that repository for its licensing status.

## 3D art libraries

The five supplied packs match the Hivemind listings by product ID. The local Unreal downloads contained no separate license document or purchase record. The applicable agreement and license tier for each acquisition remain unverified.

| Pack | Publisher and source |
| --- | --- |
| Stylized Nature | [Hivemind on Fab](https://www.fab.com/listings/cea534a5-0440-426c-a372-d86c474276d2) |
| Stylized Village | [Hivemind on Fab](https://www.fab.com/listings/587858fc-892c-4594-a5e0-3d243b00531d) |
| Ultimate Animal Bundle | [Hivemind on Fab](https://www.fab.com/listings/5c4ba704-9daa-45ec-98ae-3c5648ab1365) |
| Wildlands: Stylized Nature | [Hivemind on Fab](https://www.fab.com/listings/8882a0b9-1520-4c11-90ad-a2260ba81405) |
| Wildwood: Stylized Forest | [Hivemind on Fab](https://www.fab.com/listings/f75e47f5-2efb-42d3-8e35-b520649d15bb) |

Reference sources for the actual acquisitions are the [Fab EULA](https://www.fab.com/eula), [Fab acquisition guidance](https://dev.epicgames.com/documentation/fab/purchasing-and-downloading-assets-in-fab), and the [Epic Content License Agreement](https://www.unrealengine.com/en-US/eula/content) for older Marketplace acquisitions. The local reference copy of the Fab agreement was dated 1 October 2024 and retrieved on 17 December 2026. These references are not a substitute for the applicable purchase records.

## Sound effects and music

| Source | In-game use and credit |
| --- | --- |
| User-supplied `footsteps_*.wav` files | Walking, running, crouching and landing. Source and license information are pending identification. |
| User-supplied `staff_*.wav` files | Staff contact with the ground. Source and license information are pending identification. |
| `AmbAtmosMagicHarpFan EH1040.wav` | Previously evaluated exploration ambience. Embedded metadata credits Eilam Hoffman and Hollywood Edge. Removed from the playable v0.0.1 package after review. The original remains local. |

The local audio library also contains the candidate tracks *Heaven Nirvana Peaceful* and *Afterlife Drone 01*, credited in the embedded metadata to Serafine Drone Sound Effects and Sound Ideas. They remain local candidates for future music selection.

See the [audio source design notes](../.design/structure/sfx-sources.md) for planned cues and researched alternatives, and the [preparation script](../tools/prepare_movement_audio.py) for the runtime conversion.

## Asset storage and distribution

The original third-party library, audio masters, private runtime derivatives and detailed acquisition records remain in the local project. The asset catalog identifies required files by stable IDs and fingerprints. The public source checkout needs these privately provisioned assets to reproduce the campaign.

The v0.0.1 ZIP is attached to an unpublished GitHub draft release for project maintainers. Public distribution of the ZIP and loose asset files remains pending review of the applicable asset licenses and packaging permissions.

The local records include the individual pack notes in `licenses/`, the archived Fab agreement, `licenses/audio-intake.md` with checksums, and `assets/library/index.csv`. Those records and the original library are maintained separately from the public repository.

# The Shader Magician Â· Asset licenses and credits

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
| [AudioHero](https://www.audiohero.com/) · `footsteps_*.wav` | Walking, running, crouching and landing. |
| [AudioHero](https://www.audiohero.com/) · `staff_*.wav` | Staff contact with the ground. |
| `AmbAtmosMagicHarpFan EH1040.wav` | Previously evaluated exploration ambience. Embedded metadata credits Eilam Hoffman and Hollywood Edge. Removed from the playable v0.0.1 package after review. The original remains local. |

[AudioHero’s End User License Agreement](https://www.audiohero.com/end-user-license-agreement) covers sound effects synchronized with computer games. It requires an active subscription when synchronizing sounds and restricts separate distribution of unsynchronized audio. The game download grants no permission to extract and reuse these clips. The supplied agreement is archived locally as `licenses/AudioHero-EULA-2026-12-19.pdf`.

The local audio library also contains the candidate tracks *Heaven Nirvana Peaceful* and *Afterlife Drone 01*, credited in the embedded metadata to Serafine Drone Sound Effects and Sound Ideas. They remain local candidates for future music selection.

See the [audio source design notes](../.design/structure/sfx-sources.md) for planned cues and researched alternatives, and the [preparation script](../tools/prepare_movement_audio.py) for the runtime conversion.

## Asset storage and distribution

The original third-party library, audio masters, private runtime derivatives and detailed acquisition records remain in the local project. The asset catalog identifies required files by stable IDs and fingerprints. The public source checkout needs these privately provisioned assets to reproduce the campaign.

The project owner confirmed permission to distribute the included models and AudioHero sounds as part of the [v0.0.11-alpha Windows game](https://github.com/MishaYanov/the-shader-magician/releases/tag/v0.0.11-alpha). The release includes 18 footstep clips and nine staff contact clips. This confirmation covers the packaged game only.

The local records include the individual pack notes in `licenses/`, the archived Fab agreement, `licenses/audio-intake.md` with checksums, and `assets/library/index.csv`. Those records and the original library are maintained separately from the public repository.

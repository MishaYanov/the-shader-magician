# The Shader Magician

A low-poly puzzle adventure for one evening. A magician wakes in a gray world with a scrambled spellbook. Each recovered shader gives the player a new ability and a way to restore part of the world. The last one gives the world its first moving second.

**Target** · 2–3 hours across eight small levels in a fixed order, six castable spells, two passive unlocks and one mirror encounter.

The game uses first person by default. The [Crystal Caverns](structure/controls.md#crystal-caverns-camera) switch to side-scrolling, the [Eternal City](structure/controls.md#eternal-city-camera) uses a top-down view and the [dark mirror](structure/controls.md#dark-mirror-camera) opens a 2.5D run.

## Start here

**[Scope 1.0 is frozen](scope-freeze.md)** as of 17 December 2026. Read [the story](structure/story.md) and [progression rules](structure/world.md). Spoilers follow in the story and ending briefs. Use the [production sequence](next-steps.md) for priorities and [milestone board](../implementation/progress/README.md) for progress.

The approved design governs play. Working numbers, layouts, animation timing and implementation methods need playtesting. Reference images remain studies. The project currently targets Windows.

## The eight recoveries

Each region turns a [computer science concept](structure/puzzle-concepts.md) into a puzzle the player can solve through observation and spellcasting.

Follow the path out of each level, cross a loading screen and arrive at the far end of the path in the next map. Each [level entrance](structure/world.md#saves-and-checkpoints) is its only checkpoint. Teleport back to earlier maps to explore and revive animals.

| Region brief | Shader | How it enters play |
| --- | --- | --- |
| [01 · Colorless Valley](structure/areas/01-colorless-valley.md) | [Chroma](structure/spells.md#chroma) | Attack · Learn to cast and restore color |
| [02 · Forgotten Forest](structure/areas/02-forgotten-forest.md) | [Textura](structure/spells.md#textura) | Defense · Wear protective surfaces and read patterns |
| [03 · Hollow Mountains](structure/areas/03-hollow-mountains.md) | [Terra](structure/spells.md#terra) | Attack · Reshape the ground |
| [04 · Sunless Kingdom](structure/areas/04-sunless-kingdom.md) | [Lumina](structure/spells.md#lumina) | Defense · Heal yourself and revive animals |
| [05 · Crystal Caverns](structure/areas/05-crystal-caverns.md) | [Velora](structure/spells.md#velora) | Passive · Upgrade the sprint |
| [06 · Mirror Lake](structure/areas/06-mirror-lake.md) | [Specula](structure/spells.md#specula) | Defense · Reflect magic |
| [07 · Eternal City](structure/areas/07-eternal-city.md) | [Ignis](structure/spells.md#ignis) | Attack · Ignite and power mechanisms |
| [08 · Heart of Creation](structure/areas/08-heart-of-creation.md) | [Aeternum](structure/spells.md#aeternum) | Passive · Restore environmental time |

## Feature pages

| Design question | Source |
| --- | --- |
| What happened to the magician? | [Story and reveals](structure/story.md) |
| What does the player see at each entrance and read under each spell? | [Opening, level introductions and Grimoire memories](structure/narrative.md) |
| How does a region open, change and connect to the others? | [World, progression and pacing](structure/world.md) |
| How do I start, continue or change settings? | [Main menu and accessibility](structure/menu.md) |
| What can I cast or combine? | [Spell rules](structure/spells.md) |
| How do I move, aim and switch spells? | [Controls and locomotion](structure/controls.md) |
| What can I touch, collect or revisit? | [World interaction and teleportation](structure/interaction.md) |
| How do the side, overhead and mirror views share movement and magic? | [Camera and animation design](structure/third-person-views.md) |
| What can I learn from the book, wheel and HUD? | [Spellbook and interface](structure/spellbook.md) |
| How hard should a fight or chase be? | [Spell and monster balance](structure/balance.md) |
| How do mana, health and potions work? | [Resources and recovery](structure/resources.md) |
| How should enemies react, move and shed corruption? | [Encounter revision for review](structure/encounter-revision.md) |
| Where are the animals, threats and safe paths? | [Encounter placement](structure/encounters.md) |
| What happens to each creature when I clear an area? | [Nullborn and animals](structure/nullborn.md) |
| What happens at the dark mirror? | [The finale and endings](structure/finale.md) |
| What can the engine do and what should we delegate? | [Capability audit and builder assignments](structure/engine-audit.md) |
| Where can we find free sounds for each cue? | [SFX sources and license checks](structure/sfx-sources.md) |
| What hardware should we target and test? | [Player requirements and performance](structure/performance.md) |
| What do we need to model, animate, render and record? | [Art, audio and assets](structure/assets.md) |

Keep shared rules on their feature page. Use each area brief for local decisions about space, encounters and puzzles.

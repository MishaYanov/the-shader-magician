# Sound effects by subject

[Design index](../README.md) · [Asset inventory](assets.md) · [Encounters](encounters.md) · [Engine audit](engine-audit.md)

**Research shortlist · 17 December 2026.** Start with Nox for movement and landscapes, SpritePilot for placeholder spells, Kenney for UI and impacts, and Joseph Sardin's recordings for individual real-world sounds. Use the other packs to fill gaps. No audio has been acquired, auditioned, converted or imported. Selection, levels, looping and the exact files inside each archive remain to be checked.

## Sound direction

Use three reusable themes. Exploration plays softly on the menu and during quiet traversal. Danger serves the chase, bull and stairs. Reunion supports the mirror and ending. No dialogue or voice acting. Test short loops first. Longer playback and reliable interruption remain [engine checks](../../implementation/engine/i-audio-lifecycle.md). Keep asset selection and licenses separate from the design.

Give Chroma wet paint and glass, Textura unfolding parchment, Terra grinding stone, Lumina resonant bells, Velora soft air, Specula crystalline resonance and Ignis fire and sparks. Aeternum has a single deep clock tick. Leave the first natural sounds at the tree exposed. Cut music for the reunion, hear the swallow, branches, wind, falling leaf and ripple, then river and birdsong. Bring the score back afterwards. The completed menu adds the forest bed to Exploration.

## Public repository and license check

The shortlist prioritizes zero-cost sources identified by their creators as CC0. Under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) the covered work can be edited, distributed as files and used commercially without mandatory credit. [The legal text](https://creativecommons.org/publicdomain/zero/1.0/legalcode.en) explains the scope. Other people's rights, including privacy and trademarks, can still apply. Use recordings without recognizable dialogue or background music unless separately cleared.

- For every sound selected, keep original filename, creator, exact source URL, license, date checked, local cue name, processing and any bundled notices. Check the archive or individual file before publishing. Preserve source records even for optional credit.
- [Kenney confirms CC0 for its game assets](https://kenney.nl/support). [BigSoundBank's license](https://bigsoundbank.com/licenses.html) explicitly allows sharing and adaptation in any format, including commercial use. Credit to Joseph Sardin is welcome. Freesound licenses vary by recording, so the links below identify specific takes. A free account may be needed.
- **Exclude from public source.** [Witchcraft & Potion Sound Effects](https://walrussoundqueen.itch.io/witchcraft-potions-sfx) allows use in games but asks users not to redistribute the standalone sounds. Use the CC0 glass and liquid sources below instead. A free download or a royalty-free label alone does not establish permission to republish raw audio.

## Free pack shortlist

Each primary link goes to the pack page with its license. Choose the free option on name-your-price pages.

| Source | Subject and contents | Best first use |
| --- | --- | --- |
| [Nox Sound Design · Essentials Series](https://nox-sound-design.itch.io/essentials-series-sfx-nox-sound) | CC0. Separate libraries for footsteps, efforts, nature, water and electromagnetic recordings. Footsteps Essentials covers 13 surfaces. Iceland Footsteps includes running and jumping. | Pick a few stone, soil, leaves and wood variants for the village. Use electromagnetic textures as a base for Null. |
| [SpritePilot · Sound Effects](https://spritepilot.com/free-game-assets/sound-effects) | CC0. 150 sounds across ten groups, with WAV, OGG and MP3 choices. [Magic subset](https://spritepilot.com/free-game-assets/sound-effects/magic) contains 16. | Try the shield, wind, earth, teleport, portal, fire and buff layers first. The subset is included in the larger pack. |
| [Kenney · Interface Sounds](https://kenney.nl/assets/interface-sounds) | CC0. 100 UI sounds. | Focus, confirm, back, invalid selection and spell-wheel changes. |
| [Kenney · Impact Sounds](https://kenney.nl/assets/impact-sounds) | CC0. 130 impacts. | Stone contacts, hard landings, door locks, crystal breaks and charge hits. |
| [Kenney · RPG Audio](https://kenney.nl/assets/rpg-audio) | CC0. 50 effects. | Extra equipment and movement variations. |
| [Untamed Pixels · 800 Free Game Sound Effects](https://untamedpixels.itch.io/gamesoundeffects) | Curated CC0 collection with multiple creators. Retain LICENSES.txt. | Book handling, cloth, doors, pickups, locks and bottle sounds. Check duplicates before importing. |
| [Vehicle · Fantasy Accessory SFX Library](https://opengameart.org/content/fantasy-accessory-sfx-library) | CC0. 155 recordings including glass, clay, corks and keys. | Potion pickup, uncork and return to bag. |
| [lentikula · Basic Spell Impacts](https://lentikula.itch.io/freecc0-basic-spell-impacts-sfx) | CC0. 20 fire, ice, lightning and water impacts. | Match spell impact to surface. Use separate sounds for launch and contact. |
| [lentikula · Healing Spell Impacts](https://lentikula.itch.io/healing-spell-impacts) | CC0. 15 healing impacts. | Distinguish self-heal, successful revival and chapel activation. |
| [ognomo · Lo-Fi Lo-Fantasy](https://ognomo.itch.io/lo-fi-fantasy-sfx-pack) | CC0. 55 effects with a rougher character. | Optional dungeon texture, UI or a degraded Null layer. |
| [Ogrebane · Monster Sound Pack](https://opengameart.org/content/monster-sound-pack-volume-1) | CC0 on listing. The page and ZIP give different volume numbers. Quarantine until the archive is checked. | Growls and efforts to vary the three unkillable pursuers. |

## Player, book and menus

| Cue family | Source and treatment |
| --- | --- |
| Walk, sprint and crouch | Start with Nox footsteps. Try four alternating takes on each common surface. Lower the level and density for crouching. Velora replaces footfalls with air. |
| Jump, land, slide, hit and retry | Nox Iceland Footsteps and Voices plus Kenney impacts. Give the runner slide a cloth scrape. Leave death brief so the restart is immediately audible. |
| Staff, robe and book | Untamed Pixels cloth and [page turns](https://bigsoundbank.com/pages-that-turn-5-s2212.html). Use a soft cover close for Q and a different paper flick for Atlas travel. |
| Potion | Vehicle glass and cork plus [OwlStorm's sip](https://freesound.org/people/OwlStorm/sounds/320139/). Separate pickup from use. Keep the full-bag response quiet. |
| Navigation and state | Kenney Interface and SpritePilot. Distinguish focus, confirm, cancel, disabled action, spell selection, low resource, pause and teleport. Avoid repeating sounds while the cursor rests. |

## Spells and puzzles

| Cue family | Start with | Design still needed |
| --- | --- | --- |
| Chroma | [Small splash](https://bigsoundbank.com/splash-small-1-s1529.html) and lentikula water | A short inward sound for sampling, outward release for painting, dry miss, seal response and gate opening. Keep ordinary combat distinct. |
| Textura | SpritePilot shield and Untamed Pixels cloth | Armor up, quiet sustained layer, protected hit and release. Let bark gain texture without playing a success cue over the correct maze route. |
| Terra | [Falling stone](https://bigsoundbank.com/fall-of-stone-s1022.html), SpritePilot earth and Kenney impacts | Make a low sliding loop, rise/fall variants and a locking thud. Play one group movement for three columns. |
| Lumina | lentikula healing and [church bell](https://bigsoundbank.com/1-church-bell-s0830.html) | Separate heal buildup, interrupt and revival. Shorten a pulse for each chapel relay. Extinguish the last ray quietly on failure. |
| Velora | SpritePilot wind and ice | Hover start, air loop, settling, blue and purple transitions. Keep it possible to hear the chase warnings. |
| Specula | SpritePilot shield, glass and the bell above | Catch, return, beam contact and three bell pitches. Locate the final chime behind the player and pair it with a visual ripple. |
| Ignis | SpritePilot fireball, lentikula fire, [gong](https://bigsoundbank.com/gong-strong-1-s1483.html) and [gas jet](https://bigsoundbank.com/blowtorch-and-heating-s0931.html) | Tune the decoy to sound like a small iron sign. Separate grate hiss from burst. Use a short attack on the stairs to limit overlap. |
| Aeternum | [Wingbeat](https://bigsoundbank.com/flight-bird-1-s2891.html), [swallows](https://bigsoundbank.com/swallows-1-s1015.html), [tree and wind](https://bigsoundbank.com/wind-and-tree-squeaks-s1051.html), splash and [clock tick](https://bigsoundbank.com/grandfather-clock-ticking-s1567.html) | Let the swallow land first. Then branch, wind, leaf, ripple and landscape. The wing recording is a takeoff reference. Edit it to the landing. |

## Animals and threats

| Subject | Recording candidates | Gameplay treatment |
| --- | --- | --- |
| Garden deer | [Sika deer call](https://bigsoundbank.com/sika-deer-rut-call-1-s3617.html) and [specrad1 hoof clatter](https://freesound.org/people/specrad1/sounds/571296/) | Cut two dry hoof stamps for the charge. A rut call is optional color. Repeat the stamps gently when the animal grazes. |
| Forest horse | [Walk](https://bigsoundbank.com/horse-walking-on-a-path-s1854.html), [gallop](https://bigsoundbank.com/horse-gallop-arrival-tall-grass-s1848.html) and [neigh](https://bigsoundbank.com/horse-neighbors-s0511.html) | Head toss, crossing approach, retreat. Let the player tell when the logging trail is clear. |
| Mountain goat | [Bleat](https://bigsoundbank.com/bleating-goat-2-s0280.html), hoof clatter and gravel | Hoof scrape precedes the headbutt. Keep rock-on-rock feedback different from Terra. |
| City bull | JakobGille [take 14](https://freesound.org/people/JakobGille/sounds/610792/) and [take 22](https://freesound.org/people/JakobGille/sounds/610790/), [heavy chain](https://bigsoundbank.com/heavy-chain-s0359.html) | Signal the wind-up before acceleration. Separate horns on stone from the decoy ring. Drop the iron layer on restoration. |
| Corrupted animals | Original animal takes and Nox Electromagnetic | Keep species timing recognizable under grit, gaps and fragments. Remove the processed layer on clearance. No sound from animals in limbo until time resumes. |
| Cavern pursuit | Nox cave ambience, stone, impacts and optional growls | Giant behind with heavy steps, climber above with a sharp scrape, tunneler below with cracking gravel. Stagger the three warnings. |
| Pure Null and mirror partner | Nox Electromagnetic, glass, cloth, and the player's own steps | Echo charges, bolt, reflected hit, collapse, stair pass. Match the partner's footsteps until the paths diverge. Give the paired cast and reunion separate timing cues. |

## World, mix and remaining gaps

- Keep a quiet magical atmosphere before Aeternum. Allow actors, spells, mechanisms, hazards and puzzle feedback throughout. Hold natural wind, flowing river, birdsong, ordinary fire crackle and clock ticks until the world moves. Use Nox Nature and Iceland Flows for the return visits.
- Prioritize urgent warnings above spells, then movement, UI and ambience. Check overlapping threats on small speakers and with audio disabled. Give critical actions a shape or motion cue as well. Test both animal endings without assuming a living deer.
- **First audition session.** Build the village with walk, crouch, land, book, bottle, sample, paint, seal, two stamps, charge, impact and restoration. Compare before and after conversion. Remaining custom work includes the Null treatment, held spell loops, crystal swaps, bridge movement, turn timing, the reunion and the transition into moving nature.
- Music, dialogue, exact mix levels and end credits are outside this SFX pass. No licenses are implied for future supplied assets.

## Engine import check

The audited stock Audio Clip loader accepts a canonical **16,000 Hz, signed 16-bit, mono PCM WAV up to 30 seconds**. Use a simple 44-byte WAV header without additional chunks. The shorter legacy combat-cue path has a separate budget. See `crates/bridge/src/audio_clip.rs`, `crates/bridge/src/feedback_audio.rs` and `crates/engine-core/src/audio_clip.rs` in engine revision `376b97e1`.

Keep high-quality masters separate. For the first test, choose WAV sources, trim to a clean edit, downmix, resample, remove metadata and validate each derivative. Listen for clipped transients, lost high frequencies and loop clicks. The engine can spatialize a mono source. Retaining original stereo recordings for a future mix avoids irreversible loss.

The stock source supports looping at scene entry and event-driven one-shots. Test stopping a held spell or resuming an ambient bed inside a scene before committing to many loops. [Builder task I](engine-audit.md#i--test-audio-import-and-control-of-loops) describes that test.

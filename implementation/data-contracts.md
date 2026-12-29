# Game data contracts

[Architecture](architecture.md) · [Engine requirements](engine/engine-requirements.md) · [Progress](progress/README.md)

**Proposed logical model for M0.** These names describe values exchanged by the game. The choice of language, host integration and disk encoding follows [A](engine/a-gameplay-integration.md) and [E](engine/e-entrance-saves.md). The JSON example is a test fixture for that work. The current game does not load this format.

## Contract conventions

- IDs are opaque strings, unique in their declared scope. Use stable region keys and region-qualified actor, pickup, target and entrance IDs. Resolve scene and asset references through the project registry. Never persist display text, a list index, pointer, transient handle or absolute path as identity.
- Sets contain unique IDs. Maps have unique keys. A missing optional value is represented by null. Validate required fields before the session accepts the record.
- Positions use three finite world coordinates in the owning scene, in meters. Use nonnegative integer simulation ticks for cooldowns and deadlines. Convert tuning seconds using the active fixed frequency once. Resource values are finite, clamped to the defined range during play and validated when loading.
- Increase the revision on each durable change to a campaign and a fresh generation per scene instance. A local retry can change generation without creating a durable revision. Reject a late result from an earlier generation.

## Definitions

Definitions are authored, read-only inputs. Store asset references once. Saved progress refers to the definitions by ID.

| Record | Fields | Validation |
| --- | --- | --- |
| RegionDefinition | regionId, sceneId, entranceId, nextRegionId or null, cameraMode, shaderId, featureId, role bindings, pickup candidates, animal IDs | Scene and roles resolve. One entrance per region. Next links form the eight-area route. Credits is outside this route. |
| SpellDefinition | spellId, sourceRegionId, slot, target categories, activation, cost policy, cooldown ticks, effect and cue IDs | Slot is attack, defense or passive. Each spell has a single source. Free puzzle operations stay separate from combat casts. |
| CreatureDefinition | creatureId, regionId, kind, patrol references, tuning ID, animation and cue IDs | Define an ending participant only for a mortal corrupted animal. A valid death position stays reachable. |
| PickupDefinition | pickupId, regionId, kind, allowed positions | Health or mana. Only regions with killable threats may contain potions. Resolve each chosen position once. |
| TargetDefinition | targetId, regionId, interaction kind, accepted operations, puzzle role, optional paintId, swatch source or cosmetic part binding | A target belongs to its region. The visual color alone never determines the paint ID. |

### Ability and feature mapping

| Region key | Spell | Slot | Enabled on success |
| --- | --- | --- | --- |
| valley | chroma | attack | Color |
| forest | textura | defense | Surface detail |
| mountains | terra | attack | Relief |
| kingdom | lumina | defense | Lighting |
| caverns | velora | passive | Translucency |
| lake | specula | defense | Reflections |
| city | ignis | attack | Emission |
| heart | aeternum | passive | Environmental motion |

See [spell behavior](../.design/structure/spells.md) and [world progression](../.design/structure/world.md). The exact art treatment is provisional. The same map may contain a lit clue, a moving actor and a suspended bird. Keep receiver membership separate from the earned feature set.

### Engine observations

| Value | Producer → consumer | Contract |
| --- | --- | --- |
| InputFrame | Host → Input | Tick, pressed and released actions, held actions, pointer position, look delta and focus. Sample edges once across catch-up steps. Flush held actions on focus loss. |
| AimResult | Query → Spells or Interaction | Generation, tick, optional targetId, point, outward normal, distance in meters and direct or reflected path. A miss has no hit data. The first solid obstruction blocks a target behind it. |
| MotorResult | Physics → Movement | Actual position, velocity in meters per second, support ID or null, grounded, head clearance and forward clearance. Determine bob from actual travel. |
| EffectRequest | Presentation → Host | Event identity, cue ID, anchor and lifetime. Track looping effects by owner and cue. Stop them on interruption, scene release or Stop. No runtime voice IDs cross a save boundary. |

## State and ownership

| Record | Lifetime and owner | Contents |
| --- | --- | --- |
| GameState | Live session | Committed campaign, active entry snapshot, mutable attempt, input owner and scene generation. Only the session publishes the next state. |
| CampaignState | Campaign | campaignId, revision, phase, furthestRegionId, continueEntranceId, learned, regions, swatches, sketches, journeySeconds, ending. Work on a copy until the next commit. |
| PlayerState | Attempt with saved copy | hp, mana, healthPotions, manaPotions, attackId and defenseId. Runtime extension holds movement, current sample, channel, cooldowns and damage timers. |
| RegionState | Campaign, keyed by visited region | cleared, introSeen, shortcuts, creatures and pickups. An absent key means unvisited. Store enough placement data to avoid rerolls. |
| CreatureState | Campaign for mortal animals | life is alive or dead. deathPosition is a finite point in the region’s world coordinates for dead animals and null for living ones. Current combat HP, pursuit and hostile appearance are transient. |
| PickupState | Campaign per eligible region | pickupId, slotId, kind and collected. Persist the actual slot and collected flag alongside the inventory change. |
| WorldRestorationState | Derived on entry and clear | Enabled features from the cleared regions. The reunion enables motion. Derive the mana tier from unique visits and the healing tier from Lumina. Avoid a second writable copy of these flags. |
| CheckpointData | Current entrance | entranceId and the player resource/equipment copy paired with a campaign revision. Restore the attempt from that revision. Only one entrance is active per visit. |
| EndingRecord | Campaign from reunion | outcome, deadAnimalIds at reunion, flowerColor or null. Freeze the set at reunion. Only a new game can change the result. |
| GameSettings | Installation, independent of campaign | settingsVersion, sound, brightness, sensitivity, reduceCameraMotion, largerTextAndUI, sprintToggle and crouchToggle. Proposed normalized range 0–1 for the two controls, shown as percentages. Persist even when starting a new game. |

**Invariants.** A cleared region has its shader. A learned spell can belong to an uncleared region during play. Equipped IDs must be learned and match their slots. Initial empty slots are null. Passive spells never occupy a slot. Derive health and mana caps, potion capacity and cooldowns from the [active tuning](../.design/structure/balance.md). Retry and teleport never add another recovery tier.

**Animal appearance.** An uncleared living animal is hostile. A killed one shows collapsed fragments until clearance. Clearance reveals the ordinary living animal or its corpse. A valid Lumina revival before reunion in a cleared region changes dead to alive and clears deathPosition. Small animals in limbo, the invulnerable bull, cavern pursuers and pure Null Echoes do not contribute a death to the ending. See [encounter placement](../.design/structure/encounters.md).

## Campaign phases

Proposed field names below implement the [approved saves](../.design/structure/world.md#saves-and-checkpoints). Numerical encodings can change before M0.

| phase | Record invariant | Continue |
| --- | --- | --- |
| journey | ending is null. Time is frozen. No Aeternum. | Furthest entrance reached on foot, even during a detour. |
| painting | Heart cleared, Aeternum learned, environmental time active. Freeze deadAnimalIds and outcome. flowerColor is null. | Safe painting sequence with Chroma and the palette. Reset cannot reopen the climb. |
| restored | Preserve reunion facts. Require a resolved flowerColor and final journeySeconds. | Sanctuary first, then latest post-game entrance. |

Use stable outcome keys `out_of_the_frame` for an empty deadAnimalIds set and `still_life` otherwise. Only deer, horse and goat IDs qualify. Block all further revival writes once the phase leaves journey. Check that deadAnimalIds matches the animal records. Keep the ending picture, menu, book and world consistent even if an ending shot was skipped.

**Color and book.** Save discovered pigment IDs as a set. A first discovery writes the swatch alongside the previous committed snapshot without committing other unfinished play. Bump both paired revisions. A saved swatch never bypasses the painting needed to learn Chroma after a retry. Keep automatically discovered sketch IDs with the owning region's saved progress. Reference the original carving from the Textura page. Store an exact final color, for example three sRGB bytes and an optional finish ID, independently of the temporary mix. Store elapsed journey seconds through completion and freeze that total during free exploration.

## Attempt state

Keep the following values, held pigment, temporary mix and decorative surface overrides in memory only. Reset a puzzle by reconstructing the relevant row. Restore other rows only when their own lifetime ends.

| Region | Local state and reset scope |
| --- | --- |
| Valley | Optional held paint and seal-to-paint map. Clear a failed set. A missed shot preserves the sample. |
| Forest | Selected carving and current reveal. Retry at the trunk. Keep the reference page. |
| Mountains | Current crossing, signed height offsets, direction and selected group. Reset that crossing from safe ground. |
| Kingdom | Active rod and remaining rays. On exhaustion reset the light to the first rod. |
| Caverns | Support mode, chase section, pursuer timers and capture. Restart the chase from the entrance on capture. |
| Lake | Bell state, spans and Echo activity. On a local reset, restore footing before removing spans and avoid duplicating Echoes. Keep the extra step witnessed across a fall. Clear transient shot, relay and shard timers. |
| City | Ordered pair of active workshops, bull target and grate timers. Invalid ignition leaves order unchanged. Capture uses the entrance. Keep twelve footprint anchors and the remembered casting point local to the current attempt. |
| Heart | Run phase, lane or track, movement queue, spell row, lead, interception and exchange windows. A fall clears the attempt at the stairs. A missed exchange rewinds only its approach. |

**Late encounters.** The [City script](../gameplay/areas/eternal-city/city_afterimages.rs) samples resolved movement every six ticks into `city-print-0` through `city-print-11`. Freeze the ring while a copy follows it. `city-mark` holds the casting point or the aim lock of an ordinary shot. Keep all thirteen transform keys registered in the scene and project. The two `city-echo-*` anchors supply the actual launch and return positions. The [stair chart](../gameplay/areas/heart-of-creation/fragment_score.rs) owns both the spell width and the order of the eleven `heart-echo-*` keys. The running script decides hits. The native renderer reads pose, release and impact from that state. These remain attempt values. Existing saves need no new durable fields. [Check the cast](../tests/encounter_cast.py) against the project and the packaged game.

**Mortal animal perception.** The current implementation uses per-animal deer.ai.*, horse.ai.* and goat.ai.* attempt values for mode, heading, warning/recovery timer, last seen and locked attack positions, alert and contact state. The contacts bitmask records the actual sphere trigger edges, with bit 1 for awareness and bit 2 for the larger pursuit volume. The sense bitmask reconciles these against the current positions because the motor and animal submit movement during the same script tick. A player probe only overlaps the animal sensor layer. An uncleared animal reconstructs this state at the entrance and each cleared or dead animal disables its two sensors. Current checkpoints can contain these scalar values, but they are reset upon arrival and have no campaign decision authority. Preserve durable life and death location independently. After Valley clearance, a living deer uses the garden.departure waypoint cursor to walk through the gate to the wooded road. This is temporary presentation state. A cleared arrival reconstructs the deer at the woodland destination using the existing clearance and life flags, including older checkpoints without that cursor. A dead deer retains its recorded death position. An older checkpoint without AI keys initializes them on the next encounter.

Exclude collision handles, audio voices, projectile pools, raw input, navigation paths and animation pose from the save. On arrival reconstruct the correct view, ordinary animal appearance, gates and effects from durable facts.

## Requests and committed events

The following names describe logical messages, independent of how the chosen engine interface carries them. The session validates each request and can return a rejection reason without changing resources. Tag requests with the current generation and a sequence number. Tag resulting events with generation, tick and an ordinal so presentation can identify a duplicate.

| Request | Checks and result | On success |
| --- | --- | --- |
| Interact(targetId) | In reach, unobstructed, allowed owner, fresh press | PageRecovered(spellId), ObjectInspected(targetId), ConfirmCarving or ResetPuzzle. The optional memory gives no progression. |
| Cast(slot, aim, phase) | Resolve a current hit and classify puzzle, cosmetic, combat, self or revival. Validate sprint, channel, resources and cooldown. | Apply cost and effect exactly once. Emit CastResolved with spell, target, effect and spent mana. |
| ApplyPuzzleMove(regionId, operation) | Validate the whole move, including physical feasibility. Preserve old values on rejection. | Publish PuzzleChanged, PuzzleReset or RegionCleared once. Repeated success grants no second reward. |
| ApplyHit(actorId, sourceId, hitId) | Accept one hit per attack under the relevant immunity and armor rule. | Publish damage, death or capture. A rejected hit cannot cancel a successful cast retroactively. |
| Collect(pickupId) or Drink(kind) | For pickup check region, collection and capacity. For drinking check inventory, mode and the affected bar. | Change the item and inventory together. Full bags leave the potion on the ground. |
| RequestTravel(entranceId, reason) | Validate the route, current phase and eligible destination. Accept one transition at a time. | ArrivalCommitted includes entranceId, generation and committed revision. On load failure retain the origin. |
| Retry(reason) | Classify local reset, death, deliberate level reset or chase capture. | Return the correct scope to its start and release stale inputs. |
| Reunite | Accept once from journey, snapshot animal outcomes. | Commit phase painting, Aeternum and motion before presentation. |
| FinishPainting(color) | Accept a freshly sampled color, discovered swatch or valid mix in the painting phase. A miss stays in painting. | Save phase restored, exact color and elapsed time. Render the final page. |

A valid paid projectile costs mana at launch even if it later misses. A blocked press costs nothing. Charge a heal at completion. Invalid rod input cannot fall through to self-healing. A normal combat cast must never be the fallback for a rejected free puzzle action.

## Reset and travel rules

| Operation | Commit or restore | Keep intact |
| --- | --- | --- |
| Wrong puzzle or ordinary puzzle fall | Reset locally, recover safe footing before changing geometry. Reject an invalid Terra group atomically. | Current resources, learned page, animal state and saved facts |
| Death or Reset Level during journey | Restore latest committed values at the visit entrance. Suppress intro and reset unfinished puzzles. | Cleared areas, revivals, swatches and furthest Continue destination |
| Cavern capture after Velora | Same entrance, grant Velora and full mana for the retry. Restart the giant alone. | Previous progress, no new checkpoint |
| First arrival | Commit departure, new entrance, full HP and mana and one recovery increase together. Roll eligible pickups once. | Bag, prior outcomes and learned spells |
| Clear or successful revival | Save world changes and all current resources, inventory, equipment, learned spells, shortcuts, animal locations and pickup flags immediately. | Position remains the visit entrance on retry |
| Atlas or return visit | Commit the visit without a resource refill or new pickups. | Campaign Continue stays at the furthest entrance. |
| Failed climb or fatal mirror error | Return to the foot with travel reopened. A mistimed cast can repeat in motion. | Latest revival and all committed inventory |
| Reunion and painting | Enforce the [phase table](#campaign-phases) even on skip, Reset or process exit. | No resurrection or replay after reunion |
| Peaceful exploration | Save each new arrival, use safe recovery for invalid footing. | Choice of flower, animal outcomes, solved routes and journey time |

**Example.** Visit the valley from the Heart. Revive the deer, then quit without leaving the garden. Continue at the stairs with a live deer and the updated resources. A death during the detour instead retries the sanctuary with the same committed changes. Drinking a potion before revival cannot be refunded by reloading.

**Storage boundary.** Replace campaign and checkpoint atomically at the same revision. Distinguish local retry entrance from Continue. On reopening a detour restore the committed resources at the correct destination without importing coordinates from another map. On failure keep the most recent valid file, report unsaved changes and allow retry. Never signal a durable reunion or flower before storage succeeds.

## Example entrance record

Proposed version 1, at the first forest entrance after sparing the deer. The six illustrative revisions are Valley entry, three new swatches, clearance and Forest arrival. These are example role IDs for testing. The actual catalog and slot mapping belong to M0. The forest intro is pending. Consuming or skipping it must prevent repeat playback on retry.

```json
{
  "schemaVersion": 1,
  "campaign": {
    "campaignId": "example-01",
    "revision": 6,
    "phase": "journey",
    "furthestRegionId": "forest",
    "continueEntranceId": "forest.cabin",
    "learned": ["chroma"],
    "swatches": ["gold", "blue", "red"],
    "sketches": [],
    "journeySeconds": 862,
    "regions": {
      "valley": {
        "cleared": true,
        "introSeen": true,
        "shortcuts": [],
        "creatures": {"valley.garden.deer": {"life": "alive", "deathPosition": null}},
        "pickups": [
          {"pickupId": "valley.hp", "slotId": "valley.workshop", "kind": "health", "collected": true},
          {"pickupId": "valley.mp", "slotId": "valley.recess", "kind": "mana", "collected": false}
        ]
      },
      "forest": {
        "cleared": false,
        "introSeen": false,
        "shortcuts": [],
        "creatures": {"forest.track.horse": {"life": "alive", "deathPosition": null}},
        "pickups": [
          {"pickupId": "forest.hp", "slotId": "forest.cabin.wall", "kind": "health", "collected": false},
          {"pickupId": "forest.mp", "slotId": "forest.loop", "kind": "mana", "collected": false}
        ]
      }
    },
    "ending": null
  },
  "checkpoint": {
    "revision": 6,
    "entranceId": "forest.cabin",
    "player": {
      "hp": 100, "mana": 100,
      "healthPotions": 1, "manaPotions": 0,
      "attackId": "chroma", "defenseId": null
    }
  }
}
```

Expected derived state is color enabled, textures still missing, environmental time held, a 2.5 mana-per-second rate under the proposed tuning, no passive healing and no pending projectiles. Two visits to the same entrance must yield the same pickup positions.

## Compatibility and failure tests

1. Validate format and identity before modifying live state. Reject negative or non-finite resources, duplicate pickup slots, unvisited destinations, missing roles, an unlearned equipped spell and mismatched checkpoint revisions. Reject a dead animal without a valid death location.
2. For a known older version, migrate a copy in order and revalidate. Preserve the original until the replacement succeeds. For an unknown newer version, report incompatibility and keep the file. Never silently create a new journey.
3. Test interrupted writes with isolated storage. A failed write cannot be reported as durable or destroy the last readable record. Reopening must yield one complete revision.
4. Round-trip the example through the chosen implementation, then repeat with one dead animal, a committed revival and a pending painting and a completed mixed-color flower. Compare semantic fields and ignore transient generation values.
5. When a field changes, update its producer, consumers, validation, fixture and migration plan together. Record the decision and which milestones need another check in the [decision log](progress/decisions.md).

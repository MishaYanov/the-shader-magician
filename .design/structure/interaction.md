# World interaction and teleportation

[Design index](../README.md) · [Controls](controls.md) · [Grimoire](spellbook.md) · [Checkpoints](world.md#saves-and-checkpoints)

**Working proposal.** Use F when the magician deliberately reaches out to touch something. Let the staff handle magic and the book handle travel.

## First contact

At the artist's bench, aim at the canvas to see **F · Touch the painting**. Press once. A brushstroke lifts from the canvas and traces Chroma's glyph on the closed book. The staff crystal turns [white opal](spells.md#chroma). The canvas stays on the bench. The book gains a page without opening.

Leave the yellow bucket beside the painting in plain view. Chroma starts empty. Let the player try a cast. When a shot samples paint, a yellow drop hangs inside the staff crystal. Keep the crown on the statue and the shape on the gate visible from the bench. Leave the [connection](spellbook.md#discovering-the-rules) to the player.

| Source | Proposed F prompt |
| --- | --- |
| Artist's canvas | Touch the painting |
| Woodcarver's relief | Trace the carving |
| Giant's hollow chest | Touch the giant's heart |
| Kneeling priest | Accept the light |
| Gemcutter's stone | Touch the stone |
| Reflection on the pier | Take the page |
| Lamplighter's lantern | Take the ember |

At the reunion the paired actions already bring the hands together. Aeternum returns automatically. Leave the existing runner inputs intact.

## What gets a prompt

- Show one short verb beside the target, only while it is within reach and unobstructed. Try 1.5 m. Use the aim point in first person, proximity on the same ledge in the caves and the cursor plus reach in the city. Place the stone and lantern in safe spots before danger starts.
- Walk over a [potion](resources.md#potion-placement) to collect it. Briefly show the new count, for example **Mana 2/3**. At capacity leave it in place. Keep 1 and 2 for drinking. A pickup never counts as drinking.
- A solved gate opens on its own. Sample paint, move columns, reflect attacks and revive animals with the usual casts. F never substitutes for a spell. Keep the forest carving choice as a separate [puzzle test](areas/02-forgotten-forest.md#the-ancient-tree).
- Require a fresh press with the target in reach. While the journal or spell wheel owns input, suppress all world prompts and ignore world interactions. Holding a button through a page change or arrival cannot trigger a second action.

## Inspecting objects

Give each area [one ordinary object](narrative.md#eight-ordinary-things) with a memory attached. Show **F · Inspect** within reach. A press displays a single sentence and leaves the object where it is. The player can read it again on a return visit. Keep these discoveries optional, with no counter, inventory entry, reward or effect on either ending.

**Working presentation.** Let the line stay visible while the player looks at the object. Fade it on moving away or dismiss it with a second press. Leave the camera and movement under player control. The world keeps running. Put each object in a quiet spot where reading cannot start an encounter, claim a shader or commit the player to the ascent. Test the cavern ledge from both directions and the city stool from above.

## The Grimoire map

The magician draws each place from memory. A faint sketch appears on arrival and fills in when the region is restored. Use a name and a completion mark as well as color. Leave future places blank. A ribbon marks the furthest entrance reached on foot.

**First visits.** Follow the opened path, cross the loading screen and emerge at the new entrance. The map never reveals or unlocks a route ahead.

**Return visits.** Try enabling travel once the current region is restored, plus at the foot of the Heart's stairs. After restoring the forest, the valley becomes the first useful destination on the map. Let the player discover it when they next open the Atlas. In unfinished regions the map remains readable. Explain the lock with *Restore this place to travel*. Keep travel unavailable during the chase, the ascent, the mirror run and the ending.

1. Open Q and turn to Map. The world keeps moving. Click a restored sketch or use up and down to select it. Exclude the current map. The ribbon offers **Resume journey** when away from the latest entrance, including the Heart once reached.
2. Show the destination and **Travel**. Click that button or press Enter to confirm. Q closes the book without travelling. Browsing a sketch alone never starts a trip.
3. Turn the illustrated page into the loading screen. Arrive at the destination's normal entrance in its usual camera with the book closed. Charge no mana or potions. Skip the introductory shot on revisits.

## Returning for the deer

After Lumina, try a small empty paw print next to a restored region that still has a dead animal. Give the Progress page a clue based on where the animal fell, such as *Village garden*. Keep the first animal reveal a surprise.

At the foot of the stairs, show *Travel ends when the climb begins*. Allow the player to walk away or press **F · Begin ascent** to take the first step. A player who sees the valley's paw print can instead open Q, choose the valley, arrive at the sanctuary and follow the road to the garden. Revive the deer with Lumina on RMB. The paw print clears. **Resume journey** returns straight to the foot of the stairs. The climb still waits for F.

## Save and retry checks

- Treat travel as a [level transition](world.md#saves-and-checkpoints). Save cleared puzzles, spells, open shortcuts, animal outcomes, carried resources and remaining pickups together on arrival. Retain the furthest entrance for Continue. Never grant a second mana recovery increase or reroll potions on a visit.
- On a visit, death retries that map's entrance. Quitting before leaving discards changes since arrival. Warn about unsaved changes on quit, especially after a revival. During the campaign, Continue uses the furthest entrance with the last committed world state. See the [post-game travel proposal](finale.md#after-the-credits) for completed journeys.
- Try quitting just before and just after returning from the garden. Only the completed return should carry the revival into the [ending check](finale.md#working-ending-check). Check the peaceful route too. A player who spared every creature can begin climbing immediately.
- Revisit the restored caves and city. Check that the chase and bull encounter stay resolved. Check that returning to the latest cleared region lets the player reach its onward path without repeating its puzzle.

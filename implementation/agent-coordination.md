# Agent coordination

[Implementation](README.md) · [Game board](progress/README.md) · [Engine assignments](progress/dependencies.md) · [Repository instructions](../AGENTS.md)

Use this guide when claiming a milestone, splitting work, changing a shared interface or resuming another contributor’s work. One person or agent can cover every role. For a solo change, use the existing board row and handoff.

## Claim or resume

1. Find the requested ID in the [plan](engine/README.md). Read the brief, the latest work log and the dependency records. Inspect the local branch, recent history, index, working changes and new files. Compare them with the last recorded delivery. Record any material mismatch before relying on earlier results.
2. Check the owner on the current board. For an unclaimed assignment, enter the responsible contributor and follow the [status rules](progress/README.md#how-to-move-work-forward). If already claimed, coordinate a specific part with that owner. An old timestamp alone does not release a claim.
3. The **assignment owner** integrates the result, maintains the board row and records evidence. A **contributor** owns a bounded change and its checks. A **verifier** reproduces the result on the integrated revision. Identify who will do each job when splitting work.
4. For parallel work, record contributors and exact paths or scene IDs in the assignment’s existing log. Agree on a single writer for shared files. If separate checkouts cannot see each other's notes, pass the same scope and revision directly to each contributor before edits begin.

## Assignment template

Give each contributor the smallest observable outcome they can deliver independently. Fill the paths from the actual checkout. For a discovery task, specify the question and which files may be inspected.

```text
Assignment ID and brief link —
Owner and contributor —
Expected player action or engine observation —
Starting game and engine revisions, including local changes —
Editable paths, scene IDs or read-only scope —
Shared files and their writer —
Inputs, contract version and pending dependencies —
Acceptance checks and required hosts —
Return changed paths, results, skipped checks and next action to —
```

### Worked split for M2

The [village brief](engine/m2-valley.md) requires the same deer outcome to survive travel and reload. This example divides work by what each contributor can prove. The assignment owner fills in actual paths after M0 establishes the project layout.

| Contributor | Owns | Returns to the M2 owner |
| --- | --- | --- |
| World author | Valley scene, Editor bindings and related catalog edits | Stable role IDs for the painting, buckets, seals, deer, gate and arrival. Show that a peaceful route reaches the red bucket. |
| Spell contributor | Chroma rules and rule tests using those IDs | Trace a sample, a miss, a transfer and a failed set at zero mana. |
| Encounter contributor | Deer behavior and encounter tests | Reproduce stealth, death before clearance and the location revealed after clearance. |
| Verifier | Isolated test profiles and recorded observations | Compare the peaceful and lethal routes on the combined build. Record the first visible frame and the deer after reload. |

The M2 owner connects the results and updates [M2’s log](progress/M2.md#work-log). If the spell contributor needs another bucket binding, the world author makes that Editor change. The other contributors can use the agreed ID in isolated tests meanwhile.

## Shared changes

| When work overlaps | How to proceed |
| --- | --- |
| Scene, manifest, catalog or generated assets | Designate one Editor writer for the affected project files. Give that writer the intended role, transform or asset reference. Preserve recovery files and locks. Resolve conflicting authored changes in the Editor and recheck references after saving. |
| Save field, event or stable ID | Identify the producer, consumers and affected saves in [data contracts](data-contracts.md). Agree on one owner for the contract change. Record compatibility and tests in the [decision log](progress/decisions.md). Integrate the definition, migration or rejection behavior, consumers and fixture together. |
| Another agent changes the same source | Pause the overlapping edit, reread the current diff and agree who integrates it. Preserve both contributors’ intent. Continue unrelated work and rerun the affected checks on the combined state. |
| Board or log | Send results to the assignment owner. The owner rereads the current file, updates only the relevant row and inserts the newest entry above older evidence. For concurrent assignments sharing a file, serialize those edits. |
| Engine limitation | Capture the smallest failing case, host, revision and expected result. Link a [known issue](progress/known-issues.md) to the relevant [engine letter](progress/dependencies.md). Give the engine builder the generic capability needed. Keep the game rule here. |

## Integration and transfer

1. Compare each returned change with its assigned paths. Reconcile shared definitions first, then their consumers and Editor bindings. Check that no unrelated files or personal test saves entered the change.
2. Reproduce the brief on the combined revision. A fixture can prove an individual rule while an integrated route still fails. For an engine delivery, record the actual build used by the game and the result of rerunning the consumer’s check.
3. If work stalls, state exactly what the next contributor needs to reproduce or supply. Mark the assignment Blocked only when progress has stopped. Keep pending dependencies visible during useful work.
4. Use the [handoff entry](progress/README.md#handoff-entry). For an ownership change, record the outgoing and incoming owners, remaining local changes, shared files released and first action to repeat. Update the board when the new owner takes over. A local path alone cannot transfer work to another checkout.
5. Follow the [acceptance rules](progress/README.md#how-to-move-work-forward). Record unresolved checks and revisit downstream evidence if an accepted dependency changes. A handoff alone grants no permission to commit, publish or modify another repository.

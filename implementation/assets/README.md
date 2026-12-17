# Asset intake and integration

[Implementation](../README.md) · [Visual direction](../../.design/structure/assets.md) · [Sound shortlist](../../.design/structure/sfx-sources.md) · [First playable](../engine/m2-valley.md)

Follow the [1.0 scope](../../.design/scope-freeze.md). Plan around one magician rig, separate equipment, modular structures and shared effects. A pending role is a need, with no source or rights assumed.

**Start with the artist’s bench.** The first delivery should let us stand beside a wall, sample a bucket, paint a seal and recognize a deer warning. Use the same assets in the [two-room test](../engine/a-gameplay-integration.md) and the eventual village. Later packs can arrive in any order.

## When a pack arrives

1. Keep the original archive, editable masters, textures, clips, documentation and license together outside the public game checkout. Extract a working copy to a separate folder on D. Preserve file names and dependencies. Collect the creator and source link where available. The supplier can send the original formats.
2. Run the [inventory scanner](inventory.py) on the extracted directory. Review the report locally. Check duplicates across packs by SHA-256, then compare with catalog fingerprints for exact matches. A derivative may have a different hash from its source.
3. Check terms for each selected item, including exceptions inside a pack. Fill [sources.csv](sources.csv), then map candidate files in [bindings.csv](bindings.csv). Keep private purchase details, tokens, local machine paths and unapproved files out of this public repository.
4. Filter [requirements.csv](requirements.csv) by first use. Map the first batch below, identify reusable variants and list the smallest remaining gaps for creation. Preserve alternatives until fit and permissions are known.
5. Test representative derivatives in a disposable copy before changing the live project. Use one Editor writer for shared catalog, scene and prefab changes. Follow [agent coordination](../agent-coordination.md#shared-changes) for handoffs.

### Inventory command

From the game root, set the example directory to one extracted pack. Python 3.10+ is enough. The command leaves the report in memory.

```powershell
$pack = 'D:\Magician Sources\Extracted\Example Pack'
$json = python -B implementation/assets/inventory.py $pack
$result = $LASTEXITCODE
if (!$json) { throw 'Check the extracted directory and Python installation.' }
$report = ($json -join [Environment]::NewLine) | ConvertFrom-Json
$report.files | Group-Object review | Select-Object Count, Name
$report.files | Where-Object duplicate_of | Select-Object path, duplicate_of
$report.files | Where-Object clips | Select-Object path, skins, clips
$report.skipped
$report.errors
if ($result) { throw 'Some files could not be inventoried.' }
```

The scanner reads regular files, skips links and reparse points, and reports relative paths. It hashes files in chunks and flags identical bytes within this run. It reads GLB metadata up to 16 MiB, PNG header dimensions and the Audio Clip header. Keep skipped paths and manual review items visible. An archive, FBX, editable Blender scene or compressed sound needs a separate inspection. The scanner neither extracts nor executes content. Header checks cannot establish visual quality, successful import or permission to distribute.

## First batch

| First use | Pick from the incoming packs | Test before expanding |
| --- | --- | --- |
| M0 · representative files | Wall or block, paint bucket, seal face, rigged deer, mist sprite and hoof impact | Confirm world scale and facing, separate hit targets, one playable clip, transparent edges and a spatial warning. Use two rooms to check persistence once A is available. |
| M1 · player and road | Right-hand staff, left-hand Grimoire, sleeves, two sigil arcs, path, ledge, beam and movement sounds | Walk to the bench, crouch and jump. Check wall clearance and the cover at normal and reduced camera motion. |
| M2 · complete village | Facades, gate, artist’s bench, painting, statue, workshop, garden, mouse, potions, toy horse, Chroma cues and forest entrance | Run [V1–V6](../verification.md#first-integrated-route). Spare and kill the deer in separate profiles, then revisit and reload. |

Each role can cover a family of pieces. One bucket mesh serves the bench, workshop and garden through three surface bindings. One seal base serves three readable shapes. Keep their placement IDs separate. Reuse the same actor and rig across corruption, clearance, death and revival. The [encounter plan](../../.design/structure/encounters.md) sets the working cast. Role counts do not prescribe model or instance counts.

## Tracking files

| File | Update rule |
| --- | --- |
| [requirements.csv](requirements.csv) | One row per game role. Keep role_id stable. first_use means earliest planned use. Set plan to unreviewed, reuse, adapt, create, mixed or defer. A decision to create follows a real gap check. |
| [sources.csv](sources.csv) | One source_id per pack version and permission set. Record creator, public source reference, license, evidence reference, date checked, credit and notices. Use yes, no or unknown separately for public_files and game_distribution. Give exceptions separate rows. Record in-house origins too. |
| [bindings.csv](bindings.csv) | One row per role and selected component or variant. Join to both IDs. Record the source-relative file and SHA-256, preparation steps, catalog ID and revision when available, named clip or material slot, scene role and evidence link. Use several rows for one role or reuse a source across roles. |

Leave unknown catalog values empty until the Editor supplies them. Keep these planning keys separate from serialized game IDs. One clip embedded in a GLB may share its catalog ID with other clips. For generated effects, identify the authored definition and dependencies. Keep provenance for generated or edited work. Review permissions for the actual files proposed for Git and the actual files included in the package. The Windows export contains accessible runtime assets. Hold uncertain items outside both destinations pending review.

## Prepare and import

The following paths reflect engine `376b97e1`. Confirm the intended Editor build and use **Assets → Import** with the correct asset scope. Preserve originals and make runtime derivatives separately.

| Item | Preparation and check |
| --- | --- |
| Static geometry | Try **Import GLB…** on one self-contained binary glTF. Inspect meter scale, orientation, pivot, face normals, material slots and missing textures. Check the actual collider separately. Use **Import Static GLB Pack…** after representative pieces pass. |
| Characters and animation | Import a rigged GLB individually. Inspect bind pose, skeleton compatibility, named clips, loop seams, root movement and attachment points. Check contacts and collision against motion. Try one animal before converting the farm pack. |
| Materials and VFX | Keep the staff crystal, shaft aura, paint surface and seal face separately adjustable. Test gray and restored views. For **Import Particle Sprite…**, use a valid PNG up to 1024 pixels per side and 4 MiB. Check alpha, overdraw and cleanup on scene exit. Those limits apply to particle sprites. |
| UI and book | Keep diagrams, glyphs, masks and editable masters separate. Test the actual UI or material binding, including readability in grayscale, the two independent arcs and the floating book. Validate through [F](../engine/f-ui-and-accessibility.md). |
| Audio | Use **Import Audio Clip…** with a canonical 44-byte PCM WAV header, mono signed 16-bit samples at 16 kHz and up to 30 seconds. Check three theme loops, interruption and the quiet reunion separately from the effects. Preserve masters. Audition the full clip in Play. Test one-shot, held and loop cancellation with [I](../engine/i-audio-lifecycle.md). |
| Replacements | Use **Reimport GLB…** or **Reimport GLB Pack…** where applicable. Compare catalog identity and revision, clip names, slots, colliders and all consuming scenes. Preserve references and Editor-generated data. |

## Finish an intake pass

- Return a short report grouped by milestone. List usable files, conversions, missing pieces, permissions still open and the smallest next import. Distinguish missing files from an engine feature that needs proof.
- Check the actual binding after Save All, Stop and reopen. Stage and inspect dependencies, then run the [exported package](../build-and-export.md#package-verification). Confirm the selected material, clip or sound appears in its intended state. An unused catalog entry alone cannot demonstrate this.
- Record results in the [M0 log](../progress/M0.md#work-log) or the consuming milestone. Keep the tables focused on sources and reuse, with milestone status on the [board](../progress/README.md). Check attribution and notices again at [M8](../engine/m8-release.md).

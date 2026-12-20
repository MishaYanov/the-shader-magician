# Scene selection for test builds

Design proposal only. Keep one source project. Choose included chapters separately from the starting chapter in the game's export tool. Show a summary before staging.

| Preset | Included chapters | Start | Checks |
| --- | --- | --- | --- |
| Full campaign | All approved playable chapters | Colorless Valley | Ordinary progression and saves |
| Chapter test | Hollow Mountains | Sculptor's Cave | Terra pickup, three crossings, goat, reset |
| Transition test | Forgotten Forest and Hollow Mountains | Forest entrance | Forest exit, arrival, reload and Atlas return |

The last two presets require an approved, playable mountain scene. Until then show it as unavailable. For a test build use a new isolated save slot. Seed prior spells and progress in memory from a named test fixture. The mountain fixture grants Chroma and Textura and leaves Terra in the giant. Keep test fixtures out of release builds.

## Export behavior

1. Read the current project and journey configuration. Resolve chapter IDs to scene IDs. Require the start to be included. Keep existing IDs stable. Reject partial release builds.
2. Add required title variants, retry scenes, and any reachable ending scenes. Display additions and why each one is needed. Resolve scene assets, scripts, materials, animation references and LOD variants. Report missing dependencies before compiling.
3. Generate temporary project and journey manifests in staging. Use one selected route list for the script exits, Atlas, Continue and Reset. Hide unavailable Atlas destinations. At a missing next chapter, end the preview at the restored gate and offer return to menu. Never issue a scene request for an omitted ID.
4. Update the current two-region host assumptions before supporting chapter tests. Today the host rejects Forest as both the new game and forest ID, and the Valley passage script requests Forest directly. Keep the normal title startup and make Start Game honor the selected entrance.
5. Stage with the existing compiler, attach the game host and validate the actual package against the inclusion list. Check omitted content and unnecessary vegetation variants. Verify the source manifests and the normal save slot are unchanged.

## Acceptance

Run the three presets. Verify Start Game, death, reset, quit and Continue in each. Cross the two-region boundary in both directions, and check the last gate with its destination omitted. A missing dependency, unsupported start or partial release must fail before writing a distributable build.

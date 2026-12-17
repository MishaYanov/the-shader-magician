# M8 · Polish and release candidate

[Plan](README.md) · [Requirements](engine-requirements.md) · [Performance](../../.design/structure/performance.md) · [Assets](../../.design/structure/assets.md)

**Game lead and QA** · Planned · Depends on [M7](m7-menus-and-postgame.md), [J](j-host-parity.md)

Prepare a playable release candidate with evidence of completion, stable saves and measured performance. Publication is a separate decision.

## Implementation

1. Use the build from J. Record revisions, content manifest, supported hardware tested and known issues. Re-run affected checks on any replacement build.
2. Play the full route with new players. Record time by region, retries, confusion and missed cues. Compare with the [130-minute main route](../../.design/structure/world.md) and measure optional visits separately. Improve sightlines, feedback and control discoverability before adding guidance. Keep automatic puzzle hints out.
3. Review all eight transitions into restored states, seven forward level connections, camera changes, spell feedback, warnings and both endings. Check particle and audio cleanup, loop seams, the volume floor, low brightness, reduced motion and non-color alternatives.
4. Review redistribution rights per supplied asset, font, recording, texture and license notice before shipping. Keep raw materials with restricted redistribution outside the public tree. Check the final package for missing references, editor-only files, credentials, test saves and local paths.
5. Install the exact candidate in an isolated location. Verify first launch, quit, restart, both endings, restored-world Continue and a clean exit. Produce a versioned package and checksum for review.

## Acceptance checks

- [ ] A first-time player finishes on a peaceful route without a walkthrough. Every required puzzle can be solved at zero mana. Record where players hesitate.
- [ ] The same package handles an old valid save, a damaged test save and an empty profile without silently resetting progress.
- [ ] Review the slowest scenes and repeated travel against J. Publish only measured hardware claims. Document any remaining performance or accessibility limits.
- [ ] Provide the candidate checksum, dependency list, attribution record and reproduction steps for unresolved issues. No automatic public upload.
- [ ] Use the [scope freeze](../../.design/scope-freeze.md) to verify permanent swatches, the grayscale magician, returning sound, the pending canvas, personalized flower and peaceful post-game on the candidate.

## Handoff

Return the candidate, acceptance report and a clear release recommendation. Keep any unresolved progression, data-loss or missing-content failure visible.

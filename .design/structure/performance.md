# Player requirements and performance

[Design index](../README.md) · [Level travel](world.md#travel-between-levels) · [Next design passes](../next-steps.md)

## Hardware goal

Aim for smooth play on a modest PC with integrated graphics. Use low-poly models, small levels and reuse of shared resources. Measure the exported standalone Player separately from the Editor.

**Proposed first test.** Try a compatible integrated GPU and 8 GB of system RAM at 1280 × 720. Aim for steady 30 FPS across the full route, then try 60 FPS at 1920 × 1080. These are test targets. Publish minimum hardware only after measuring actual machines.

**Renderer constraint.** The current windowed Player checks for Vulkan 1.3, dynamic rendering, swapchain and presentation support. Compatible integrated GPUs are eligible. See the engine’s `crates/renderer/src/vulkan/device/selection.rs` for the device checks. Verify the target laptop and driver can start the game before testing frame rate.

## Keep the workload small

- Use the [loading screen](world.md#travel-between-levels) to release the outgoing level's resources and load the next. Retain campaign data and shared resources such as the magician, staff and Grimoire. A return visit can rebuild the earlier map from saved state.
- Share repeated meshes and materials. Try a small pool for frequently created objects such as spell projectiles. Reuse a slot only after clearing its previous owner, target and lifetime. Check that retries and teleports release unused objects.
- Measure the lake's reflections, the chase with every pursuer present, the bull and active flame grates, and the mirror run with both magicians visible. Small maps and low polygon counts alone cannot predict the cost of a frame.
- Preserve puzzle timing and input response at both target frame rates. In particular, check the Velora drop and synchronized mirror actions.

## Verification before publishing requirements

Record CPU, GPU, driver, RAM, resolution and build. Capture frame times, slow frames, peak memory and loading times. Repeat a level retry and a teleport loop to check for memory growth. Test the same routes in Editor Play for behavior. Use the exported Player for hardware recommendations.

# Implementing The Shader Magician

[Scope 1.0](../.design/scope-freeze.md) is frozen. Use the [production sequence](../.design/next-steps.md) for the early prototypes and village milestone.

**Start at the [progress board](progress/README.md).** Choose one assignment, open its brief and check the dependencies for acceptance. For the first playable review, aim for [M2 · Colorless Valley](engine/m2-valley.md). A player should be able to restore the village, leave and come back to the same deer.

| Question | Source of truth |
| --- | --- |
| What should the player experience? | [Game design](../.design/README.md) and the corresponding area brief |
| How do agents divide work and integrate the result? | [Agent coordination](agent-coordination.md) and [assignment template](agent-coordination.md#assignment-template) |
| Who owns a change and when does it take effect? | [Architecture](architecture.md) |
| Which values cross modules or survive a restart? | [Data contracts](data-contracts.md) |
| What must the engine demonstrate? | [Technical requirements](engine/engine-requirements.md) and [audit evidence](../.design/structure/engine-audit.md) |
| What do we need from incoming packs? | [Asset intake](assets/README.md) and [requirements by milestone](assets/requirements.csv) |
| How do I build, export and test a Windows package? | [Build and export](build-and-export.md) |
| How do we reproduce a result or observe a first-time player? | [Verification and playtesting](verification.md) |
| What counts as finished? | [Engine assignments A–J and playable milestones M0–M8](engine/README.md) |
| What is underway, waiting or verified? | [Game milestones](progress/README.md) and [engine dependencies](progress/dependencies.md) |
| Why did an interface change? What still fails? | [Decision log](progress/decisions.md) and [known issues](progress/known-issues.md) |

## First integration

1. Use [A](engine/a-gameplay-integration.md) to settle how project-owned rules reach every host. Input, targeting and audio fixtures can proceed independently.
2. [M0](progress/M0.md) adopts that route and establishes a repeatable build. [M1](progress/M1.md) gets the magician to the bench.
3. [M2](progress/M2.md) tests the first complete loop with movement, targeting, UI, sound, restoration and saves. Reuse its evidence and failure cases in later regions.

The roadmap assumes supplied assets for planning. Verify actual references in the catalog at integration. The architecture proposes an implementation and the data contracts specify observable behavior. Neither page claims the described runtime is already present. Use [AGENTS.md](../AGENTS.md) for the repository workflow.

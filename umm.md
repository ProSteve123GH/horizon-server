# Objective: Convert Horizon Server into a Truly Headless Minecraft Server

## Context

This repository is `ProSteve123GH/horizon-server`, a port of `horizon-rust/horizon`.

Version 0.0.1 has already been released and currently works. It provides a convenient standalone server experience, including automatic Minecraft game-file downloading/preparation, so users do not need to install or launch the Minecraft desktop client themselves.

The current implementation still depends on client-side and graphics-related libraries/runtime components, including WGPU and related dependencies.

The goal is to remove these dependencies and create a genuine headless Minecraft server while preserving the existing convenience, gameplay functionality, and user-facing experience.

The intended user experience remains:

```bash
./horizon-server
```

The user should not need to manually install Minecraft, configure a graphical environment, install a separate client, or manually launch multiple components.

## Primary objective

Create a dedicated server engine that runs the actual Minecraft gameplay simulation without requiring client-side graphics, windowing, rendering, audio, or input libraries.

The server must continue to use Horizon's existing gameplay implementation wherever possible. This is an architectural extraction/refactor, not a rewrite of Minecraft gameplay from scratch.

## Critical requirements

- Preserve the released 0.0.1 implementation as a stable reference.
- Do not break or replace the existing working server before the new implementation is proven.
- Do not falsely report the server as complete when only a skeleton or placeholder exists.
- Do not remove gameplay functionality merely to achieve a successful headless build.
- Do not introduce unnecessary duplicate gameplay implementations.
- Do not create massive unrelated refactors.
- Reuse existing upstream code, crates, abstractions, and gameplay systems wherever possible.
- Avoid scattered conditional compilation as a substitute for proper architectural separation.
- Keep changes incremental and reviewable.
- Prefer a series of small PRs/commits with clearly defined objectives.
- Do not release a new version until its functionality and validation have been demonstrated.

## Testing environment and resource constraints

You are authorized to test on my Pterodactyl test server, but **only by running/testing the `horizon-server` binary**.

The server has limited shared resources and actual Pterodactyl allocations/quotas. Current usage/limits:

- CPU: approximately 68% of the 100% vCPU allocation currently used/available as reported by the panel context.
- RAM: 527 MB used out of 1 GB.
- Storage: 6 GB used out of 10 GB.

Pterodactyl/container commands such as `df -h` may report fake or misleading host/container capacity (for example, 1 TB storage or more RAM than allocated). Do not trust those figures as the server's actual quota. Use the Pterodactyl allocation/limits and conservative resource assumptions.

### Server testing restrictions

- Only use the `horizon-server` binary on this Pterodactyl server for runtime testing.
- Do not build Rust projects, compile crates, run Cargo builds, run CI runners, or perform other heavy development/build work on this server.
- Do not install build toolchains or large dependencies there.
- Do not use the server as a general-purpose development machine.
- Keep runtime tests brief and resource-conscious.
- Avoid running multiple server instances simultaneously.
- Stop the test process cleanly after each test.
- Monitor resource usage and logs while testing.
- Do not overwrite or disrupt the existing working server installation/data. Use a separate test directory/config/world if needed.
- If the binary is not suitable for this environment, stop and report rather than attempting to work around the quota by compiling or installing additional tools.

The Linux x86_64 build has already been requested so you can perform your own local/CI-side build and validation without using the Pterodactyl server for compilation.

Android ARM64 builds are also being produced for my own device-side testing. Do not treat my Android testing as something you need to perform on the Pterodactyl server.

## Stage 1: Architecture and feasibility investigation

Do not immediately start a large code migration.

First investigate the current repository and upstream Horizon architecture.

Identify:

1. The current server entry point and startup flow.
2. The exact dependency chain introducing WGPU, Winit, graphics, audio, controller, and other client-specific libraries.
3. Which code is genuinely required for server-side gameplay.
4. Which modules are exclusively client-side.
5. Which modules contain mixed client and server responsibilities.
6. The existing dedicated-server implementation and tick-loop entry points.
7. The minimum set of modules required to initialize and run a real dedicated server.
8. Existing server functionality that must remain unchanged.
9. A practical extraction path that minimizes unnecessary changes to upstream gameplay.

Produce a dependency diagram and a migration plan with clearly defined milestones.

Do not claim a full headless architecture is achievable through feature flags alone unless you can demonstrate that.

## Stage 2: Establish a stable baseline

Before modifying the architecture:

- Verify the current 0.0.1 server works.
- Record its build commands and startup behavior.
- Record its existing functionality and test results.
- Preserve a reference branch or tag.
- Establish regression tests where practical.

The existing released server must remain recoverable.

## Stage 3: Dependency separation

Investigate and implement the smallest reasonable changes needed to make client-only dependencies optional or isolated.

The headless dependency graph must not include graphics, rendering, windowing, audio, or client input libraries.

Do not simply add a headless feature that still initializes the client runtime or depends on client modules.

Verify the actual dependency graph using Cargo commands and evidence.

## Stage 4: Extract reusable gameplay

Separate the server-side gameplay and simulation code from the graphical client runtime.

The headless engine must reuse Horizon's existing gameplay systems, including relevant:

- World simulation
- Tick loop
- Entity logic
- Player logic
- Blocks and interactions
- Chunk management
- Networking
- Commands
- Saving/loading

Preserve the client and integrated-server behavior as much as possible.

Avoid duplicating gameplay code between the client and headless engine.

## Stage 5: Implement the headless engine

Create a dedicated engine entry point or binary.

It must:

- Start without initializing graphics or windowing.
- Load required Minecraft data.
- Load/create a world.
- Initialize server networking.
- Initialize server-side gameplay.
- Run the actual tick loop.
- Support real player connections.
- Support actual gameplay.
- Save world data.
- Handle graceful shutdown.

A placeholder tick loop, empty server skeleton, or executable that only accepts connections is not considered completion.

## Stage 6: Integrate with the existing supervisor

Preserve the existing user-facing `horizon-server` functionality.

The supervisor should continue to manage:

- Automatic game-data downloading/preparation
- EULA handling
- Configuration
- World initialization
- Server startup
- Console interaction
- Logging
- Engine process management
- Graceful shutdown

The final user experience must remain as simple as possible:

```bash
./horizon-server
```

Internally, the supervisor may launch the new dedicated engine, but users should not have to manage the engine separately.

## Stage 7: Validation

Create and run actual validation for:

- Headless compilation
- Dependency auditing
- Startup without a graphical environment
- Automatic game-data preparation
- World creation
- World loading and saving
- Dedicated tick-loop execution
- Network connections
- Real player joining
- Gameplay interactions
- Graceful shutdown
- Existing supervisor regression

Use CI where possible.

Clearly distinguish tests that pass, tests that fail, tests that are unavailable, and tests that have not been executed.

## Working rules

Work incrementally.

At the end of each milestone:

1. Summarize the actual code changes.
2. Show the commands executed.
3. Report their real results.
4. Identify remaining blockers.
5. Explain the next milestone.
6. Wait for approval before beginning any exceptionally large architectural migration.

Do not automatically approve your own architectural decisions.

Do not merge incomplete work into the stable branch.

Do not create a release based on compile success alone.

## Definition of success

The project is complete only when the standalone server launches without graphical/client dependencies, automatically handles its required game files, runs the real Horizon gameplay engine and tick loop, allows Minecraft clients to join and play, saves worlds correctly, and retains the simple `./horizon-server` user experience.

Begin with Stage 1. Do not begin a multi-week rewrite before producing the architecture investigation and a concrete staged plan.

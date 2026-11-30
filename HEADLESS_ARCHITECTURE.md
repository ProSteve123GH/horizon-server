# Headless engine architecture contract (Stage 1)

This is the design record for the `headless-engine` branch, derived from read-only inventories of the
pinned upstream snapshot in `vendor/horizon/`. **No implementation is claimed by this document.**
Every line count and code reference below comes from inspected source, not a compiler result.

## Goal and hard constraints

- One `horizon-server` executable per target: `x86_64-unknown-linux-gnu` and
  `aarch64-linux-android` first; the other 11 targets stay deferred.
- The dedicated server must not link `wgpu`, `winit`, `naga`, audio, controllers, JNI, launcher or
  mod host. It must run the same Minecraft 26.3 simulation/protocol/world/commands as the working
  v0.0.1 server.
- No Mojang files are bundled; no prepared ZIP is embedded (the earlier bundling experiment was
  reverted). Prepared data stays an external, hash-verified cache.
- `server` stays untouched until both targets pass validation. No runtime or parity claim without
  evidence. Version 0.0.2 only after release criteria are met.

## Measured baseline

- Dedicated loop: 8 files, 5,888 lines (4,869 non-test), `Game::run_dedicated` at
  `game/interface/dedicated/mod.rs:1031`, `run_dedicated_inner` at `:1035`.
- `Game` is one 1,108-line struct (`game.rs:945-2053`). The dedicated files use 46 distinct fields
  (171 accesses) and 143 distinct methods (257 call sites), plus macro-expanded fields.
- Renderer coupling is at construction and shared types, not at direct draw calls:
  `Game::new` (`game.rs:10382-10411`), `start_game` (`game/runtime/loading_window.rs:281-344`),
  `Streaming`/`World`/`Settings`/`PackResources`/`UiState` fields.
- `entry::install_client_hooks()` (`entry.rs:252-430`) names `horizon_client_render::api_context`
  in every hook; `native_load_hooks` (`:164-198`) and `native_worldgen_hooks` (`:199-213`) also
  take `LoadReader`. These must be client-gated.
- Logical gameplay already defines small host traits (`horizon-gameplay/src/commands/host.rs:23-31`,
  `GM/host/mod.rs:13-33`, `GM/host/services.rs:42-165`); RenderAssets/ClientSession stay client-only.

## Headless `Server` host

A new, smaller struct — **not** a filtered `Game`. Its own state:

- `Watchdog` (5 fields), `ServerState` (19 fields), `Lists` (6 fields), `Recording` (5 fields),
  `Setup`, `Events` — all portable as-is from the dedicated files.
- `options` (resources path, dedicated args, spikes), `clock: FixedStep`, `dim`, `world_root`,
  `level`, `levels`, `level_shapes`, `spawn`, `world_biomes`.
- `lan: Option<LanHost>` retained as a unit (hub, guests, play state, anticheat, chat filter).
- Console/control: `console_broadcast`, `rcon_source`, `chat_capture`, `admin_feedback`,
  `command_source`, `fns`, `control`.
- Tick/autosave: `server_tick_deadline`, `ticks_until_autosave`, `adv`, entity count stores.

Narrow read hooks replace mixed client-shaped structs:

- `res`/`pack` → registry, item data, biomes, behaviours, overlay; never the render asset table.
- `ui` → `rules()`, `difficulty()`, `dispatcher()`; never chat screen/HUD state.
- `settings` → `view_distance()`/`simulation_distance()` (already mirrored in `ServerState.view`).
- `adv` → advancement tree/stats only; `resident_entities` → `entity_count_view()` only.
- `streaming`/`world` → headless-safe port of worker pool and server level data, without renderer.

Do not port `player`, `serving`, `window`, `renderer`, `frame_graph`, `view_frustum`, `clipboard`,
`camera_type`, `entity_vertices` or any GUI/audio field.

## Dedicated-only entry sequence

1. `holder::enter()` → `LaunchArguments::for_command()` → `Options::validate()` → `holder::acquire()`
   (`entry.rs:26-48`).
2. Install platform providers before the engine starts, exactly as the proven seam does
   (`src/engine.rs:20-62` on `server`): `prepare_main()` (skip on Android), `install_seal`,
   `mod_api::__private::initialize()`, `install_platform` with profiler callbacks.
3. Portable startup steps from `entry::start()`: environment capture, allocator, chat filter,
   telemetry/crash callbacks, lang, spans, server log home, logging with `side="server"`,
   startup progress, empty load callback, `raise_open_file_limit`, `native_enchantment_hooks`.
4. **Skip** `install_client_hooks`, `native_load_hooks`, `native_worldgen_hooks`, pad glyph,
   gamepad/options UI registration, and any wgpu/winit use.
5. Dedicated preflight (`dedicated/mod.rs:422-541`), block-contact hooks, helper threads, signals,
   resource check, datafix, mod install with empty inventory, code install, engine seal, command
   registration, `Audio::silent()`, headless world start, `Server::run_dedicated()`.

## Implementation order (each step leaves the current `--dedicated` path working)

1. Move standalone containers/free functions: `Watchdog`, `ServerState`, `Lists`, `Events`, `Setup`,
   `missing_mods`, `biome_regions`, properties helpers. No `Game` dependency.
2. Introduce the narrow hooks and a headless-safe `Streaming`/`World` boundary. This is the
   dependency-graph prerequisite; do it before moving loop code.
3. Move `status.rs` and `management.rs` onto `Server` (hub + hooks + property store).
4. Move console/command handling and `transfer.rs` (guest state + save methods).
5. Move `report.rs` behind a trait with a no-op implementation, so a first working headless build
   need not link the perf capture stack.
6. Relocate the tick core and lifecycle/save tail; make `Game` a thin client wrapper over the same
   server core; then drop `Game` from the dedicated path.
7. Remove graphics dependencies from the client crates, make the CI graphics audit blocking, build
   both targets, validate, then bump to 0.0.2.

## Validation gate (no claims before this)

- Host tests, no-mod audit, zero-graphics audit, `cargo check --features engine-headless`.
- Linux x86_64: native `--version`/`--help`, fresh-dir start, commands, graceful stop, vanilla client
  where feasible.
- Android ARM64: pinned NDK build, ELF/architecture/artifact audits, owner-run tablet/phone plan.
- Only after both pass: version bump, checksums, release notes with validation levels.

## Milestone reached (2026-11-30): graphics-free executable skeleton

CI run `46361080555` on this branch built **two** executables with
`--no-default-features --features engine-headless`:

- `horizon-server-headless-x86_64-unknown-linux-gnu` — ELF64 x86-64, 1,530,329-byte artifact,
  `--version` printed `horizon-server 0.0.1 (Minecraft 26.3)`, `--help` succeeded.
- `horizon-server-headless-aarch64-linux-android` — ELF64 AArch64, Android 28, NDK r28c,
  1,432,755-byte artifact.

Both jobs audited `cargo tree --features engine-headless -i <crate>` and reported
`verified: headless ... graph has no wgpu/winit/naga`. This is a **build/audit result only**:
`horizon_headless::entry::run` currently fails loudly with `headless engine loop is not ported yet`.
It is not a running server, not a parity result, and not a release. The remaining work is the
dedicated tick loop and renderer-coupled module split described above.

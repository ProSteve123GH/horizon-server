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

## Remaining port backlog (file-level, measured)

The following is the exact work left before `entry::run` can start a real server. Each item is
derived from the two read-only inventories and the CI results above; none is implemented.

1. `vendor/horizon/crates/horizon-client/src/game/interface/dedicated/mod.rs` (3,272 lines)
   and siblings `management.rs` (980), `report.rs` (670), `transfer.rs` (405), `status.rs` (250),
   `missing_mods.rs` (167), `events.rs` (86), `biome_regions.rs` (58): move the 4,869 non-test code
   lines into `horizon-headless`, replacing `impl Game` with `impl Server`.
2. `vendor/horizon/crates/horizon-client/src/game.rs:945-2053`: build the smaller `Server` struct
   from the 38 portable fields identified in the inventory; leave the 8 render/UI fields behind and
   route them through the `hooks` traits already added to `horizon-headless`.
3. `vendor/horizon/crates/horizon-client-render/src/{streaming.rs,world.rs,settings.rs,chunk.rs,
   containers.rs,datapack.rs,effects.rs,light.rs,lod.rs,packs.rs}`: move the server-side half of
   these data-only modules into a portable crate. This is the prerequisite for step 1: the current
   `Streaming` and `World` types force `horizon-client-render` (and thus wgpu/winit) into the graph.
4. `vendor/horizon/crates/horizon-client/src/game/world/levels.rs`, `autosave.rs`,
   `server_lifecycle/mod.rs`, `world_update.rs`, `initial_spawn.rs`, `server_travel.rs` plus
   `game.rs:4385` (`tick`) and `:4403` (`tick_world`): port the tick/lifecycle tail. This is the
   actual engine surface and is far larger than the 8 dedicated files.
5. `vendor/horizon/crates/horizon-client/src/entry.rs:26-48,92-250`: replace the client entry with
   the dedicated-only sequence in the "Dedicated-only entry sequence" section above; keep the
   `horizon-headless::entry` startup validation already implemented.
6. Re-run `cargo check --no-default-features --features engine-headless`, the two-target builds
   (`headless-linux-x86_64`, `headless-android-arm64`), the zero-graphics audits, and only then
   runtime/tablet validation. Version 0.0.2 is gated on that evidence.

Attempted shortcut that is **ruled out by CI**: the generated renderer shim on `headless-server`
produced 357, then 62, then 1,108 compiler errors (`E0599` 418, `E0609` 225, `E0061` 181) because
the remaining code calls the real renderer API (388 distinct `wgpu::` paths across 162 files).
Another shim iteration cannot close this gap; steps 1-5 are required.

## Explicit type-check evidence (2026-11-30)

CI run `46364275863`, job `headless-linux-x86_64`, step `Type-check the headless engine feature`
ran `cargo check --locked --no-default-features --features engine-headless` and finished in 38.62s
with no errors. The same job then built the release binary in 1m39s and passed the zero-graphics
audit. This confirms the graphics-free **skeleton** type-checks; `entry::run` still fails loudly
with `headless engine loop is not ported yet`, so it is not a running server.

## Console/lifecycle evidence (2026-11-30)

CI run `46368499972`, job `headless-linux-x86_64`, verified:
- fresh directory without `eula.txt`: exit 2, no EULA file written;
- explicit `eula=true` plus piped `stop`: console thread ran, printed `Saving players` and
  `Saving worlds`, and the process exited with the explicit `gameplay loop is not ported yet`
  diagnostic. The zero-graphics audit still passed.

This is a portable lifecycle shell, not a Minecraft server: there is no world, network listener,
tick loop or vanilla client. The remaining port backlog above is unchanged.

## Planning provenance

The headless-engine planning and architecture direction recorded in this document came from
planning with **engineering-capable GPT 6**. Implementation, CI changes and the evidence recorded
here were produced by the OpenCode agent on branch `headless-engine`; no runtime or release claim
is implied by this attribution.

## Stage 4 slice 1 (2026-11-30): dedicated console commands

`horizon-headless/src/console.rs` ports `DedicatedServer.handleConsoleInputs`'s own commands:
`stop`, `save-all`, `save-on`/`save-off`, `list [uuids]`, `op`/`deop`, `whitelist on|off|list|reload|add|remove`,
`ban`, `ban-ip`, `pardon`, `pardon-ip`, `banlist`, `kick`, `say`, `help`. Game/network side effects go
through a narrow `ConsoleHost` trait (kick, save, sync-ops, game-command dispatch, online players).

CI run `46510260816`: 20/20 crate tests pass, both headless targets build with zero graphics deps, and
the Linux smoke test shows `Stopping the server`, `Saving players`, `Saving worlds` after a piped
`stop`. This is a real console, not a game: the tick loop, world and network are still unported, and
`entry::run` still ends with `headless gameplay loop is not ported yet`.

Note on strings: the vendored `vendor/horizon/AGENTS.md` requires translation keys for user-facing
game strings. This new crate has no lang/Text dependency yet, so console replies are vanilla's plain
en_us text and `ConsoleHost` is the seam through which a translating host can render them. This
reading is recorded so it can be revisited when the crate takes a text dependency.

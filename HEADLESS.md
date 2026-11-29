# Headless server work — status and evidence

**Goal:** ship `horizon-server` 0.0.2 with no client graphics components (`wgpu`, `winit`, `naga`,
renderer/window/input code) in the shipped build graph, while preserving the working Android ARM64
server behaviour that produced v0.0.1.

**Status on branch `headless-server`: NOT ACHIEVED — but the dependency-graph part of stage 4 is
now proven.** CI run `46275831572`, job `headless-graph-audit`, reports `absent: wgpu`,
`absent: winit`, `absent: naga` and `no graphics packages found in engine-headless graph` for
`cargo tree --features engine-headless`. The experimental root feature `engine-headless` and the
`gfx` feature boundaries in the vendored client/client-lib crates are in place. **The code does not
yet compile under that feature**: 139 renderer modules are re-exported through `client_lib.rs`,
114 of them are referenced elsewhere, 76 of 151 local client-lib modules import them, and the
logical server needs 13 renderer modules with no headless implementation (`save.rs` alone
references 20 of them). Two data-only modules (`fast_hash`, `random_source`) now have headless
implementations in `vendor/horizon/crates/horizon-client/src/headless_compat.rs`; the remaining
modules still need data-only replacements or call-site gating. A transitive-closure measurement of
the modules the logical server needs reaches **122 of the 139** renderer re-exports; **16** of those
contain real graphics code (`gfx`, `graphics`, `font`-adjacent UI, `particles`, `streaming` helpers,
etc.). The renderer itself uses **388 distinct `wgpu::` API paths across 162 source files**, so
local stub crates are not a viable shortcut either. That is why this is a crate-level port, not a
shim-sized change. This document records the evidence and the work remaining before a 0.0.2
release can be claimed. No acceptance criterion has been weakened and no runtime claim is made.

## Verified evidence (read-only inspection, no builds run)

| Fact | Evidence |
|---|---|
| `wgpu`, `winit`, `naga` are unconditional dependencies in three crates | `vendor/horizon/crates/horizon-client/Cargo.toml:63-64,78`; `horizon-client-lib/Cargo.toml:62-64,75`; `horizon-client-render/Cargo.toml:50,66-67` |
| `--no-default-features` only removes audio/controllers extras | `horizon-client/Cargo.toml:136-168`; no `gfx`/`headless` feature exists |
| The dedicated server is `impl Game` methods, not a standalone loop | `vendor/horizon/crates/horizon-client/src/game/interface/dedicated/mod.rs:422` (`preflight`), `:1031` (`run_dedicated`), `:1035` (`run_dedicated_inner`), `:1489` (tick loop); 5,888 lines across 8 files |
| `Game` is one all-in-one struct with renderer/window fields | `vendor/horizon/crates/horizon-client/src/game.rs:945-2053` (1,108 lines), including `window: Option<Arc<Window>>` at `:1153` and `renderer: Option<Renderer>` at `:1156` |
| The entry seam names render/input crates directly | `vendor/horizon/crates/horizon-client/src/entry.rs:114,117,128`, `:172-416` (`horizon_client_render::api_context` 15 times) |
| Graphics references are widespread in client code | 100 files under `crates/horizon-client/src` reference `wgpu`/`winit`/`naga`; 79 files use `winit::keyboard::KeyCode` |
| `horizon-gameplay` is not a server entry point | `vendor/horizon/crates/horizon-gameplay/src/dedicated.rs:1-2` plus `dedicated/report.rs` (pure console parsers only; no run/start/config/tick/network) |
| The renderer crate cannot be stubbed cheaply | `vendor/horizon/crates/horizon-client-render/src` contains 331,098 lines of Rust; `client_lib.rs:25-44` re-exports 100+ of its modules |
| Upstream itself schedules this work for later | `vendor/horizon/docs/server.md:419-428` ("headless engine comes after perf-ticks-2"), `:1013` (out/next); `docs/layers.md:89-92` (`horizon-gameplay` still pending) |
| The canonical upstream repository is no longer reachable | `git ls-remote https://github.com/horizon-rust/horizon.git HEAD` → `Repository not found` (404); no newer headless split can be pulled |

## Why the simple options do not work

1. **Feature flag on `engine`:** impossible as written — the three crates declare graphics deps
   unconditionally and the modularity is absent (one `Game` struct).
2. **Use `horizon_gameplay::dedicated`:** it has no server lifecycle at all; it is a console-command
   parser namespace. Building a server on it means inventing the lifecycle, not wiring one up.
3. **Stub `wgpu`/`winit`/`naga`:** the renderer crate has 331k lines using those APIs, and the
   client/lib re-export surface is 100+ modules. Stubs would have to implement the real graphics
   API, which is equivalent to reimplementing the renderer.
4. **Skip client resource loading only:** that saves startup time/RAM (upstream already gates some
   of it for non-clients: `game/runtime/resource_load.rs:52-66,179,563-566`) but does not remove a
   single dependency from the build graph.

## What is already true about the shipped v0.0.1 binary

- The internal engine mode calls `entry::{prepare,start}` directly and never calls
  `horizon_game::main()`, so **no wasmtime / horizon-mod-host / horizon-mod-wasm** is present; CI
  audits this (`server-arm64.yml` "Audit that no mod runtime entered the shipped graph").
- Audio and controllers are optional and off in the server build (`--no-default-features`);
  `cpal`/`gilrs` are absent from `Cargo.lock`.
- The dedicated path creates no window or GPU device at runtime; the graphics crates are linked but
  dormant. This is the owner-approved interim deviation recorded in `PROGRESS.md` and
  `DECISIONS_NEEDED.md`.

None of these facts removes `wgpu`/`winit`/`naga` from the compiled graph, which is the outstanding
requirement.

## Staged plan to reach 0.0.2

Each stage must keep the tablet/phone server working and end with a real device retest. No stage is
complete on a successful compile alone (`TASK.md` §8).

1. **Tracking gate (this PR):** add a CI job that reports every graphics package reachable from the
   shipped `--features engine` graph. It is expected to fail until the work below lands; it is
   non-blocking while the refactor is in progress.
2. **Split the logical server host:** move `Game::run_dedicated`, `ServerState`, `Setup`, console,
   levels and LAN hub into a new headless crate that does not own `Game`'s window/render fields.
   This is the upstream plan in `docs/server.md:419-428`; it is the bulk of the work.
3. **Gate the client entry:** put window/render/input hooks in `entry.rs:252-430` behind a `client`
   feature; add a dedicated-only startup path owning signals, logging, properties/EULA and mod hooks.
4. **Make graphics dependencies optional** only after (2) and (3) leave no graphics type references
   in the headless crate graph: `wgpu`/`winit`/`naga` become optional in the three client crates,
   and `cargo tree --features engine -i wgpu|winit|naga` must find nothing.
5. **Validate 0.0.2:** host tests, no-mod audit, zero-graphics audit, ARM64 cross-build, fresh
   tablet/phone first run, vanilla client join, world save/restart, datapacks, graceful stop; then
   bump the version and publish checksums. Until then the release stays v0.0.1.

## What a reviewer should check in this PR

- `git diff` contains no claim that headless removal is finished and no release/version bump.
- `.github/workflows/headless-audit.yml` reports the current graphics packages from CI.
- This document's evidence can be checked against the pinned vendored source at the paths listed.

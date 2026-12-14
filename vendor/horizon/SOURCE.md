# Source snapshot provenance — `vendor/horizon/`

This directory is a **source-only reference snapshot** of canonical upstream
[`horizon-rust/horizon`](https://github.com/horizon-rust/horizon) at the pinned commit recorded
below. It is kept in this standalone `horizon-server` product repository purely as an
architecture/protocol/parity reference. Nothing here was built, tested, run or modified by the
snapshot process, and no game content is bundled.

> **Completeness status (updated 2026-12-14):** this tree is a **complete mirror of every
> git-tracked file** in the pinned upstream commit `6113247b` — all **13,486** tracked paths are
> present at their exact upstream-relative paths, plus this `SOURCE.md` (**13,486** files on disk;
> upstream's `CLAUDE.md` is a symlink to `AGENTS.md`). Size on disk: **233M**. It contains **no
> Mojang content**. See **section 9** for the current verification results. Sections 2–4 and 8 below
> record the *initial* `a02b2838` snapshot process and are kept as historical record.

## 1. Exact provenance

| Field | Value |
| --- | --- |
| Repository URL | `https://github.com/horizon-rust/horizon` |
| Git transport used | HTTPS (`https://github.com/horizon-rust/horizon.git`) |
| Pinned commit | `6113247bad165b00a2d100cfc366f3be13e42bf8` |
| Commit subject | `fix(mods): return typed refusals for registry reads on the section host (#22392)` |
| Commit date | `2026-12-13` |
| Default branch | `main` |
| License | LGPL-3.0 — preserved verbatim in `LICENSE` and `THIRD_PARTY_NOTICES.md` |

This is the second pin of this snapshot: the tree was originally taken at
`a02b2838d34f4c99726cca349ec0b4d62c5c8fa5` (2026-11-21, sections 2–4 and 8) and re-synced to
`6113247b` (2026-12-13, ~2,519 commits later). The live upstream repository may be newer than this
pin; do not assume this tree is current.

The local reference checkout `/root/horizon-upstream` named in the repository instructions no longer
exists, so the snapshot was fetched fresh from GitHub.

## 2. Retrieval commands (exact)

*Historical record: this describes the original `a02b2838` snapshot process. Current pin, counts and
size are in section 9.*

The canonical codeload tarball endpoint was attempted first and failed with `curl: (28) SSL
connection timeout` after repeated retries:

```sh
curl -fL --retry 3 --connect-timeout 20 \
  -o /root/scratch/horizon-upstream-a02b2838.tar.gz \
  "https://codeload.github.com/horizon-rust/horizon/tar.gz/a02b2838d34f4c99726cca349ec0b4d62c5c8fa5"
```

Retrieval therefore used the GitHub HTTP git transport with a blobless partial clone and sparse
checkout (only ~150 MiB of working tree instead of the full ~871 MiB repository):

```sh
mkdir -p /root/scratch/upstream
cd /root/scratch/upstream
git init -q
git remote add origin https://github.com/horizon-rust/horizon.git
git fetch --depth 1 --filter=blob:none origin \
  a02b2838d34f4c99726cca349ec0b4d62c5c8fa5
git rev-parse FETCH_HEAD   # -> a02b2838d34f4c99726cca349ec0b4d62c5c8fa5

git sparse-checkout init --no-cone
cat > .git/info/sparse-checkout <<'EOF'
/.cargo/**
/crates/**
/third_party/**
/tools/**
/docs/layers.md
/docs/server.md
/docs/hosting.md
/docs/api/server.md
/docs/api/**
EOF
git checkout FETCH_HEAD

# Keep only the four requested docs files (the initial broad /docs/api/** pattern
# was narrowed after checkout).
find docs -type f \
  ! -path docs/layers.md ! -path docs/server.md \
  ! -path docs/hosting.md ! -path docs/api/server.md -delete
find docs -type d -empty -delete

# Root files requested by the snapshot specification.
for f in LICENSE THIRD_PARTY_NOTICES.md Cargo.toml Cargo.lock research-lock.json; do
  git show "FETCH_HEAD:$f" > "$f"
done
```

Copy into this repository, followed by binary-artifact pruning (all files containing NUL bytes
were removed except the UTF-16 XML source file
`third_party/libmimalloc-sys/c_src/mimalloc/v3/src/prim/windows/etw.man`, which is text):

```sh
cd /root/scratch/upstream
cp -a .cargo crates third_party tools docs /root/horizon-server/vendor/horizon/
cp -a LICENSE THIRD_PARTY_NOTICES.md Cargo.toml Cargo.lock research-lock.json \
  /root/horizon-server/vendor/horizon/
```

No `cargo`, `rustc`, build, test or clippy command was run. No commit was made; the files are left
for the integration lead to review.

## 3. Included paths

*Historical record of the original `a02b2838` snapshot; current numbers are in section 9.
Initial snapshot only — superseded by section 9, which made the tree complete.*

- `LICENSE`, `THIRD_PARTY_NOTICES.md` (upstream attribution and licence text)
- `Cargo.toml`, `Cargo.lock`
- `.cargo/config.toml`
- `research-lock.json`
- all of `crates/`
- all of `third_party/`
- all of `tools/` (source only)
- `docs/layers.md`, `docs/server.md`, `docs/hosting.md`, `docs/api/server.md`
- this `SOURCE.md`

## 4. Excluded paths and artifacts

*Historical record of the original `a02b2838` snapshot; current numbers are in section 9.
Initial snapshot only — superseded by section 9. The only artifacts still excluded are those
listed below that are not part of upstream's tracked tree (`.git/`, `.local/`, `target/`, `*.jar`,
`horizon-data.bin`, `engine-data.zip`); all other upstream-tracked paths are now present.*

The following were never copied or were removed from the snapshot:

- `.git/`, `.local/`, `target/`, `.claude/`, CI workflow metadata and other repository meta
  outside the include list
- `*.jar`, `*.bin`, `*.class`, `*.so`, `*.dll`, `*.exe`
- Mojang / game content, generated resource folders, prepared data (`horizon-data.bin`),
  `engine-data.zip`, real player or world data
- all binary assets/fixtures were initially removed (`.png`, `.ttf`, `.nbt`, `.hzperf`, `.tar.xz`,
  `.hmod`, `.hpack`, `.hshader`, `.zip`, `.jpg`, `.webp`, `.ico`, `.icns`). The upstream-source-
  controlled subset was subsequently restored for buildability — see section 8.

`third_party/libmimalloc-sys/c_src/mimalloc/v3/src/prim/windows/etw.man` is retained: it is a
UTF-16 encoded XML source file, not a binary artifact.

## 5. Version pins recorded by this snapshot

- **Minecraft version: `26.3`** — `research-lock.json` (`minecraft.version`) and
  `crates/horizon-core/src/version.rs` (`VERSION_ID`, `VANILLA_VERSION`).
- **Protocol version: `777`** — `crates/horizon-core/src/version.rs:9`
  (`pub const PROTOCOL_VERSION: i32 = 777;`).
- **Data pack format: `121`** — `crates/horizon-core/src/version.rs:15`
  (`pub const DATA_PACK_FORMAT: (i64, i64) = (121, 0);`).
- Related pins from the same source: `DATA_VERSION = 5023`, `RESOURCE_PACK_FORMAT = (97, 1)`,
  `JAVA_VERSION = 25`, `STABLE = true`. `research-lock.json` additionally pins the 26.3 manifest
  SHA-1, accepted manifest/asset-index SHA-1 lists, client/server JAR SHA-1 values and Java 25
  runtime manifests (metadata only — no JARs or runtimes are included).

## 6. No Mojang content

**No Mojang content is included in this snapshot.** There are no game or server JARs, no assets,
no decompiled source, no generated resource folders, no `.local/` directory, no prepared data
(`horizon-data.bin`), no `engine-data.zip`, and no real player or world data. `research-lock.json`
contains only official endpoint metadata and checksums; the `horizon-server` product is required
to download and verify its inputs from official endpoints at runtime.

## 7. Attribution

All copied source remains the work of the upstream `horizon-rust/horizon` contributors and is
licensed under LGPL-3.0. Upstream `LICENSE`, `THIRD_PARTY_NOTICES.md`, in-file copyright headers
and `LICENSES/`-style attribution were preserved where present in the included paths. `SOURCE.md`
is the only file added by the snapshot process.

## 8. Restored git-tracked binary fixtures (buildability)

*Historical record: this describes the original `a02b2838` snapshot process. Current pin, counts and
size are in section 9.*

The initial snapshot pruned every git-tracked binary file, which left it a reference tree rather
than a build tree: vendored Rust sources pull in fonts, sprites, SDK archives and test fixtures
with `include_bytes!`. To make the snapshot buildable, **212 git-tracked binary files** were
restored byte-for-byte from the pinned commit's git object store (blobless partial clone at
`/root/scratch/upstream`, `FETCH_HEAD` = `a02b2838d34f4c99726cca349ec0b4d62c5c8fa5`) into their
exact upstream-relative paths. Every restored blob was verified against the upstream tree OID;
all 212 matched. Categories restored:

- fonts: 14 `.ttf` files under `crates/horizon-theme/fonts/`
- UI/controller/icon sprites and documentation media: 158 `.png`, 16 `.webp`, 7 `.jpg`,
  `.ico`/`.icns` under `crates/`, `docs/media/`, `launcher/` and `packaging/`
- test data: 5 `.nbt`, 2 `.hzperf`, `.hmod`/`.hpack`/`.hshader` under `crates/` and `tests/`
- SDK/tooling archives: 4 `.tar.xz` under `crates/horizon-mod-package/src/sdk/` and
  `tools/ci/vendor/pyyaml-6.0.3.zip`

**No Mojang content is included.** No `*.jar`, `horizon-data.bin`, `engine-data.zip`, `.local/`,
`target/`, `.git/` or downloaded game resource was restored — none of these exist in the upstream
commit's tracked tree. All restored files are upstream's own source-controlled fixtures (licensed
under the project's LGPL-3.0 / third-party notices). The two `include_str!` text fixtures
(`docs/modpacks/atm10-mods.csv` and `docs/parity/random-chance-seeded.jsonl`) previously noted as
out of scope were subsequently restored with the full tracked tree in section 9.

## 9. Full tracked-tree completeness and verification

The tree is a complete mirror of every git-tracked path in the pinned upstream commit, so
upstream's root `Cargo.toml` workspace members (e.g. `docs/modding/examples`, `benchmarks`,
`launcher`, `packaging`, `tests`, `xtask`, `mods`) all have their manifests present.

Method (repeated for each sync): list the pinned commit's tracked paths with
`git ls-tree -r --name-only <commit>`, materialise any missing path byte-for-byte from the partial
clone's object store with `git cat-file --batch` (never overwriting an existing path), and then
hash-verify every regular file against the upstream tree OIDs. `CLAUDE.md` is a symlink to
`AGENTS.md` upstream and is not counted as a regular file.

### Current sync (2026-12-14) — `6113247b`

Re-synced from the previous pin `a02b2838d34f4c99726cca349ec0b4d62c5c8fa5` (2026-11-21) to
`6113247bad165b00a2d100cfc366f3be13e42bf8` (2026-12-13), about 2,519 commits later. Every upstream
regular file was byte-verified against the upstream tree OIDs (`git hash-object` vs tree OID) by
the sync process: **all matched, 0 mismatches**.

| Check | Previous pin (`a02b2838`) | Current pin (`6113247b`) |
| --- | --- | --- |
| Upstream tracked paths | 11,691 | 13,486 |
| Files on disk under `vendor/horizon` | 11,692 (tracked + `SOURCE.md`) | 13,486 (13,485 tracked regular files + `SOURCE.md`; `CLAUDE.md` is a symlink) |
| `du -sh vendor/horizon` | 203M | 233M |
| Byte-level hash verification of every regular file | — | all matched upstream tree OIDs |
| `*.jar` / `horizon-data.bin` / `engine-data.zip` present | none | none |
| `.local/` / `target/` / `.git/` under `vendor/horizon` | none | none |

The previous numeric rows (11,691 tracked paths, 11,692 files, 203M) were measured at the old pin
and remain in this table only as the historical comparison column.

**No Mojang content is included:** no game/server JARs, assets, decompiled source, generated
resource folders, `.local/`, prepared data (`horizon-data.bin`), `engine-data.zip`, or real
player/world data — none of these exist in the upstream commit's tracked tree. All content remains
upstream's LGPL-3.0 source-controlled material. No build/test/clippy was run for this sync.

## 10. Downstream patch for the Android ARM64 CLI (horizon-server)

`horizon-server` re-execs itself with a private flag and enters the dedicated game loop through
`horizon_client::entry::prepare()`/`start()`. The vendor tree is patched only where Termux's
filesystem cannot provide advisory file locks. Each patched site is marked with the inline comment
`horizon-server patch (android):` so it can be found and re-checked after every upstream sync.

### Still applied: Termux advisory-lock workarounds (6 files, 11 marked sites)

| File | Function / site |
| --- | --- |
| `crates/horizon-client-render/src/logging.rs` | `open_latest` (skip `try_lock`) |
| `crates/horizon-client/src/save.rs` | `SessionLock::acquire` `try_lock`/`unlock` no-ops; `is_locked` returns false |
| `crates/horizon-client-render/src/packs/cache.rs` | skip `lock_shared` (line 335), `try_lock` loop (line 398) and `lock` (line 429) |
| `crates/horizon-mod-package/src/locks.rs` | `locked` (skip the OS lock) |
| `crates/horizon-mod-package/src/install_lock.rs` | skip the OS lock |
| `crates/horizon-client/src/mod_content/root_lifetime.rs` | `lock_shared_from` (skip `lock_shared` and the `unlock`/`try_lock` mark clearing); `lock_exclusive` (skip `try_lock`) |

The lock files are still created and the guards still carry/close them; only the unsupported OS lock
call is omitted. Desktop behavior is unchanged. Evidence: a real tablet run (2026-11-24,
`crash-2026-11-24_16.32.29-server.txt`) showed
`could not open .../logs/latest.log: try_lock() not supported`, and a later run reached world
loading and failed with `<world> is already open in another instance` from
`save.rs::SessionLock::acquire`.

### Now obsolete: four earlier patches superseded by upstream Android support

Upstream now handles Android itself in these places, so the patches were dropped when re-syncing
to `6113247b`:

- `crates/horizon-mod-package/src/lib.rs` — `target_os = "android"` added to the `holder` /
  `local_control` cfg gates.
- `crates/horizon-mod-package/src/local_control/unix.rs` — `SO_PEERCRED` peer credentials extended
  to Android.
- `crates/horizon-client-input/src/keybinds.rs` — winit scancode import/call gated off on Android.
- `crates/horizon-client/src/game/runtime/window_handler.rs` — winit modifier supplement gated off
  on Android.

No mod runtime is added by any patch: `horizon-mod-host`/wasmtime remain absent from the
dependency graph.

### Known lock sites intentionally left unpatched

Found by an independent review of every advisory-lock call in the tree. Neither is reachable from
the `horizon-server` product, so neither is patched:

| File | Site | Why not patched |
| --- | --- | --- |
| `crates/horizon-mod-package/src/sdk.rs` | `unpack` → `lock(into, std::fs::File::try_lock)` (line 865); `lock` itself is `#[cfg(feature = "prebuilt")]` | The `prebuilt` feature is not enabled for this product (`horizon-mod-package = { default-features = false }`, features `index`, `junction`, `runtime-process`), so the code is not compiled in. |
| `crates/horizon-server/src/supervisor.rs` | `lock(dir)` → `file.try_lock()` (line 64) | Upstream's own supervisor crate; this product's `horizon-server` is a separate root crate and does not depend on vendored `crates/horizon-server`. |

The remaining reachable lock sites in the linked client crates are the patched ones in the table
above, including `crates/horizon-client/src/mod_content/root_lifetime.rs`.

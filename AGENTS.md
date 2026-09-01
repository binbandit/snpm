# AGENTS.md

This is the primary context file for autonomous coding agents working in the `snpm` repository.

## Project Snapshot

`snpm` is a Rust-native, pnpm-style package manager with workspace-aware dependency install, lockfile-driven caching, strict script policy controls, and command parity for common package-manager workflows.

The implementation is split by role:

- `snpm-cli`: command-line parsing (Clap), command dispatch, and console UX.
- `snpm-core`: package/config resolution, store and linker internals, lockfile/integrity handling, registry/auth, workspace logic, lifecycle policies, and all install/build operation surfaces.
- `snpm-semver`: npm-compatible semantic version parsing and constraint resolution.
- `snpm-switch`: helper binary for loading the correct `snpm` runtime when a project declares a pinned `packageManager` version.

## Workspace and Build

- Workspace: `snpm-core`, `snpm-cli`, `snpm-semver`, `snpm-switch`.
- `cargo build --workspace`
- `cargo test --workspace` (or `cargo test --package <name>`)
- `cargo fmt --all`
- `cargo clippy --all-targets --all-features`
- `cargo install --path snpm-cli --force`

## CLI Command Surface (`snpm`)

Top-level commands in `snpm-cli/src/cli.rs`:

- `install` (`--offline`, `--prefer-offline`, `--prod`/`-P`, `--ignore-scripts`, `--shamefully-hoist`)
- `add` (`--global`, `-g` / workspace filtering supported)
- `remove` (`--global`, `-g` / workspace filtering supported)
- `run` (lazy install when stale)
- `exec` (lazy install when stale)
- `init`
- `ci` (`--offline`, `--prefer-offline`, `--ignore-scripts`)
- `dlx` (`--offline`, `--prefer-offline`)
- `upgrade` (alias `update`; `--latest` rewrites manifest ranges to each dependency's newest published version, beyond the current constraint)
- `outdated` (shows current/wanted/latest columns; `--json` for machine-readable output)
- `licenses`
- `link`
- `list`
- `login`
- `logout`
- `config`
- `pack`
- `publish`
- `rebuild`
- `patch` (`edit`, `commit`, `remove`, `list`)
- `clean`
- `audit` (`--fix` reports advisories with patched versions available and how to apply them; it does not mutate the manifest)
- `why`
- `store` (`status`, `prune`, `path`)
- `unlink`
- `node` (`install`, `uninstall`, `use`, `list`, `ls-remote`, `current`, `which`, `alias`, `unalias`, `default`, `exec`, `run`, `env`) — nvm-style Node version manager
- Hidden internal: `completions` (for shell completion generation)

CLI compatibility behavior:

- `snpm run`/`snpx`/`pnpx` mapping is handled through argv rewriting in `snpm-cli/src/main.rs`.
- Unknown top-level subcommands are interpreted as package scripts, effectively enabling `snpm <script> ...` fallback for package.json scripts.

## `snpm-core` Module and API Layout

Public module exports in `snpm-core/src/lib.rs`:

- `config`, `cache`, `registry`, `protocols`
- `project`, `workspace`
- `resolve`, `lockfile`, `store`, `linker`
- `operations` (install, run, dlx, add/remove/rebuild logic, auth, audit, patch, publish, etc.)
- `node` (Node.js download/install, alias and current-version pointers, project pin discovery, shell init, and the bin-dir helper used by run/exec/lifecycle to auto-switch)
- `lifecycle`, `console`, `http`
- Re-exported types: `SnpmConfig`, `HoistingMode`, `LinkBackend`, `OfflineMode`, `SnpmError`, `Project`, `Workspace`

## Runtime / Data Flow

1. `snpm` parses CLI args, applies multicall aliases if needed, and dispatches to a command handler.
2. `SnpmConfig::from_env()` builds config from:
   - `SNPM_HOME` and platform dirs
   - environment variables
   - `.snpmrc`, `.npmrc`, `.pnpmrc` from home and ancestor directories.
3. Command handlers resolve project/workspace from CWD, including workspace discovery (`snpm-workspace.yaml`, `pnpm-workspace.yaml`, and `package.json.workspaces`).
4. Install-like commands build `InstallOptions` and route into `snpm-core::operations`.
5. Resolver computes/loads dependency graph and lockfile inputs.
6. Store layer ensures tarballs are materialized into cache and extracted with `.snpm_complete` markers.
7. Linker builds `node_modules/.snpm` virtual store and root links (`link_dir` / symlink/copy/back-end behavior).
8. Root linking converges `node_modules` to the resolved graph: stale root links that point into a snpm virtual store (removed/dev-omitted packages) are pruned along with their dangling `.bin` launchers; entries from `snpm link`, `file:`/`link:` deps, and workspace cross-links are never touched.
9. Integrity markers are computed and written; hot-path checks use them to short-circuit install work.
10. Lifecycle scripts run according to policy (`SNPM_ALLOW_SCRIPTS` and workspace overrides).

## Workspace, Catalogs, Overrides, and Filtering

- Workspace discovery supports `snpm-workspace.yaml`, `pnpm-workspace.yaml`, and `package.json` workspaces.
- Additional catalogs and overrides:
  - `snpm-catalog.yaml`
  - `snpm-overrides.yaml`
- Workspace config supports:
  - `onlyBuiltDependencies`
  - `ignoredBuiltDependencies`
  - optional workspace-level `hoisting`
  - `overrides` and `patchedDependencies` (pnpm 10 moved these out of the root manifest)
  - `tasks`: dependency-ordered, concurrent `snpm run -r <script>`. A task name is a
    script name; `dependsOn` takes `^name` (that task in each workspace dependency) or a
    bare `name` (same project). A task with no entry defaults to `^<own name>`; an entry
    that omits `dependsOn` depends on nothing. A task starts as soon as its own
    dependencies finish, so independent work overlaps. Without a `tasks` section the run
    stays sequential.
- Many commands support workspace fan-out and selector filtering:
  - `--recursive`
  - `--filter`
  - `--filter-prod`

## Lockfile and Integrity

- Lockfile path: `snpm-lock.yaml`.
- Schema version currently supported: `1`.
- Root entries store `requested` plus `version`/`optional` metadata, and `package` when the entry is an npm alias (edge name differs from the resolved package).
- Package entries include name/version/tarball/integrity/dependencies/optionalDependencies/peerDependencies/bundledDependencies/hasBin. `optionalDependencies` names the subset of `dependencies` declared optional, so a lockfile-driven install can still tell a missing optional dependency from a missing required one: a package reached only through optional edges is skipped with a warning when it cannot be fetched, and one reached by any required edge still fails the install. Packages are keyed by their *resolved* identity (`real-name@version`); alias names live only on edges.
- Peer ranges are persisted so `SNPM_STRICT_PEERS` validation also works for graphs rebuilt from the lockfile, not just cold resolves.
- A binary sidecar (`snpm-lock.bin`, format v4, postcard-encoded) is written beside the YAML for fast loads; it embeds a SHA-256 of the YAML and falls back to YAML parsing on any mismatch. A sidecar that exists but fails to decode (stale hash, older format version) is rewritten after the YAML parse, so a format bump costs one slow read rather than every read.
- Lockfile writes occur for install-plan paths where `include_dev = true`; production-only paths skip dev resolution and avoid writing dev-inclusive lockfile updates.
- Integrity file: `node_modules/.snpm-integrity` at project root and per-project in workspace installs.
- Hot install path validates cached install state against lockfile-derived integrity.

## Data Paths and Layout

If `SNPM_HOME` is set:

- cache: `<SNPM_HOME>/cache`
- data: `<SNPM_HOME>/data`

Otherwise:

- cache/data: platform `directories` equivalents (for macOS data path is `~/Library/Application Support/io.snpm.snpm` via `directories`).

Derived data directories from `SnpmConfig`:

- packages: `<data_dir>/packages`
- metadata: `<data_dir>/metadata`
- global installs: `<data_dir>/global`
- global bins: `<data_dir>/bin`
- package cache layout: `<packages>/<name_with_/__sanitized>/<version>`
- Node.js versions: `<data_dir>/node/versions/<vX.Y.Z>/`
- Node aliases: `<data_dir>/node/aliases/<name>` (plain-text alias → version)
- Node current pointer: `<data_dir>/node/current` (plain-text active version)
- Node release-index cache: `<cache_dir>/node/index.json` (6h TTL)

Packages are materialized project-locally (in `<root>/.snpm`) instead of in the shared global virtual store when they are not global-store-safe: patched packages, packages whose lifecycle scripts are allowlisted, and `file:`-sourced packages.

Packages with **required peer dependencies** get peer-specialized shared entries. A shared global-store entry has nothing above it in the module tree, so Node's upward resolution walk for a peer (`react-dom` → `react`) would dead-end in `<data_dir>/virtual-store`. Each required peer is resolved to a concrete version — the root-declared version if it satisfies the range, otherwise the highest satisfying installed version (the same version the hoisted layout would bind) — then symlinked *inside* the entry's own `node_modules` and folded into the entry hash. So `react-dom + react@18` and `react-dom + react@17` get distinct shared entries, and the package can be shared across projects while staying runnable. Only a genuinely missing peer forces project-local materialization. (Fully distinct per-consumer peer bindings would require node duplication and are a separate change.) Locality propagates to dependents (a package depending on — or peer-resolving to — a project-local package is itself project-local) and is folded into the install layout hash, so a node_modules produced by an older build self-heals on the next `snpm install`.

Global installs are a managed snpm project at `<data_dir>/global`: its `package.json` dependencies are the globally installed packages, and `snpm add -g` / `snpm remove -g` run the standard install pipeline against it (full dependency tree, lockfile, virtual store, hot path). Each installed package's bins are linked flat into `<data_dir>/bin` (the directory users put on PATH); removal prunes launchers whose targets vanished. `snpm list -g` reads the managed manifest.

## Config and Auth Sources

Environment keys currently in use:

- `SNPM_HOME`
- `SNPM_ALLOW_SCRIPTS` (`--ignore-scripts` overrides it: nothing runs, dependency or root project)
- `SNPM_MIN_PACKAGE_AGE_DAYS`
- `SNPM_MIN_PACKAGE_CACHE_AGE_DAYS`
- `SNPM_HOIST`
- `SNPM_LINK_BACKEND`
- `SNPM_STRICT_PEERS`
- `SNPM_FROZEN_LOCKFILE`
- `SNPM_RETRY_MIN_TIMEOUT_MS` (retry floor in milliseconds; the defaults mirror pnpm - 10s for
  tarballs, 500ms for metadata - which is right for an interactive install but slow for CI that
  would rather fail fast)
- `SNPM_REGISTRY_CONCURRENCY`
- `SNPM_EXTRACTION_CONCURRENCY` (concurrent tarball extractions; the useful value is a property of the filesystem, so the core-count default is a guess on anything unlike a local SSD)
- `SNPM_DOWNLOAD_CONCURRENCY` (concurrent tarball downloads; registries throttle above ~32)
- `SNPM_VERBOSE`
- `SNPM_LOG_FILE`
- `SNPM_NODE_AUTO` (set to `0`/`false`/`off` to disable Node auto-switch in `run`/`exec`/lifecycle scripts)
- `SNPM_NODE_AUTO_INSTALL` (set to `0` to fail rather than download a missing pinned Node version)
- `SNPM_NODE_BIN_OVERRIDE` (explicit Node `bin/` dir to prepend; used by `snpm node run` and exposed for callers)
- `SNPM_NODE_DISTRO_URL` (override the default `https://nodejs.org/dist` source)
- `SNPM_NODE_SKIP_CHECKSUM` (skip SHASUMS256.txt verification when installing Node — for diagnostics only)
- `SNPM_REMOTE_CACHE_URL` (base URL of a remote side-effects cache, e.g. `https://cache.example.com/snpm`; GET on restore + PUT on save)
- `SNPM_REMOTE_CACHE_TOKEN` (bearer token sent as `Authorization: Bearer <token>` on remote-cache requests; optional)
- `SNPM_REMOTE_CACHE_READ_ONLY` (`1`/`true` to read from the remote cache but never PUT — useful for CI consumers that should not pollute a shared cache)
- `NPM_CONFIG_REGISTRY` / `npm_config_registry`
- `NPM_CONFIG__AUTH` / `npm_config__auth`
- `NODE_AUTH_TOKEN` / `NPM_TOKEN` / `SNPM_AUTH_TOKEN`
- `NPM_CONFIG_ALWAYS_AUTH` / `npm_config_always_auth` / `SNPM_ALWAYS_AUTH`
- `npm_config_save_exact` / `npm_config_save_prefix` (also `.npmrc` `save-exact` / `save-prefix`): control the range `snpm add` writes for a bare add. `save-exact` (or `snpm add -E`) pins the exact resolved version; `save-prefix` sets the prefix otherwise (defaults to `^`). `snpm add --save-prefix <p>` overrides per-invocation. Explicit specs (`snpm add pkg@~1.2.0`) are always preserved verbatim.

RC file parsing (`.snpmrc`, `.npmrc`, `.pnpmrc`) is currently home-first then ancestor-ascending, with later files overriding earlier values. Recognized RC keys include `registry`, scoped `@scope:registry`, auth tokens, `always-auth`, `save-exact`, `save-prefix`, and `snpm-hoist`.

Auth persistence is written to:
- `~/.snpmrc` (or fallback to local `.snpmrc` if home dirs unavailable).

## Registry / Protocol Support

- `npm` (default registry and scoped registries, npm-style metadata flow)
- `jsr` (adapted through npm-compatible metadata path)
- `file`
- `git`

## Operation Highlights

- Script policy is conservative by default:
  - dependency lifecycle scripts run only when allowlisted by env/workspace policy
  - root project scripts still run with `--run`/install script stages in the expected lifecycle sequence (`preinstall`, `install`, `postinstall`, `prepare`).
- `run`/`exec` can skip install with `--skip-install`.
- `link` supports local/project linking and global symlink flows.
- `store status/path/prune` expose cache health and cleanup hooks.
- `snpm-switch` is a separate binary intended for pin-aware launcher behavior and is not the primary CLI path for package operations.
- `snpm node` manages Node.js versions (downloads from `nodejs.org/dist`, verifies SHASUMS256.txt) and pins via `.node-version`, `.nvmrc`, or `engines.node` (exact versions, partials like `20`, and ranges all match installed versions). `snpm run`/`snpm exec` prepend the matching Node `bin/` directory to `PATH` automatically and download a missing pinned version on demand; `SNPM_NODE_AUTO_INSTALL=0` makes an unsatisfied pin a hard error instead. Lifecycle scripts use the offline pin lookup only. The release-index cache is served stale when the network is down. `snpm node env --shell <sh>` emits a hook for interactive `cd` auto-switching.

## Install Performance

Run `just bench` before and after any install-path change. The suite gives each
manager its own project directory, clears the tarball blob cache and `.snpm`
alongside `node_modules`, and puts teardown in hyperfine `--prepare` so it times
the install rather than the `rm -rf`. Getting any of those wrong flatters or
penalises snpm by more than most optimisations are worth.

Where a cold install goes, measured on the benchmark fixture (288 packages,
74.6 MB compressed, 305.6 MB and 18,383 files extracted) on APFS:

| phase | cost |
| --- | --- |
| extract into `packages/` | ~1480 ms |
| network + blob write (overlapped) | ~634 ms |
| materialize into `virtual-store/` | ~257 ms |
| link `node_modules` | ~221 ms |

Isolate a phase by clearing only part of the state: clearing `node_modules` and
`.snpm` measures linking, additionally clearing `virtual-store` adds
materialization, and additionally clearing `packages/` and the tarball cache
gives a true cold install.

Extraction is at the filesystem's floor — the same 288 tarballs cost ~1487 ms to
unpack with the best thread count achievable outside snpm. It is bound by file
creation, not decompression, so the following were measured and rejected:

- **libdeflate instead of flate2/zlib-rs** — 1.58x faster at raw gunzip, but
  gunzip is only 0.32 s of CPU across the whole fixture and it is already spread
  over every extraction thread.
- **Tuning extraction concurrency** (4 through 64) — flat end to end, because
  extraction overlaps with downloads and the cap rarely binds.
- **Raising the file-descriptor limit** — a 256-descriptor limit costs nothing;
  the CDN is slower at 64 parallel downloads than at 16.
- **Streaming download into extraction** — the per-package overlap is worth
  ~0.3 s on the largest package only, below run-to-run noise.
- **Skipping mtime/permission syscalls** — 2-5%, and it changes file metadata
  that build tools may observe.

The remaining gap to bun on cold install is close to the cost of the isolated
layout itself (materialize + link), which bun's default hoisted `node_modules`
does not pay. Warm and hot installs, where that work is already done, are where
the layout pays for itself.

## Code Style / Operating Notes

- Keep implementations straightforward and readable.
- Avoid unsafe and macro-heavy abstractions.
- Prefer explicit names and obvious control flow for maintainability.
- Add comments only where non-obvious behavior needs context.

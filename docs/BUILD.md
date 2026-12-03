# Build and packaging

## Prerequisites

| Tool | Version | Notes |
| --- | --- | --- |
| Node.js | 22.12 or newer | `.npmrc` sets `engine-strict`, so an older Node fails `npm ci` instead of warning |
| Rust | stable, MSRV 1.89 | `rustup default stable`; MSVC toolchain on Windows |
| rustfmt, clippy | matching the toolchain | `rustup component add rustfmt clippy` |
| WebView2 Runtime | Evergreen | Required to run the app on Windows; present on current installs |
| Linux headers | see below | Only needed to build the shell, not the core crate |
| Chromium | fetched by Playwright | `npx playwright install chromium` |

Linux system packages for the Tauri shell (Debian/Ubuntu names):

```bash
sudo apt-get install -y --no-install-recommends \
  libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libssl-dev \
  pkg-config build-essential
```

Windows needs Visual Studio Build Tools with the "Desktop development with
C++" workload (MSVC and the Windows SDK). No NSIS or WiX install is required:
Tauri fetches its own bundler tooling on the first `tauri build`.

## Development

```bash
npm ci
npm run tauri dev
```

`tauri dev` starts Vite on port 1420 (`strictPort`, because `devUrl` in
`tauri.conf.json` points at it) and then the shell.

For interface work, or on a machine without a Rust toolchain:

```bash
npm run dev            # http://localhost:1420
```

This runs the real screens against the in-memory demo catalog. The dev server
binds to every interface so it can also be opened from a container or another
device on the network; only the invented demo data is served.

## Two build paths

The workspace has two members, and they have very different requirements.

**Core crate only — no GTK, no WebKit, no frontend build:**

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --all-targets --locked -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --locked
```

**Whole workspace — needs the platform dependencies and a built `dist/`:**

```bash
npm ci
npm run build          # required first: generate_context! embeds ../dist
cargo clippy --manifest-path src-tauri/Cargo.toml --workspace --all-targets --locked -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --workspace --locked
```

Skipping `npm run build` on a clean checkout is the most common local failure:
`tauri::generate_context!` reads `frontendDist` at compile time and `dist/` is
not in git.

### Low-memory machines

The application crate links WebKit and GTK; a debug build of that dependency
graph can exceed 2 GiB of RAM. On a small machine or container:

```bash
CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 RUSTFLAGS="-C debuginfo=0" \
  cargo test --manifest-path src-tauri/Cargo.toml --workspace --jobs 1
```

`[profile.dev]` already sets `debug = 0` for the same reason. The core crate
alone builds comfortably in under 1 GiB.

## Frontend checks

```bash
npm run format:check
npm run typecheck
npm run lint
npm test
npm run test:coverage
npm run check:locales
npm run check:version
npm run check:contracts
npm run build && npm run check:bundle
```

`check:bundle` reads `dist/`, so it must run after a build. The budgets are
700 KiB of JavaScript, 80 KiB of CSS and 900 KiB in total.

## End-to-end

```bash
npx playwright install chromium
npm run test:e2e
```

Playwright starts the dev server itself and drives the browser demo. On a
container with a small `/dev/shm` the config already passes
`--disable-dev-shm-usage`.

## Installers

```bash
npm run tauri build
```

Output lands under `src-tauri/target/release/bundle/`:

| Platform | Artifacts |
| --- | --- |
| Windows | `nsis/TextDrop_<version>_x64-setup.exe`, `msi/TextDrop_<version>_x64_en-US.msi` |
| Linux | `appimage/TextDrop_<version>_amd64.AppImage`, `deb/TextDrop_<version>_amd64.deb` |

`bundle.targets` is `all`, so a local build produces every format the host can
make. CI restricts the list per platform (see [RELEASE.md](RELEASE.md)).

The release profile is `panic = "abort"`, `lto = true`, `codegen-units = 1`,
`opt-level = "s"` and `strip = true`.

Artifacts are **not code-signed**. Windows SmartScreen and macOS Gatekeeper
will warn; see the signing section of [RELEASE.md](RELEASE.md).

## Version bump

The version is declared in four places and must agree:

```bash
# package.json, src-tauri/tauri.conf.json,
# src-tauri/Cargo.toml, src-tauri/catalog/Cargo.toml
npm run check:version
```

Update all four, refresh `Cargo.lock` with `cargo check`, then run the checker
before tagging. The release workflow refuses a tag that disagrees with
`package.json`.

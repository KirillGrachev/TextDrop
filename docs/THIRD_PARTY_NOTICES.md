# Third-party notices

TextDrop itself is MIT licensed ([LICENSE](../LICENSE)). The components below
are distributed under their own terms. Versions are pinned by
`src-tauri/Cargo.lock` and `package-lock.json`; the licence metadata comes from
each package's manifest, not from the lockfiles.

## Shipped Rust components

| Component | Version | Licence |
| --- | --- | --- |
| `tauri`, `tauri-plugin-clipboard-manager` | 2.13, 2.5 | Apache-2.0 OR MIT |
| `rusqlite`, `libsqlite3-sys` | 0.43, 0.40 | MIT |
| SQLite (bundled amalgamation) | see `libsqlite3-sys` | Public domain |
| `scraper`, `ego-tree` | 0.29, 0.11 | ISC |
| `selectors`, `cssparser` | 0.41, 0.38 | MPL-2.0 |
| `html5ever` | 0.40 | MIT OR Apache-2.0 |
| `reqwest` | 0.12 | MIT OR Apache-2.0 |
| `rustls` | 0.23 | Apache-2.0 OR ISC OR MIT |
| `ring` | 0.17 | Apache-2.0 AND ISC |
| `webpki-roots` | 1.0 | CDLA-Permissive-2.0 |
| `arboard` | 3.7 | MIT OR Apache-2.0 |
| `clipboard-win`, `error-code` (Windows) | 5.4, 3.4 | BSL-1.0 |
| `brotli` | 9.1 | BSD-3-Clause AND MIT |
| `tokio` | 1.54 | MIT |
| `serde`, `serde_json`, `thiserror` | 1.0, 1.0, 2.0 | MIT OR Apache-2.0 |
| `tracing`, `tracing-subscriber` | 0.1, 0.3 | MIT |

`selectors` and `cssparser` are Mozilla Public License 2.0. MPL-2.0 is a
file-level copyleft: the obligation is to make the source of those files
available, which the upstream crates already do. They are used unmodified as
registry dependencies, so no additional source offer is required for this
application. `deny.toml` allows MPL-2.0 explicitly for that reason.

`webpki-roots` redistributes the Mozilla root certificate programme as data
under the Community Data License Agreement, Permissive 2.0.

SQLite is compiled from source through the `bundled` feature, so the shipped
SQLite version is fixed by the lockfile rather than by the host distribution.

## Shipped frontend components

| Component | Version | Licence |
| --- | --- | --- |
| `react`, `react-dom` | 19.3 | MIT |
| `@tauri-apps/api` | 2.12 | Apache-2.0 OR MIT |
| `@tauri-apps/plugin-clipboard-manager` | 2.5 | MIT OR Apache-2.0 |
| `@tanstack/react-query` | 5.105 | MIT |
| `zustand` | 5.0 | MIT |
| `i18next`, `react-i18next` | 26.7, 17.1 | MIT |
| `react-router-dom` | 7.18 | MIT |
| `lucide-react` | 0.546 | ISC |
| `motion` | 12.43 | MIT |
| `sonner` | 2.0 | MIT |
| `clsx`, `tailwind-merge` | 2.1, 3.7 | MIT |
| `tailwindcss` | 4.3 | MIT |

## Fonts

No font files are shipped. The interface names Inter and JetBrains Mono in its
font stacks and falls back to the system UI and monospace fonts when they are
not installed. Nothing is fetched from a font CDN.

## Development-only components

Not part of the shipped application: TypeScript, Vite, Vitest, Testing Library,
jsdom, ESLint, Prettier (MIT), Playwright (Apache-2.0), the Tauri CLI
(Apache-2.0 OR MIT), `tempfile` (MIT OR Apache-2.0) and the Rust toolchain.

## Platform components

- **Microsoft Edge WebView2 Runtime** (Windows) is required to render the
  interface. It is distributed by Microsoft under its own terms, is not part of
  this repository, and is not embedded in the installer.
- **WebKitGTK 4.1** (Linux) is provided by the distribution and is not
  redistributed here.
- **NSIS** and **WiX** produce the Windows installers through Tauri. NSIS is
  zlib/libpng licensed; WiX is MS-RL. Neither tool is redistributed in this
  repository; their license texts ship with the tooling Tauri fetches at build
  time.

## Seeded content

The starter collection is parsed at run time from the public listing of
`valoranttextart.com`. That content belongs to its authors and is **not**
redistributed in this repository or in any release artifact. The only upstream
material stored here is one captured browse page kept as a parser test fixture
(`src-tauri/catalog/tests/fixtures/`), marked as vendored in `.gitattributes`.

The browser demo fixtures in `src/api/demo/fixtures.ts` are invented for this
repository and contain no upstream content.

## Generating a full inventory

The tables above list the components a redistributor is most likely to need.
For a complete, version-exact inventory of a specific build:

```bash
cargo install cargo-about        # or: cargo license
cargo about generate about.hbs   # from src-tauri/
npx license-checker --production
```

Include the licence texts of every package you ship, and re-run the inventory
whenever the lockfiles change.

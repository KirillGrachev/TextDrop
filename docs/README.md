<p align="center">
  <img src="../src-tauri/icons/128x128.png" width="96" height="96" alt="TextDrop icon">
</p>

<h1 align="center">TextDrop</h1>

<p align="center">
  <b>A local catalog of text art, one click away from your game chat.</b><br>
  Search, copy and collect ASCII art. Rust and SQLite behind a React interface, no server and no account.
</p>

<p align="center">
  <img alt="CI" src="https://github.com/KirillGrachev/TextDrop/actions/workflows/ci.yml/badge.svg">
  <img alt="CodeQL" src="https://github.com/KirillGrachev/TextDrop/actions/workflows/codeql.yml/badge.svg">
  <img alt="Tauri 2" src="https://img.shields.io/badge/Tauri-2-24c8db?style=flat-square&logo=tauri&logoColor=white">
  <img alt="React 19" src="https://img.shields.io/badge/React-19-61dafb?style=flat-square&logo=react&logoColor=111">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-stable-b7410e?style=flat-square&logo=rust&logoColor=white">
  <img alt="MIT license" src="https://img.shields.io/badge/license-MIT-3a3a3a?style=flat-square">
</p>

---

> [!NOTE]
> **Status: 0.2.0, pre-release.** The catalog, search, favourites, copying, the
> add/edit form, export and import, the age gate, the settings screen and the
> first-run seed are implemented and covered by 65 Rust tests, 102 frontend
> tests and an 18-step browser flow. Installers are built by CI but are not
> code-signed, and the macOS bundle has never been run on a Mac. Read
> [COMPATIBILITY.md](COMPATIBILITY.md) before relying on a build.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="screenshots/catalog-dark.png">
  <img alt="TextDrop catalog: category chips, ordering and a grid of art cards" src="screenshots/catalog-light.png">
</picture>

## Why

Text art lives in forum threads and screenshots. Finding one mid-match means
alt-tabbing to a browser, scrolling a page of images, and retyping something
that a game chat will mangle anyway.

TextDrop keeps the collection on your machine and treats the chat as the
target format:

| Browser thread                        | TextDrop                                            |
| ------------------------------------- | --------------------------------------------------- |
| scroll and squint at screenshots      | searchable local catalog with category chips        |
| copy a picture, retype the characters | one click writes the text to the clipboard          |
| line breaks eaten by the chat         | the payload is joined into chat-safe single spaces  |
| your own art in a notes file          | your own art in the same catalog, marked as local   |

## Features

- **Catalog.** Search by title, author or text, filter by category, favourites
  or your own work, order by popularity, recency or title, and page through the
  results with a visible "from–to of total". Every filter lives in the URL, so
  a view can be reloaded, linked or reached with the back button.
- **One-click copy.** The clipboard receives a chat-safe payload: lines are
  joined with single spaces, because game chats eat line breaks. The card
  still renders the art line by line and the text stays selectable, so a locked
  clipboard is not a dead end. Every copy bumps a local counter.
- **Favourites.** A heart on the card and in the catalog rail; the mark is
  stored per work and survives a refresh from the source.
- **Your own art.** An add form with a live preview, category selection, inline
  category creation, an adults-only flag, character counters, a duplicate
  warning and a draft that survives a closed window. The same form edits and
  deletes your own work; seeded work is never overwritten.
- **Portable collection.** Export the catalog to a JSON document and import it
  on another machine from Settings; merging keeps the larger local counter.
- **First-run seeding.** On an empty catalog TextDrop fetches the public
  listing once, in the background, with a progress overlay. Repeat runs are
  idempotent upserts and can be triggered from Settings.
- **18+ gate.** Adult content is hidden until an age is confirmed. The
  confirmation is session-only: a restart re-arms the gate.
- **Settings screen** with the interface preferences (light, dark and system
  schemes, Russian and English, animations), collection transfer and the log
  directory. The first run follows the OS language. About keeps the credits.
- **Keyboard.** Ctrl/Cmd+K focuses the search: the hero field on Home, the
  catalog field from any other screen.
- **Frameless window** with a custom title bar, a splash that avoids the empty
  WebView flash, and an error boundary that keeps the rest of the app alive
  when one screen fails.
- **Browser demo mode.** `npm run dev` runs the real screens against an
  in-memory catalog, with no Rust toolchain and no network.

## Stack

| Layer      | Choice                                                             |
| ---------- | ------------------------------------------------------------------ |
| Shell      | Tauri 2.13, frameless window, clipboard plugin only                |
| Core       | Rust, `textdrop-catalog` crate: rusqlite 0.43 (bundled SQLite), scraper, reqwest with rustls |
| Interface  | React 19, TypeScript 5.8, Vite 7, Tailwind 4, TanStack Query 5, Zustand 5, react-i18next |
| Storage    | One SQLite file in the application data directory, WAL, versioned schema |
| Tests      | `cargo test`, Vitest 5 + Testing Library, Playwright (Chromium)      |
| Supply     | Dependabot, CodeQL, dependency review, OSV Scanner, cargo-audit, cargo-deny |

## Getting started

Requirements: Node.js 22.12+, Rust stable (MSRV 1.89) and the Tauri 2 platform
dependencies. Windows needs the WebView2 Runtime; Linux needs
`libwebkit2gtk-4.1-dev`. Exact package lists and the installer build are in
[BUILD.md](BUILD.md).

```bash
npm ci
npm run tauri dev
```

Without a Rust toolchain, or to look at the interface quickly:

```bash
npm run dev            # http://localhost:1420, in-memory demo catalog
```

The demo catalog is invented for this repository. It is not the upstream
collection, and nothing you add there is written to disk.

## Checks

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

cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog

npx playwright install chromium
npm run test:e2e
```

The core crate commands need no GTK, no WebKit and no frontend build. Use
`--workspace` instead of `-p textdrop-catalog` to check the shell as well; that
path does need the platform dependencies and a built `dist/`.

Current numbers: 65 Rust tests, 102 frontend tests in 18 files, 18 end-to-end
steps, coverage 83.9% statements / 74.3% branches over the logic layers, and a
629 KiB script bundle against a 700 KiB budget. Details and the manual
checklist are in [TESTING.md](TESTING.md).

## Project layout

| Path                            | Responsibility                                                    |
| ------------------------------- | ----------------------------------------------------------------- |
| `src/api/`                      | Typed IPC adapter, DTO contract, error normalization, demo backend |
| `src/features/`                 | Screens: home, catalog, art card, add/edit, settings, about      |
| `src/components/`               | Shared UI: cards, chips, modal, error boundary, title bar          |
| `src/hooks/`, `src/store/`      | Query hooks, seed subscription, theme, persisted settings          |
| `src/locales/`                  | Russian and English dictionaries                                   |
| `src-tauri/catalog/`            | Tauri-free core: SQLite storage, migrations, source client, parser |
| `src-tauri/src/commands/`       | Thin Tauri commands: validation and a call into the core           |
| `src-tauri/src/state.rs`        | Catalog handle and the single seeding slot                         |
| `e2e/`                          | Playwright flow against the browser demo                           |
| `scripts/`                      | Version, locale, contract and bundle-size checkers                 |
| `docs/`                         | Architecture, build, testing, release and policy documents         |

## Documentation

Full index: [INDEX.md](INDEX.md).

- [Architecture](ARCHITECTURE.md)
- [Build and packaging](BUILD.md)
- [Testing](TESTING.md)
- [Release process](RELEASE.md)
- [Compatibility](COMPATIBILITY.md)
- [Troubleshooting](TROUBLESHOOTING.md)
- [Privacy](PRIVACY.md)
- [Third-party notices](THIRD_PARTY_NOTICES.md)
- [Changelog](CHANGELOG.md)

## Contributing and support

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request; all
participation is covered by the [Code of Conduct](CODE_OF_CONDUCT.md).
Use [SUPPORT.md](SUPPORT.md) for questions and [SECURITY.md](../SECURITY.md)
for vulnerabilities — never a public issue with an exploit.

## License

MIT. See [LICENSE](../LICENSE). Third-party components are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
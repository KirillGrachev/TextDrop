# Testing

## What runs where

| Suite | Command | Scope |
| --- | --- | --- |
| Rust core | `cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog` | 47 tests: storage, migrations, parser, HTTP policy, seed pipeline |
| Rust workspace | `cargo test --manifest-path src-tauri/Cargo.toml --workspace` | The same plus the shell; needs platform deps and a built `dist/` |
| Frontend unit | `npm test` | 57 tests in 12 files: API bridge, demo backend, store, hooks, components, catalog screen |
| Coverage | `npm run test:coverage` | v8 coverage with thresholds over `src/{api,lib,hooks,store}` |
| End-to-end | `npm run test:e2e` | 10 Playwright steps against the browser demo |
| Consistency | `npm run check:locales`, `check:version`, `check:contracts`, `check:bundle` | Dictionary parity, version agreement, IPC parity, bundle budget |

CI runs all of them: the frontend job, a fast `core` job with no WebView, the
full workspace on Ubuntu and Windows, and the Playwright job. See
`.github/workflows/ci.yml`.

## Rust

```bash
cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog
cargo clippy --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
```

The core crate is Tauri-free, so this needs no GTK, no WebKit and no frontend
build. It is the fast signal for a backend change.

What the tests pin down:

- **Storage.** Search filters (query, category, NSFW), ordering, pagination,
  similarity ranking by category overlap, `LIKE` wildcards treated as literal
  characters, idempotent seeded upserts that leave user work alone, slug
  normalization, and deduplicated category reporting.
- **Migrations.** Version probing, refusal of a newer database, and the
  pre-migration snapshot.
- **Parser.** Every card of the captured page, duplicate post ids collapsed,
  content normalization, line-break reconstruction for block art, preserved
  spaces for sentence art, clamped counters, oversized bodies rejected, and an
  empty page reported as `SEED_PARSE` rather than a silent zero.
- **HTTP policy.** Bounded retry budget, tags without id or name skipped,
  missing and negative counters normalized.
- **Contract.** The six error codes and the `{code, message, details}` shape.
- **Pipeline** (`catalog/tests/seed_pipeline.rs`). Source stub → parser →
  storage → read, then a second run to prove idempotence.

## Frontend

```bash
npm test
npm run test:watch
npm run test:coverage
```

Vitest runs in jsdom. `src/test/setup.ts` registers jest-dom matchers and
initializes i18n in English — without that, components render raw keys and an
assertion can pass for the wrong reason. `src/test/utils.tsx` renders with a
fresh `QueryClient` (retry off, `gcTime: 0`) and a `MemoryRouter`, so no test
inherits cache or location from another.

Thresholds apply to the logic layers, not to JSX: 70% statements, functions and
lines, 60% branches. A pixel change must not fail the build; an untested
reducer or parser must.

## End-to-end

```bash
npx playwright install chromium
npm run test:e2e
npx playwright show-report      # after a CI run with the uploaded artifact
```

The suite drives the browser demo, so it needs neither Rust nor a network seed.
It pins the English dictionary and the light scheme through the persisted store
so results do not depend on the host locale or the OS preference.

Coverage: the shell and popular rail, search routing, the reactive category
filter, a deep link across a reload, a malformed art id, the age gate (including
a fractional age), adding an art, the copy counter, the colour scheme and the
language switch.

## Consistency checkers

| Script | Fails when |
| --- | --- |
| `check-version.mjs` | `package.json`, `tauri.conf.json` and the two Cargo manifests disagree |
| `check-locales.mjs` | A key exists in `ru` but not in `en`, or the `{{placeholders}}` differ. i18next plural suffixes are collapsed first |
| `check-contracts.mjs` | A serde DTO in `catalog/src/{db,seed}/model.rs` and `src/api/contracts.ts` differ in field, optionality, nullability or enum members; or the error codes diverge |
| `check-bundle-size.mjs` | `dist/` exceeds 700 KiB of JS, 80 KiB of CSS or 900 KiB total. Run `npm run build` first |

## Manual checklist

Automated tests do not cover the native window. Before a release, on Windows
and on Linux:

1. **First run.** Delete the application data directory, start the app: the
   splash disappears, the seeding overlay shows progress, and the catalog
   fills without a manual refresh.
2. **Offline start.** Disable the network and start again: the existing catalog
   is searchable, and a failed repeat seed shows a banner rather than blocking
   the window.
3. **Window.** Drag the custom title bar, minimize, maximize, restore, close.
   Resize down to 980×680 and confirm nothing overlaps.
4. **Clipboard.** Copy an art, paste into a text editor and into a game chat:
   the payload is one line with single spaces, and the counter incremented.
5. **Age gate.** Enable 18+, enter 16 (refused), enter 21 (accepted, section
   revealed). Restart the app: the gate is armed again.
6. **Themes and language.** Switch light/dark/system and ru/en; the window
   chrome, scrollbars and every screen follow.
7. **Persistence.** Add an art, restart, and confirm it is still there and still
   marked as local after a reseed from About.
8. **Migration rollback.** Keep a copy of `textdrop.db`, run a build with a
   higher schema version, and confirm `textdrop.db.pre-v{from}` is written.

Record the platform, the build and the result in the release notes.

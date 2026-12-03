# Testing

## What runs where

| Suite | Command | Scope |
| --- | --- | --- |
| Rust core | `cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog` | 65 tests: storage, migrations, parser, HTTP policy, seed pipeline |
| Rust workspace | `cargo test --manifest-path src-tauri/Cargo.toml --workspace` | The same plus the shell; needs platform deps and a built `dist/` |
| Frontend unit | `npm test` | 102 tests in 18 files: API bridge, demo backend, store, hooks, components and every screen |
| Coverage | `npm run test:coverage` | v8 coverage with thresholds over `src/{api,lib,hooks,store}` |
| End-to-end | `npm run test:e2e` | 18 Playwright steps against the browser demo |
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

- **Storage.** Search filters (query, author, category, origin, favourites,
  NSFW), Unicode case folding, ordering including the folded title, pagination,
  similarity ranking by category overlap, `LIKE` wildcards treated as literal
  characters, idempotent seeded upserts that leave user work and local counters
  alone, slug normalization, and deduplicated category reporting.
- **Collection writes.** Edit and delete refuse seeded work, favourites survive
  a reseed, duplicate detection compares normalized text, and export/import
  round-trips a document while keeping the larger local counter.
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
inherits cache or location from another. It also mounts a `location-probe`
element outside the routes, so a test can assert where a navigation went, and
accepts `path` to mount a screen under a real route when `useParams` matters.

Screens are tested as screens, against the same demo backend the browser flow
uses: catalog filters and URL state, the add/edit form (counters, draft,
duplicate banner, chat-length warning, edit mode), the art card (favourite,
edit, delete with and without confirmation, malformed id), Settings and About.

Thresholds apply to the logic layers, not to JSX: 70% statements, functions and
lines, 60% branches. A pixel change must not fail the build; an untested
reducer or parser must.

### Accessibility

`src/test/__tests__/screens.a11y.test.tsx` runs [axe](https://github.com/dequelabs/axe-core)
over every rendered screen through `vitest-axe` and fails on any violation.
This is deliberately a test and not a lint plugin: `eslint-plugin-jsx-a11y`
6.10.2 declares peer `eslint <= 9`, so `npm ci` refuses it against ESLint 10,
and a static rule cannot see the rendered name of a control anyway. Colour
contrast needs a real layout engine, so axe reports it as incomplete under
jsdom; it stays on the manual checklist.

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
filter, a deep link across a reload, filters that survive a reload, a malformed
art id, the age gate (including a fractional age), adding an art, the copy
counter, Ctrl/Cmd+K on Home and away from it, a favourite that filters the
catalog, editing and deleting a local work, the duplicate banner, the settings
screen, the colour scheme and the language switch.

On a small machine (a container with ~1 GiB of RAM) the Vite dev server and
Chromium can exhaust memory together, and esbuild dies mid-run with "The
service is no longer running". Run the suite against the built bundle instead:

```bash
npm run build
npx vite preview --port 1420 --strictPort &
npx playwright test --workers=1
```

Playwright reuses a server already listening on the port, so the configuration
does not change; CI keeps using the dev server.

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
6. **Themes and language.** In Settings switch light/dark/system and ru/en; the
   window chrome, scrollbars and every screen follow.
7. **Persistence.** Add an art, restart, and confirm it is still there and still
   marked as local after a reseed from Settings.
8. **Migration rollback.** Keep a copy of `textdrop.db`, run a build with a
   higher schema version, and confirm `textdrop.db.pre-v{from}` is written.
9. **Transfer.** Export the collection, import it into a second profile, and
   confirm the counters did not drop and no duplicate work appeared.
10. **Log and single instance.** Open the log directory shown in Settings and
    confirm today's file exists; launch the app twice and confirm the second
    launch focuses the first window.

Record the platform, the build and the result in the release notes.

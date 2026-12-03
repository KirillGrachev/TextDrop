# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- **Search covers the author** and folds Unicode case: `кот` now finds `Кот`,
  `ежик` finds `Ёжик`. The folding lives in Rust (`text_key`) and is stored in
  `search_text` / `title_key` / `author_key`, because SQLite `LIKE` and
  `lower()` handle ASCII only.
- **Filters by origin, author and favourites**, and alphabetical ordering by
  the folded title (`sort: 'title'`).
- **Favourites** are stored per work (`favorite`) and survive every refresh.
- Schema v2 with indexes for popularity, title, author, origin and favourites.
- **Edit and delete your own work** (`update_art`, `delete_art`). Seeded work
  is refused with a clear message: the next refresh would overwrite the edit.
- **Export and import the whole collection** as a portable JSON document
  (`export_catalog`, `import_catalog`), through the platform save/open dialog.
  Categories are identified by slug and seeded work by its source key, so the
  document moves between machines; merging keeps the larger local counter.
- **Duplicate detection** before saving a paste (`find_duplicate`), surfaced in
  the form as a banner with a link to the work already in the collection.
- **Settings screen** (`/settings`) with the interface preferences, collection
  export/import, the source refresh and the log directory. About keeps the
  version and the licence and links to Settings instead of duplicating it.
- **Catalog search, author filter and favourites/own-work filters** on the
  catalog itself. Every filter — search, author, category, ordering, page,
  favourites, own work, 18+ — lives in the URL, so a view survives a reload and
  can be linked.
- **Edit mode in the add form** (`/add?edit=<id>`): the same editor saves an
  existing work of the user through `update_art`.
- **Character counters, a chat-length warning and a draft.** The form shows the
  120/20 000 limits before a submit, warns when the joined chat payload is long
  enough for the game to cut it, and keeps an unsaved art in local storage.
- **Favourites in the interface**: a heart on the card and in the catalog rail,
  with the state exposed through `aria-pressed`.
- **Ctrl/Cmd+K from any screen.** On Home it focuses the hero field; elsewhere
  it opens the catalog and focuses its search once the lazy route is mounted.
- **The first run follows the OS language** (`ru-*` → Russian, otherwise
  English) instead of always starting in Russian.

### Fixed

- **Installed builds keep a log.** A daily rolling file under the platform log
  directory (`textdrop.log.YYYY-MM-DD`), plus a panic hook that records the
  location before the process aborts. A packaged Windows build has no console,
  so every diagnostic used to disappear. Settings shows the directory.
- **A broken bundle can no longer leave an invisible window.** If the
  interface does not report readiness within 8 s, Rust shows and focuses the
  window itself and logs a warning.
- **One instance per user.** A second launch focuses the running window
  instead of opening the same database twice.
- **Window geometry survives a restart** (size, position, maximized state).
- **A refresh no longer destroys local statistics.** `copies` (copies made
  here) and `source_copies` (the published number) are separate columns; the
  upsert updates only the latter. Popularity ordering uses the sum.
- **Work withdrawn by the source is removed** locally, and source categories
  left without work are pruned. User work and custom categories are untouched.
- **`quick_check` runs on every open**, not only before a migration, so a
  corrupt file is reported as such instead of failing a random query later.
- **One title limit**: the parser and the Add form both cap at 120 characters.
- **The art text is selectable** and carries a text alternative, so a locked
  clipboard is not a dead end and a screen reader announces what the block is.
- **Card titles are text, not only an aria label**, and the category chips
  report their state with `aria-pressed`.
- **The 18+ switch in the editor is a button**, so it is focusable, answers
  Enter and Space by itself and carries its own accessible name; the previous
  `span[role=switch]` had none, which axe reported as a serious violation.
- **Screens are loaded on demand** and the long-lived libraries are split into
  their own chunks: the first paint no longer carries the catalog, the editor
  and the settings screen, and no chunk crosses the 500 kB warning line.

### Tests

- Rust core: 63 unit tests plus 2 seed-pipeline integration tests, including
  the v1→v2 backfill, the counter split, stale withdrawal, Unicode search and
  a 10 000-row responsiveness budget.
- Frontend: 102 tests in 18 files. The screens are covered as screens — catalog
  filters and URL state, the add/edit form (counters, draft, duplicate, chat
  length), the art card (favourite, edit, delete, malformed id), Home, Settings
  and About.
- Browser flow: 18 Playwright steps, including a reload with filters, the
  shortcut, a favourite that survives navigation, edit and delete, and the
  duplicate banner.
- Accessibility: axe over all seven screens (`vitest-axe`), failing on any
  violation. The lint plugin was dropped instead of forced: its latest release
  does not support ESLint 10.

## [0.2.0] - 2026-12-03

### Added

- **Browser demo mode.** `npm run dev` runs the real screens against an
  in-memory catalog with the same commands, filtering, ordering, pagination and
  error codes as the desktop backend. No Rust toolchain, no WebView, no network.
- **Light, dark and system colour schemes.** The palette is defined as custom
  properties with a dark override; `system` follows the OS preference live.
- **Catalog pagination.** A visible "from–to of total" range with previous/next
  controls, instead of silently truncating the listing at 48 rows.
- **Error boundary.** A failing screen shows a retry instead of unmounting the
  window to a blank frame.
- **Consistency checkers.** `check:version` (the product version in four files
  and the Tauri npm/Rust pairs), `check:locales`, `check:contracts` and
  `check:bundle`, all wired into CI.
- **Tests.** 47 Rust tests in the core crate (including a seed-pipeline
  integration test), 57 frontend tests in 12 files with coverage thresholds,
  and a 10-step Playwright flow against the browser demo.
- **Supply-chain gates.** Dependabot for npm, Cargo and GitHub Actions;
  CodeQL for TypeScript and workflow files; dependency review; OSV Scanner;
  cargo-audit and a cargo-deny policy.
- **Documentation.** Full `docs/` set in the house format, a restored
  `SECURITY.md`, issue forms and a pull request template.
- **Release checksums.** The release workflow hashes the installers it just
  built and uploads `SHA256SUMS-Windows.txt` / `SHA256SUMS-Linux.txt` beside
  them; the release is named after the tag.

### Changed

- **The domain moved into a Tauri-free crate.** `textdrop-catalog` holds the
  SQLite storage, migrations, source client and parser; the application crate
  keeps only commands, state and plugin wiring. Seed progress is reported
  through a `ProgressSink` trait instead of importing `tauri::Emitter`.
- **Hash routing** replaces browser routing: the packaged app is served over
  Tauri's asset protocol, where a path route has no file behind it.
- **Catalog filters live in the URL**, so a category chip on an art card changes
  the listing even when the catalog is already mounted.
- **Typed error codes** replace string matching. `ApiError.localeCode()` returns
  a code from the published contract; the interface renders a localized message.
- **English throughout**: rustdoc and JSDoc comments, error messages, installer
  metadata, test names and documentation.
- **TypeScript baseline** raised to ES2022 with `noImplicitOverride`,
  `noFallthroughCasesInSwitch` and `forceConsistentCasingInFileNames`.
- **Repository baseline**: `.editorconfig`, `.gitattributes`, `.prettierignore`
  and `.npmrc` with `engine-strict` (Node.js 22.12+).
- Every GitHub Action is pinned to a verified commit SHA.
- **Upgrade path.** Schema version 1 is unchanged from 0.1.0: the catalog and
  your own arts are kept, no migration runs and no snapshot is written. Settings
  stay in the WebView's local storage and the 18+ unlock re-arms on start.

### Fixed

- **Storage.** `busy_timeout` of 5 s plus WAL/`NORMAL` so a second writer no
  longer races into `SQLITE_BUSY`; `quick_check` on open; a `VACUUM INTO`
  snapshot before every migration; the N+1 category query in the catalog read
  path replaced with one bound batch; prepared statements, tag-id memoization
  and deduplicated category ids on the write path.
- **Seeding.** Bounded parser caps, one shared HTTP client with connect/total
  timeouts and streaming byte caps, retries restricted to transient failures,
  bounded tag pagination, and an RAII guard so a panic cannot leave the app
  permanently "seeding".
- **Seed subscription.** One listener for the whole shell, with a cancellation
  flag: unmounting before `listen` resolved used to leak the listener for the
  lifetime of the window.
- **Copy counter.** A successful copy now invalidates the card and the search
  pages, so the number actually moves.
- **Age gate.** `parseInt` accepted `"18abc"` as 18; the gate now requires an
  integer of at least 18, is session-only, and revealing the section no longer
  needs a second click on the toggle.
- **Card markup.** `ArtCard` was a button inside a button, which browsers hoist
  apart; it is now an article with two sibling buttons.
- **Modal focus.** Focus is trapped, moved on open and restored on close.
- **Clipboard errors** report a clipboard-specific message instead of
  `INTERNAL`, and no longer run the success path afterwards.
- **Malformed route ids** no longer produce an IPC round trip for id `NaN`.
- **Document language** follows the interface language.
- **Window reveal** also runs if the splash timer is cleared early, so a
  frameless window cannot stay invisible.
- **Scheduled CodeQL runs.** The weekly analysis on `main` had failed every
  week since 2026-11-09: the workflow's `permissions` block omitted
  `actions: read`, which sets it to `none`, and the analyze step's status-report
  call to the workflow-run API died with "Resource not accessible by
  integration". The permission is now granted and the reason is recorded next
  to it so it is not dropped again.

- **Release build.** `tauri build` aborted with "Found version mismatched Tauri
  packages: tauri (v2.13.0) : @tauri-apps/api (v2.12.4)": the crate moved to
  2.13 during hardening while the npm range still resolved to 2.12.4. Both npm
  packages are now on 2.13, and `check:version` compares `package-lock.json`
  with `Cargo.lock`, so the drift fails a pull request instead of a pushed tag.

### Security

- `url` raised to 2.5.9 (RUSTSEC-2026-0592, stack overflow in `Url::origin` on
  nested `blob:` URLs) and `cookie` to 0.18.3 (RUSTSEC-2026-0594, private cookie
  nonces repeat after fork).
- npm overrides for `cross-spawn` (critical, argument injection) and `minimatch`
  (high, ReDoS). `npm audit` reports zero vulnerabilities at every severity.
- One time-boxed advisory suppression, documented with evidence in
  `osv-scanner.toml` and `deny.toml`: `chrono` appears in `Cargo.lock` only as an
  unactivated optional dependency of `serde_with` and is never compiled.
- `SECURITY.md` restored, with the threat model and the known limitations.

## [0.1.0] - 2026-11-03

Initial CI build, never published as a release. The installers stayed a draft
and no `v0.1.0` tag remains on the remote, so this entry links to the commit the
build came from.

### Added

- Tauri 2 + React 19 + TypeScript + Tailwind 4 scaffold, frameless window with a
  custom title bar, sidebar, splash and hash-less routing.
- SQLite catalog with sequential migrations, categories and copy counters.
- First-run seeding from the public `valoranttextart.com` listing: browse-page
  parser, WordPress REST tag dictionary, progress overlay.
- Catalog with search, category chips, ordering and an adults-only toggle;
  art card with copying and similar work; add form with a live preview and
  inline category creation.
- Chat-safe copy payload: lines joined with single spaces while the card renders
  the art line by line.
- Russian and English dictionaries, About dialog with a language switch and a
  manual catalog refresh.
- CodeQL for the TypeScript frontend and a tag-driven installer workflow.

[Unreleased]: https://github.com/KirillGrachev/TextDrop/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/KirillGrachev/TextDrop/compare/f734f0bdc1c72c7d792e2761738a024800a677a8...v0.2.0
[0.1.0]: https://github.com/KirillGrachev/TextDrop/tree/f734f0bdc1c72c7d792e2761738a024800a677a8

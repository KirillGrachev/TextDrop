# Architecture

TextDrop is a local application with one network touch point. This document
describes the boundaries that the code is organized around, and the rules a
change is expected to keep.

## Processes and layers

```
┌──────────────────────── WebView (React 19) ────────────────────────┐
│ screens ─ hooks (TanStack Query) ─ api/backend.ts ─ ApiError       │
│                                     │                              │
│                     inside Tauri ───┴─── plain browser             │
│                          │                    │                    │
│                    invoke(command)      api/demo (in-memory)       │
└──────────────────────────┼──────────────────────────────────────────┘
                           │  {code, message, details} on failure
┌──────────────────────────┼──────── Rust application crate ─────────┐
│ commands/{arts,categories,seed,system}.rs   state.rs               │
│   validation + spawn_blocking               catalog handle,        │
│                                             single seed slot       │
└──────────────────────────┼─────────────────────────────────────────┘
                           │
┌──────────────────────────┼──────── textdrop-catalog (no Tauri) ────┐
│ db/{schema,read,write,model}      seed/{source,valorant,model}     │
│ SQLite, migrations, queries       HTTPS, parser, orchestrator      │
└────────────────────────────────────────────────────────────────────┘
```

The split is deliberate: `textdrop-catalog` has no Tauri, no GTK and no WebKit
dependency, so the whole storage and parser layer compiles and is tested on a
bare CI runner. The application crate owns only what is genuinely
shell-specific — window lifecycle, IPC and the event sink.

## The core crate

| Module | Responsibility |
| --- | --- |
| `catalog/src/db/mod.rs` | Open/create the database, pragmas, pre-migration snapshot, `with_conn` |
| `catalog/src/db/schema.rs` | `schema_version`, sequential migrations in one transaction, `quick_check` |
| `catalog/src/db/read.rs` | Search page, card, similar work, category dictionary, seed statistics |
| `catalog/src/db/write.rs` | Seeded upserts, user work, category creation, copy counter |
| `catalog/src/db/model.rs` | The serde DTOs that define the IPC contract |
| `catalog/src/seed/source.rs` | Shared HTTP client, timeouts, byte caps, retries, tag pagination |
| `catalog/src/seed/valorant.rs` | CSS-selector parser for the browse page |
| `catalog/src/seed/mod.rs` | Orchestrator: dictionary → page → parse → one transaction |
| `catalog/src/error.rs` | `AppError`, its stable codes and its IPC serialization |

### Storage rules

- **One connection behind a mutex.** Every lock covers one query or one
  transaction. Long work is moved off the window thread by the caller.
- **`busy_timeout` of 5 s** covers a competing process (a backup tool, a second
  instance): SQLite waits instead of failing the command with `SQLITE_BUSY`.
- **WAL + `synchronous = NORMAL`.** Background seeding must not block reads
  from the UI. A committed transaction survives an application crash; only an
  OS-level power loss can drop the last few commits. The catalog is not a
  ledger, and `FULL` would fsync every copy-counter bump.
- **Migrations are versioned and snapshotted.** `schema_version` records the
  applied version. `PRAGMA quick_check` runs on **every** open of an existing
  file, not only before a migration: a corrupt database at the current version
  used to surface as an unrelated query failure. Before a migration a
  consistent copy is written with `VACUUM INTO` to `textdrop.db.pre-v{from}`.
  A database newer than the build is refused rather than misread.
- **Local state and source state are separate columns.** `copies` counts the
  copies made in this installation, `source_copies` carries the number
  published by the source, and `favorite` is the user's mark. A refresh
  updates only the source-owned columns; popularity ordering uses the sum.
- **Every value is a bound parameter.** The only interpolated SQL fragments
  are compile-time constants and generated `?` placeholder lists.

Four tables: `schema_version`, `categories`
(`kind IN ('type','region','custom')`), `arts`
(`origin IN ('seed','local')`, unique `source` for seeded rows) and the
`art_categories` link table with cascading deletes.

| Version | What it adds |
| --- | --- |
| v1 | The four tables, the title/added indexes |
| v2 | `source_copies`, `favorite`, the folded keys `search_text` / `title_key` / `author_key`, and indexes for popularity, title, author, origin and favourites |

The v2 backfill runs in Rust, not SQL: SQLite `lower()` is ASCII-only, so the
keys are computed with Unicode lowering (`model::text_key`, which also folds
`ё` to `е`). The mixed counter of a seeded row moves to `source_copies`.

### Search

`LIKE` over `search_text` — one bound parameter covering title, author and
body, folded on both sides by `text_key`. FTS5 `unicode61` is still not used:
it does not tokenize the Korean titles of the source, and a substring search
is what the interface promises. The folded keys make the search
case-insensitive for Cyrillic too, which plain `LIKE` never was.

### Seeding rules

- The browse page supplies content; the WordPress REST tag dictionary supplies
  the stable ids used by `data-terms`. REST does not expose art bodies, so both
  requests are needed.
- One shared client, 10 s connect and 30 s total timeout, an 8 MiB cap on the
  browse body and 1 MiB per tag page, enforced while streaming rather than
  after buffering.
- Three attempts with 500 ms backoff, and only for connect failures, timeouts,
  429 and 5xx. A parse failure is not retried: it means the layout changed.
- Tag pagination is bounded at 20 pages of 100. `per_page=100` alone silently
  truncated the dictionary once the source grew past 100 tags.
- The parser caps content, titles and card count, so a malformed or hostile
  page cannot exhaust memory.
- Seeding is an idempotent upsert by `source` and never touches rows with
  `origin = 'local'`, nor the local `copies` / `favorite` of a seeded row.
- Work the source no longer publishes is withdrawn in the same transaction,
  and source categories left without work are pruned. Custom categories and
  user work are never removed. The parser fails closed on an empty page, so a
  partial fetch cannot be mistaken for "the source deleted everything".
- Progress is reported through the `ProgressSink` trait. The application crate
  implements it with `AppHandle::emit` on the `seed` channel; tests use a
  recording sink. The core crate therefore never imports Tauri.

## IPC contract

Nineteen commands, all async, all returning `Result<T, AppError>`:

| Command | Purpose |
| --- | --- |
| `ping` | Liveness probe used by the shell |
| `app_version` | Version reported in About |
| `show_main_window` | Reveal the frameless window once the shell is ready |
| `log_directory` | Directory with the daily log files, shown in Settings |
| `list_categories` | Category dictionary for chips and the add form |
| `create_category` | Inline custom category creation |
| `search_arts` | One page: query, category, ordering, NSFW gate, limit, offset |
| `get_art` | Full card by id |
| `list_similar` | Work sharing categories, ranked by overlap |
| `report_copy` | Increment the counter after a successful clipboard write |
| `add_art` | Store user work, return its id |
| `update_art` | Edit a work of the user; seeded work is refused |
| `delete_art` | Delete a work of the user with its category links |
| `set_favorite` | Mark or unmark a favourite |
| `find_duplicate` | Id of an existing work with the same text, if any |
| `export_catalog` | Write the collection to a chosen JSON file |
| `import_catalog` | Merge a collection document, keeping local counters |
| `seed_status` | Seeding state, counters and the last error |
| `seed_run` | Start a run; refuses a second concurrent one |

Rules:

- A command holds no application logic: validation, a call into the core, and
  error mapping. Anything else belongs in the crate.
- **Every command that touches SQLite goes through `run_blocking`.** In Tauri 2
  a synchronous command runs on the window's event loop; waiting for the
  database mutex there freezes typing and title-bar dragging.
- Errors serialize as `{code, message, details}`. `code` is one of `DB_ERROR`,
  `VALIDATION`, `NOT_FOUND`, `SEED_NETWORK`, `SEED_PARSE`, `INTERNAL`.
  `message` is developer diagnostics, not user copy.
- The frontend mirrors the DTOs in `src/api/contracts.ts` and adds one
  environment code of its own, `NOT_RUNNING_IN_DESKTOP`, for commands the
  browser demo cannot serve. `npm run check:contracts` compares the two sides
  field by field, including optionality and the closed enum sets.

## Frontend

- `api/backend.ts` is the only module that knows about `invoke`. It normalizes
  every rejection into `ApiError` and, outside Tauri, dispatches to the demo
  backend instead.
- `api/errors.ts` owns `ApiError`. `localeCode()` returns a code from the
  published contract, so the UI renders `errors.<code>` from the dictionary
  and never parses a message to decide what to show.
- TanStack Query owns server state. Window-focus refetching is off: the source
  of truth is a local database, so invalidation is explicit — after seeding
  and after a copy.
- Zustand owns settings. `partialize` persists theme, language and the
  animation flag only; the NSFW unlock and modal visibility are session state.
- Routing is hash-based. The packaged app is served over Tauri's asset
  protocol, where `/art/7` has no file behind it, so a browser router would
  depend on an SPA fallback that does not exist there.
- Catalog filters live in the URL, not in component state, so a category chip
  on an art card changes the listing even when the catalog is already mounted.
  The parameters are `q`, `author`, `cat`, `sort`, `page`, `fav`, `mine` and
  `nsfw`; a malformed value is ignored rather than sent to the backend.
- Routes: `/` (home), `/catalog`, `/art/:id`, `/add` (`?edit=<id>` reuses the
  editor for an existing work), `/settings`. Everything but Home is a lazy
  chunk, so the first paint carries only the shell and the hero.
- Ctrl/Cmd+K is handled by the shell. Away from Home it raises a focus request
  in the store and navigates; the catalog consumes the request when it mounts,
  because a lazy route has no search field at the moment the key is pressed.
- Writes go through mutation hooks that invalidate the card and every cached
  page (`useSetFavorite`, `useUpdateArt`, `useDeleteArt`, `useReportCopy`), so
  a counter or a favourite never stays stale on another screen.
- The add form keeps an unsaved draft in `localStorage` under
  `textdrop-add-draft`; it is cleared on a successful save. Nothing else about
  the collection leaves the database.

## Window and capabilities

The window is frameless (`decorations: false`), starts hidden, and is revealed
by `show_main_window` after the splash. Minimum size 980×680, default 1280×800.

`capabilities/default.json` grants `core:default`, the window controls the
custom title bar needs, `clipboard-manager:allow-write-text` and the dialog
permission the collection transfer needs. No filesystem, shell or HTTP
permission is exposed to JavaScript: the file itself is chosen by the platform
dialog and read or written inside Rust. The CSP
in `tauri.conf.json` allows only `self` for scripts, blocks objects and form
actions, and permits `ipc:` for the bridge.

## Browser demo mode

`api/demo/demoBackend.ts` implements the same command names over an in-memory
catalog, with the same filtering, ordering, pagination, similarity ranking and
error codes. It exists so `npm run dev` is useful without a Rust toolchain and
so Playwright can drive the real screens. The fixtures are invented for this
repository; no upstream content is redistributed in the frontend.

## Adding a change

- New DTO or field: edit `catalog/src/db/model.rs` and `src/api/contracts.ts`
  together, then run `npm run check:contracts`.
- New command: add it to the crate first with a test, then a thin command, then
  the typed wrapper in `src/api/`, then the demo handler.
- New schema version: add an `if version < N` step, bump `CURRENT_VERSION`, and
  keep the snapshot path working — do not edit an already published migration.
- New user-facing string: add it to both dictionaries; `npm run check:locales`
  fails on a missing key or a mismatched placeholder.

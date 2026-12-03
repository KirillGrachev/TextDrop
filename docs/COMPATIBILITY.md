# Compatibility

## Application

| Platform | Status |
| --- | --- |
| Windows 11 x64 | Primary target. Built and checked in CI; installers produced per release |
| Windows 10 22H2 x64 | Expected to work with the WebView2 Runtime; not exercised in CI |
| Linux x64 (glibc, GTK 3 + WebKitGTK 4.1) | Built and checked in CI; AppImage and `.deb` produced per release |
| macOS | Compiles in principle (Tauri targets `all`), never built or run by this project |
| Browser demo (`npm run dev`) | Any modern browser; the catalog is in memory and nothing is persisted |

CI runs the Rust workspace on `ubuntu-24.04` and `windows-2025`. A platform
that is not in that matrix is untested, not unsupported by design.

## Runtime requirements

| Component | Requirement |
| --- | --- |
| WebView | WebView2 Runtime on Windows; WebKitGTK 4.1 on Linux |
| Window size | Minimum 980×680; default 1280×800. The layout is not designed for narrow or mobile widths |
| Disk | A few MiB for the database, plus the installed binary |
| Network | Only for seeding, over HTTPS to `valoranttextart.com`. Everything else works offline |
| Permissions | No administrator rights, no service, no scheduled task |

## Toolchain

| Tool | Minimum | Used in CI |
| --- | --- | --- |
| Node.js | 22.12 | 22 |
| Rust | 1.89 (MSRV, declared in both manifests) | stable |
| TypeScript | 5.8 | 5.8 |
| SQLite | bundled by `rusqlite` | bundled — no system SQLite drift |

The `bundled` feature means the SQLite version is fixed by the lockfile rather
than by the host distribution.

## Data compatibility

- Schema version 2. A database written by a newer build is refused with
  `DB_ERROR` rather than misread. A v1 file is migrated on first open: the
  folded search keys are backfilled and the copy counter of a seeded row moves
  to `source_copies`, so local statistics start from zero instead of being
  overwritten by the next refresh.
- Before a migration the existing file is copied with `VACUUM INTO` to
  `textdrop.db.pre-v{from}` in the same directory, so a failed upgrade can be
  rolled back by hand.
- There is no downgrade path. Restoring the snapshot is the supported rollback.
- Settings live in the WebView's `localStorage` under `textdrop-store`. Only
  theme, language and the animation flag are persisted; the 18+ unlock is
  deliberately not.

## Source compatibility

Seeding parses the public listing of `valoranttextart.com`:

- content comes from the `/browse/` markup (CSS selectors);
- the tag dictionary comes from `/wp-json/wp/v2/textart-tag`.

The REST API does not expose art bodies, so both requests are required. If the
site changes its markup the parser fails closed with `SEED_PARSE` — it does not
silently import zero arts. The already seeded catalog keeps working offline.

The captured page used by the tests is
`src-tauri/catalog/tests/fixtures/vta_browse_snapshot.html`. It is vendored test
data, marked as such in `.gitattributes`, and is not refreshed automatically.

## Non-goals

These are out of scope, and a request that needs one of them is a redesign
rather than a feature:

- a TextDrop server, accounts, sync between machines or telemetry;
- uploading user art anywhere;
- a mobile or narrow-width layout;
- editing or deleting **seeded** content from the interface (your own work is
  editable and deletable, and the whole collection can be exported/imported);
- languages other than Russian and English;
- code-signed installers (see [RELEASE.md](RELEASE.md) for the current state).

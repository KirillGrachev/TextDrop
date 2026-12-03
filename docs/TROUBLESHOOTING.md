# Troubleshooting

## Where the data lives

The catalog is one SQLite file in the application data directory, named after
the bundle identifier `com.kirillgrachev.textdrop`:

| Platform | Path |
| --- | --- |
| Windows | `%APPDATA%\com.kirillgrachev.textdrop\textdrop.db` |
| Linux | `~/.local/share/com.kirillgrachev.textdrop/textdrop.db` |
| macOS (untested) | `~/Library/Application Support/com.kirillgrachev.textdrop/textdrop.db` |

Next to it: `textdrop.db-wal` and `textdrop.db-shm` (WAL side files, normal),
and `textdrop.db.pre-v{N}` snapshots written before a migration.

Settings — theme, language, animation flag — live in the WebView's
`localStorage` under `textdrop-store`, not in the database. The 18+ unlock is
never persisted.

## Error codes

The interface shows a localized message for a stable code; the raw message is
developer diagnostics and appears in the log.

| Code | Meaning | What to do |
| --- | --- | --- |
| `DB_ERROR` | SQLite failed: locked, corrupt, unreadable directory, or a database from a newer build | See "Database" below |
| `VALIDATION` | Command input rejected (empty title, empty content, bad id) | Fix the input; this is not a crash |
| `NOT_FOUND` | The requested art does not exist | The card was removed, or the link is stale |
| `SEED_NETWORK` | The source is unreachable: DNS, TLS, timeout, 5xx after retries | Check the connection; the existing catalog still works offline |
| `SEED_PARSE` | The page was fetched but did not parse: layout changed or no cards | The upstream markup changed; see "Seeding" below |
| `INTERNAL` | Anything without a domain of its own | Read the log; report with the log attached |
| `NOT_RUNNING_IN_DESKTOP` | A desktop-only command was called in the browser demo | Use the installed app for seeding from the source |

## Seeding

**The overlay stays up and then reports an error.** The first run needs HTTPS
access to `valoranttextart.com`. A proxy that intercepts TLS, a captive portal
or an offline machine produces `SEED_NETWORK`. Retry from Settings once the
network is back; nothing is lost, seeding is an idempotent upsert.

**`SEED_PARSE` after a site redesign.** The parser fails closed on an empty or
unrecognized page rather than importing zero arts. The catalog you already
have keeps working. Fixing it means updating the selectors in
`catalog/src/seed/valorant.rs` and refreshing the captured fixture — see
[ARCHITECTURE.md](ARCHITECTURE.md).

**Only some categories arrived.** The tag dictionary is paginated (100 per
page, at most 20 pages). A source with more than 2000 tags would be truncated;
that bound is deliberate and logged.

**"Available in the desktop app only."** You are in the browser demo
(`npm run dev`). It serves an invented in-memory catalog and cannot fetch the
source. Use `npm run tauri dev` or an installer.

## Database

**`database is locked`.** A competing writer held the file for more than the
5 s `busy_timeout`. Usual causes: a backup or antivirus tool, a second instance,
or a file on a network share. Keep the database on a local disk.

**`database failed quick_check before migration`.** The file is structurally
damaged and the app refuses to migrate it, because migrating a corrupt database
is how a recoverable file becomes an unrecoverable one. Restore the newest
`textdrop.db.pre-v{N}`, or move `textdrop.db` aside and let the app reseed.

**`database was created by a newer build`.** You downgraded. There is no
downgrade path: restore the pre-migration snapshot, or start a fresh catalog.

**Starting over.** Close the app, move the whole data directory aside, start
again. The first-run seed rebuilds the starter collection. Your own arts are in
that file too — move it, do not delete it, if you want them back.

## Window and interface

**A blank or white window.** The shell reveals the frameless window only after
the splash. If the WebView failed to load, the log carries the reason. On Linux
confirm WebKitGTK 4.1 is installed; on Windows confirm the WebView2 Runtime.

**One screen shows "This screen failed to render".** That is the error boundary
doing its job: the rest of the app is alive. Press Retry, or switch screens.
The console has the stack; include it in a bug report.

**Clipboard says "Clipboard unavailable".** Another process holds the
clipboard, or the OS denied access. On Linux under Wayland a clipboard manager
may be required. The copy counter is not incremented on a failure.

**The 18+ section disappeared after a restart.** By design: the age
confirmation is session-only.

**The interface is in the wrong language.** Settings → language. The choice is
persisted; the document language follows it.

## Development

**`npm ci` fails on the engine check.** Node is older than 22.12. `.npmrc` sets
`engine-strict` on purpose: Vitest 5 and ESLint 10 do not run on older Node.

**`cargo clippy`/`cargo test` fails with a missing `dist`.** Run `npm run build`
first. `tauri::generate_context!` embeds `../dist` at compile time and `dist/`
is not in git. See [BUILD.md](BUILD.md).

**The build is killed by the OOM killer.** The shell links WebKit and GTK.
Use `CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 RUSTFLAGS="-C debuginfo=0"` and
`--jobs 1`, or work on `-p textdrop-catalog`, which needs under 1 GiB.

**Vite moved to another port.** It cannot: `strictPort` is set, because
`tauri.conf.json` points `devUrl` at 1420. If the port is taken, stop the other
process.

**Playwright crashes mid-run in a container.** `/dev/shm` is typically 64 MB.
The config already passes `--disable-dev-shm-usage`; if you override
`launchOptions`, keep that flag.

**A component test renders `card.open` instead of text.** i18n was not
initialized. Import through `src/test/setup.ts` (the default Vitest setup) — do
not render components with a bare `render()`.

## Logs

The Rust side logs through `tracing`. The default filter is
`textdrop=debug,textdrop_catalog=debug,info`; override it with `RUST_LOG`:

```bash
RUST_LOG=textdrop_catalog=trace npm run tauri dev
```

Logs go to the terminal that started the app. A packaged build has no log file:
start it from a terminal to capture output for a bug report.

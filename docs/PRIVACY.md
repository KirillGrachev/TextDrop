# Privacy

TextDrop is local-first. This document states exactly what is stored, what
leaves the machine, and what does not exist at all.

## What is stored locally

| Data | Where | Lifetime |
| --- | --- | --- |
| Seeded arts, categories, copy counters | `textdrop.db` in the application data directory | Until you delete the file |
| Arts you add yourself | the same database, marked `origin = 'local'` | Same; never overwritten by seeding |
| Pre-migration snapshots | `textdrop.db.pre-v{N}` next to the database | Until you delete them |
| Theme, interface language, animation flag | WebView `localStorage`, key `textdrop-store` | Until the WebView profile is cleared |
| 18+ age confirmation | memory only | Cleared on exit — the gate re-arms on every start |

Paths per platform are listed in [TROUBLESHOOTING.md](TROUBLESHOOTING.md).

The database is **not encrypted**. It is readable by your own user account and
by an administrator. Nothing in the application is designed to hold a secret.

The WebView keeps its own profile (cache, local storage) in the platform's
WebView data location. It contains the settings above and cached static assets,
not the catalog.

## What leaves the machine

Exactly one thing: the first-run seed and any manual refresh from Settings.

| Request | Destination | Sent | Received |
| --- | --- | --- | --- |
| Browse page | `https://valoranttextart.com/browse/` | A GET with the `User-Agent` `TextDrop/<version> (desktop seed)` | Public HTML |
| Tag dictionary | `https://valoranttextart.com/wp-json/wp/v2/textart-tag` | The same GET with `per_page` and `page` parameters | Public JSON |

No account, no cookie, no identifier, no catalog content and no usage data is
transmitted. The requests carry no information about what you searched, copied
or added. As with any HTTPS request, the source sees your IP address and the
`User-Agent`.

Seeding can be avoided entirely: start the app offline, or use the browser demo.
The catalog you already have works without a network.

## What does not exist

- No TextDrop server, account, sign-in or sync.
- No analytics, telemetry, crash reporting or update ping.
- No advertising, no third-party SDK, no remote font or script: the interface
  bundles its own assets and the CSP blocks remote script origins.
- No clipboard reads. The application only writes.
- No filesystem, shell or dialog access from the interface.

## Your own content

Arts you add stay in the local database. They are never uploaded, and seeding
never modifies or removes them. Copying an art puts its text on the system
clipboard, where any other application can read it — that is the point of the
feature, and it is outside the application's control afterwards.

## Removing your data

Close the application and delete the application data directory. That removes
the catalog, your own arts and the snapshots. Clear the WebView profile (or
remove `textdrop-store` from local storage) to reset the settings.

Uninstalling removes the binaries; whether it removes the data directory
depends on the platform's uninstaller, so delete it explicitly if it matters.

## Reporting

Privacy problems — an unexpected request, data written somewhere undocumented —
are handled like security reports. See [SECURITY.md](../SECURITY.md).

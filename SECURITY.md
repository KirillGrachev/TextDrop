# Security Policy

TextDrop is a local desktop application. It stores a catalog of text art in a
local SQLite file, writes to the clipboard, and makes HTTPS requests to one
public source during seeding. It has no server, no account and no telemetry.

Treat the seeded HTML, the REST tag dictionary, every IPC payload and anything
the user pastes into the add form as untrusted input.

## Supported versions

| Version              | Supported |
| -------------------- | --------- |
| `main` (development) | Yes       |
| Latest release       | Yes       |
| Older releases       | No        |

This is a single-maintainer project: security fixes land on `main` and in the
next release. There are no backports. If you are unsure whether a version is
affected, include the commit or release tag in the report.

## Reporting a vulnerability

Do not open a public issue containing a working exploit, personal paths or
private content.

Use GitHub's private vulnerability reporting on the repository:

https://github.com/KirillGrachev/TextDrop/security/advisories/new

The report arrives as a private security advisory visible only to the author
and the reporter. If private reporting is unavailable, contact the maintainer
through the GitHub profile linked in the repository and ask for a private
transfer method before sharing sensitive details.

Please include:

- affected version, commit or installer;
- operating system and architecture;
- the component involved: interface, Tauri command, SQLite layer, migrations,
  seed HTTP client, source parser, clipboard, installer or CI;
- impact and the attacker access required (remote web content, the seeding
  source, a local user, an administrator);
- exact reproduction steps;
- expected and actual behavior;
- logs with personal paths and private art removed;
- whether the issue reproduces from a clean checkout.

The maintainer aims to acknowledge a report within three days and to keep the
reporter informed about the fix.

## Scope

Reports are welcome for:

- injection through seeded or user content: SQL against the local catalog, or
  markup reaching the WebView;
- memory exhaustion or denial of service through an oversized or hostile
  source page, tag dictionary or pasted art;
- bypass of the HTTP byte caps, timeouts or the retry budget in the seed
  client;
- corruption or unsafe handling during migrations, snapshots or rollback;
- leakage of local data into logs, IPC payloads or network requests;
- bypass of the 18+ age gate as a parental-control boundary (see the limits
  below);
- WebView, Tauri capability or CSP misconfiguration that lets remote or local
  content reach IPC commands;
- clipboard access beyond the granted write-text permission;
- dependency or release artifact integrity, including the CI workflows.

Out of scope:

- vulnerabilities in dependencies with no reachable attack path in this
  application — report those upstream;
- issues in the operating system, the WebView runtime or the GPU stack;
- the upstream site's own security;
- an attacker who already runs code as the logged-in user (see below).

General bugs without a security impact belong in the normal issue tracker.

## Current hardening

- **SQL.** Every value reaches SQLite through a bound parameter, including the
  generated `IN (…)` placeholder lists. The only interpolated fragments are
  compile-time constants. `LIKE` wildcards in a user query are escaped, so `_`
  and `%` are literal characters.
- **Seed transport.** HTTPS only, one shared client, an honest `User-Agent`
  carrying the application version, 10 s connect and 30 s total timeouts.
  Bodies are capped while streaming (8 MiB for the browse page, 1 MiB per tag
  page) rather than buffered first. Retries are bounded at three attempts with
  backoff and restricted to connect failures, timeouts, 429 and 5xx.
- **Parser.** CSS selectors are compiled once. Content length, title length and
  card count are capped, so a malformed or hostile page cannot exhaust memory.
  An empty or unrecognized page fails closed with `SEED_PARSE` instead of
  silently importing nothing.
- **Storage integrity.** `PRAGMA quick_check` runs before any migration, and a
  consistent snapshot is written with `VACUUM INTO` first. A database from a
  newer build is refused. Migrations run in one transaction.
- **Clipboard.** The capability grants `clipboard-manager:allow-write-text`
  only. The application never reads the clipboard, and the counter is not
  incremented when a write fails.
- **Capabilities.** `core:default` plus the window controls the custom title
  bar needs. No filesystem, shell, HTTP or dialog plugin permission is exposed
  to JavaScript; every privileged operation goes through a typed command with
  validated input.
- **CSP.** `default-src 'self'`, `script-src 'self'`, `object-src 'none'`,
  `base-uri 'self'`, `form-action 'none'`; `connect-src` allows `self` and the
  Tauri IPC scheme. Inline styles are permitted for the styling engine; there
  is no `unsafe-eval` and no remote script origin.
- **Error handling.** Errors cross IPC as `{code, message, details}`. The
  interface renders a localized message from the code, so a backend string is
  never interpolated into the DOM as markup.
- **Responsiveness.** Every command that touches SQLite runs in the blocking
  pool, so a long transaction cannot freeze the window event loop.
- **Release profile.** `panic = "abort"`, LTO, `codegen-units = 1` and stripped
  symbols.

## Threat model and known limitations

- **The catalog is not encrypted.** It is a plain SQLite file in the user's
  application data directory, readable by that user and by an administrator.
  Text art is not a secret; the file is not a vault. Do not store anything
  confidential in the add form.
- **No protection against the same user session.** Code already running as the
  logged-in user can read the database, the WebView profile and the clipboard.
  The application does not claim otherwise.
- **The 18+ gate is a consent prompt, not an access control.** It requires an
  integer age of at least 18 and re-arms on restart, but nothing verifies the
  age and nothing stops a user from editing local storage or the database. It
  is not a parental control.
- **Seeding trusts one origin.** The source is a third-party site. A
  compromised or hostile source could serve crafted markup; the caps and the
  fail-closed parser bound the damage, but seeded text is still third-party
  content and is displayed as text, never as HTML.
- **Installers are not code-signed.** Verify the artifact against the release
  page and the CI run that produced it. See [docs/RELEASE.md](docs/RELEASE.md).
- **The browser demo has no privileges.** `npm run dev` serves an invented
  in-memory catalog; it cannot reach the database, the clipboard plugin or the
  network source.

## Dependency assurance

- Dependabot tracks npm, Cargo and GitHub Actions weekly.
- CI runs `npm audit --omit=dev --audit-level=high` and `cargo audit`.
- `cargo-deny` enforces the advisory list, a permissive-only licence
  allow-list, a ban on wildcard versions and a crates.io-only source policy.
- CodeQL analyzes JavaScript/TypeScript and the workflow files on every push,
  pull request and a weekly schedule.
- OSV Scanner scans both lockfiles and uploads SARIF to the Security tab.
- Pull requests get an automatic dependency review that fails on high severity.
- Every action is pinned to a verified commit SHA.

Suppressed advisories are documented in `osv-scanner.toml` and `deny.toml` with
the reason, the evidence that the code is unreachable, and a review date. There
is currently one: `RUSTSEC-2026-0543` for `chrono`, which appears in
`Cargo.lock` only as an unactivated optional dependency of `serde_with` and is
never compiled.

## Disclosure

Please give the maintainer reasonable time to investigate and ship a fix
before publishing details. Credit is given in the release notes when
requested.

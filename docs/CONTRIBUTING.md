# Contributing

Thanks for improving TextDrop. This guide covers setup, conventions and the
checks a pull request must pass.

## Before you start

- Read [README.md](README.md) and [ARCHITECTURE.md](ARCHITECTURE.md).
- For a security issue, follow [SECURITY.md](../SECURITY.md), not a public issue.
- By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).
- TextDrop is local-first and serverless. A change that needs an account, a
  backend service or telemetry is out of scope; see the non-goals in
  [COMPATIBILITY.md](COMPATIBILITY.md).

## Development setup

Requirements: Node.js 22.12+, Rust stable (MSRV 1.89) with `rustfmt` and
`clippy`, and the Tauri 2 platform dependencies from [BUILD.md](BUILD.md).

```bash
git clone https://github.com/KirillGrachev/TextDrop.git
cd TextDrop
npm ci
npm run tauri dev
```

For interface work you do not need Rust at all:

```bash
npm run dev            # real screens, in-memory demo catalog
```

## Project layout

| Path | Responsibility |
| --- | --- |
| `src/api/` | The only `invoke` adapter, the DTO contract, `ApiError`, the demo backend |
| `src/features/` | Screens |
| `src/components/` | Shared UI |
| `src/hooks/`, `src/store/` | Query hooks, seed subscription, theme, settings |
| `src/locales/` | `ru` and `en` dictionaries |
| `src-tauri/catalog/` | Tauri-free core: storage, migrations, source client, parser |
| `src-tauri/src/commands/` | Thin IPC commands |
| `scripts/` | Consistency checkers |
| `e2e/` | Playwright flow |
| `docs/` | The documents you are reading |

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
cargo clippy --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --all-targets --locked -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog --locked

npx playwright install chromium
npm run test:e2e
```

`npm run format` rewrites the frontend with Prettier, `cargo fmt` rewrites Rust.
Use `--workspace` instead of `-p textdrop-catalog` when you touched the shell;
that path needs the platform dependencies and `npm run build` first.

CI runs the same checks. A pull request with a red job is not merged.

## Conventions

- **Commits.** [Conventional Commits](https://www.conventionalcommits.org/):
  `feat(scope): …`, `fix(scope): …`, `refactor(scope): …`, `docs: …`, `ci: …`,
  `chore: …`. One logical change per commit, imperative lower-case subject, and
  a body that explains *why*. Do not enable local commit signing with a key that
  is not registered on your GitHub account — GitHub renders those as
  Unverified. Pull requests are merged with **Squash and merge** or
  **Rebase and merge**, so GitHub's own web-flow signature marks the result
  Verified.
- **Staged commits.** Split a large change into reviewable steps that can be
  reverted individually. A commit that moves code and a commit that changes its
  call sites belong together; a commit that adds a checker and a commit that
  fixes what it found do not.
- **TypeScript.** Two spaces, 100 columns, single quotes, trailing commas
  (Prettier). No `any` without a justification in a comment. Never bypass
  `api/backend.ts`.
- **Rust.** `rustfmt` defaults, `clippy -D warnings`. No `unwrap`/`expect` on a
  production path; tests may use them. Errors flow through `AppError`.
- **Comments.** English, rustdoc/JSDoc style, describing current behavior and
  the reason for a non-obvious choice. Do not leave milestone notes, TODO
  archaeology or changelog entries in the source.
- **i18n.** Every user-visible string goes to both dictionaries.
  `npm run check:locales` enforces key and placeholder parity.
- **IPC.** A new or changed DTO updates `catalog/src/**/model.rs`,
  `src/api/contracts.ts`, the typed wrapper, the demo handler and the command
  list in the same change. `npm run check:contracts` enforces the parity.
- **Versions.** The four declarations stay identical; `npm run check:version`
  enforces it.

## Security rules

Never put a personal path, a private art or a credential in a log, a fixture, a
screenshot, an error message or a commit. Keep the seed client's byte caps,
timeouts and retry budget intact. Keep every SQL value a bound parameter. Do
not add a filesystem, shell or dialog capability. Prefer failing closed: an
unparseable source page must raise `SEED_PARSE`, not import nothing quietly.

## Tests

- A defect fix comes with a regression test that fails without the fix.
- Frontend tests render through `src/test/utils.tsx` so the query cache and the
  router are fresh; i18n is initialized by `src/test/setup.ts`.
- Core-crate tests need no WebView. Put domain logic there so it stays testable.
- End-to-end steps run against the browser demo; keep them deterministic by
  pinning language and theme through the persisted store.

## Pull requests

1. Branch from `main`.
2. Keep the diff focused; unrelated formatting belongs in its own commit.
3. Fill in the pull request template, including the verification checklist.
4. Add the regression test.
5. Wait for the required checks.

UI changes: attach light and dark screenshots and check the minimum window size
(980×680).

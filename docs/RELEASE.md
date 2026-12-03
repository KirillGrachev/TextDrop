# Release process

## Version

One version for the whole product, declared in four places:

| File | Field |
| --- | --- |
| `package.json` | `version` |
| `src-tauri/tauri.conf.json` | `version` |
| `src-tauri/Cargo.toml` | `[package] version` |
| `src-tauri/catalog/Cargo.toml` | `[package] version` |

`npm run check:version` fails when they diverge, and the release workflow runs
it before anything is built. Update [CHANGELOG.md](CHANGELOG.md) in the same
commit: one file holds every version, there is no `docs/release-notes/` tree.

## Tauri npm and Rust pairs

The same check pairs the Tauri npm packages with their Rust crates:

| npm package | Rust crate |
| --- | --- |
| `@tauri-apps/api` | `tauri` |
| `@tauri-apps/plugin-clipboard-manager` | `tauri-plugin-clipboard-manager` |

`tauri build` refuses to run when a pair differs in major or minor. It compares
the versions that are actually installed, so the check reads `package-lock.json`
and `Cargo.lock`, not the declared ranges: a caret range that still resolves to
an older minor is exactly how the drift appears.

Nothing else in CI runs the Tauri CLI, so without this check the first place the
mismatch shows up is the release job — after the tag has been pushed. When a
crate is bumped, bump its npm package in the same commit and refresh both
lockfiles.

`Cargo.lock` records both crate versions: run
`cargo check --manifest-path src-tauri/Cargo.toml` after the bump so the
lockfile is refreshed, and commit it.

## Checklist

1. Land all changes on `main` with green CI.
2. Bump the version in the four files, refresh `Cargo.lock`, update
   `CHANGELOG.md`.
3. Compose the release body from that `CHANGELOG.md` entry using
   [RELEASE_NOTES_TEMPLATE.md](RELEASE_NOTES_TEMPLATE.md): add the Install
   paragraph and a commit link on every change bullet. The body lives on the
   GitHub release, not in a file per version — `CHANGELOG.md` is the only
   version history in the repository, as in PhoneBook and LAPS. Check the links:
   a draft release has no public tag page, so `releases/tag/vPREVIOUS` and
   `compare/vPREVIOUS...vX.Y.Z` return 404 for everyone outside the repository.
   When the previous version was never published, link the commit it was built
   from instead.
4. Run the manual window checklist in [TESTING.md](TESTING.md) on Windows and
   Linux, and record the result.
5. Tag and push an annotated tag on the merged commit:

   ```bash
   git tag -a v0.2.0 -m "v0.2.0"
   git push origin v0.2.0
   ```

6. The `Release` workflow verifies the tag against `package.json`, then builds
   the installers on Windows and Linux and attaches them to a **draft**
   release.
7. Open the draft, paste the composed body, check the assets against the
   checksum files, and publish. The body carries no title heading: the release
   name is the tag, and GitHub already shows it.

A tag that does not match the declared version fails the `verify` job, and no
installer is built. That is deliberate: an installer whose file name, About
dialog and binary disagree is worse than a failed run.

## Workflow

`.github/workflows/release.yml`:

| Job | Runner | Produces |
| --- | --- | --- |
| `verify` | `ubuntu-24.04` | Version consistency and the tag gate |
| `bundle` (Windows) | `windows-2025` | NSIS `.exe` and MSI `.msi` |
| `bundle` (Linux) | `ubuntu-24.04` | AppImage and `.deb` |

- Every action is pinned to a verified commit SHA, including `tauri-action`.
- `contents: write` is declared once, at the workflow level, and this is the
  only workflow that holds it.
- `cancel-in-progress` is false: a half-published release is worse than a slow
  one.
- `workflow_dispatch` builds the same bundles as run artifacts without creating
  a release, which is how you test the pipeline.

## Release assets

| Asset | Contents |
| --- | --- |
| `TextDrop_X.Y.Z_x64-setup.exe` | NSIS installer for Windows x64 |
| `TextDrop_X.Y.Z_x64_en-US.msi` | MSI payload for managed deployment |
| `TextDrop_X.Y.Z_amd64.AppImage` | Portable Linux build |
| `TextDrop_X.Y.Z_amd64.deb` | Debian/Ubuntu package |
| `SHA256SUMS-Windows.txt` | SHA-256 of the Windows bundles, written by the same run |
| `SHA256SUMS-Linux.txt` | SHA-256 of the Linux bundles, written by the same run |

The release is named after the tag (`vX.Y.Z`), matching PhoneBook and LAPS.

The same files are also uploaded as run artifacts (`installers-<os>`), so the
run page always shows what was built even when the assets went into a draft.

macOS is not built. `bundle.targets` is `all` for local builds, but CI restricts
the list per platform and no Mac runner is in the matrix.

## Code signing

**Artifacts are not signed.** There is no Authenticode certificate and no Apple
Developer identity on this project.

- Windows SmartScreen shows a warning for an unsigned, low-reputation
  installer. The MSI is not exempt.
- macOS Gatekeeper would refuse an unsigned, unnotarized bundle; this is one of
  the reasons macOS is not shipped.
- Linux packages are unsigned as well; verify the artifact against the run that
  produced it.

Until signing exists, the integrity story is: the tag, the CI run log, the
release assets and their checksums are all produced by the same public workflow
from a pinned toolchain. The `Checksums` step hashes the bundles it just built
and uploads `SHA256SUMS-<OS>.txt` to the release, so a downloader can verify the
file without trusting the transport:

```bash
sha256sum -c SHA256SUMS-Linux.txt --ignore-missing
```

There is no SBOM asset yet. Generating one would mean fetching a generator at
release time, and an unpinned `npx` download is exactly the kind of dependency
this repository is trying to avoid; add it only with a pinned version.

If you add a certificate, keep it in the platform secret store and pass it
through repository secrets — never commit a `.pfx`, a key or a provisioning
profile.

## Rollback

There is no in-place downgrade for the database. To roll a user back:

1. Install the older build.
2. Restore `textdrop.db.pre-v{N}` over `textdrop.db`, or move the data directory
   aside and let the app reseed.

An older build refuses a newer schema with `DB_ERROR` rather than misreading
it, so step 2 is mandatory when a migration was applied.

To withdraw a published release: unpublish it on GitHub (the tag stays), and
add a note to `CHANGELOG.md` explaining which version replaces it. A published
tag is never deleted and re-pushed: someone has already fetched it, and the
checksums they verified belong to those bytes. Cut a new patch version instead.

A tag whose release is still a **draft** may be moved. Nothing was published, so
there is no download anyone could have verified against the old commit. Delete
the tag on both sides, tag the fixed commit and push again:

```bash
git tag -d v0.2.0
git push origin :refs/tags/v0.2.0
git tag -a v0.2.0 -m "v0.2.0"
git push origin v0.2.0
```

Say why in the pull request that fixed the build, so the moved tag is
explainable from the history alone. A draft whose installers were never built
is not a release yet; a version number is only spent once it is published.

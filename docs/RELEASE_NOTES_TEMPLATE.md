# Release notes template

Replace every `X.Y.Z`, file name, commit hash and comparison range. Store the
result as `docs/release-notes/vX.Y.Z.md` and paste it verbatim into the GitHub
release body.

The shape is the one PhoneBook and LAPS use, and it is not negotiable:

- **No H1.** GitHub already shows the release name, which is the tag itself.
- `## Install` — which file a normal user downloads, what the other assets are
  for, and what happens to the user's data on upgrade.
- `## What changed` — `### Features`, `### Fixes` (or `### Fixes and
  hardening`), `### Internal`. Topical `###` headings are fine too when a
  release is mostly one subject.
- `**Full Changelog**` — the compare link, then a blank line.
- `**Note:**` — the signing caveat, plus anything else the downloader must
  know.

Nothing else. Test counts, CI status and compatibility belong in the bullets and
in the Install paragraph, not in separate sections.

Every change bullet ends with the commit link that produced it, written as
`([abc1234](https://github.com/KirillGrachev/TextDrop/commit/abc1234))` — the
short hash in both the label and the URL. When a pull request landed as one
squash commit, link that squash commit. The commit body itself must be a plain
description: no nested commit titles and no `* feat:` / `* fix:` lines.

```markdown
## Install

Normal users: use `TextDrop_X.Y.Z_x64-setup.exe`. The
`TextDrop_X.Y.Z_x64_en-US.msi` is the MSI payload for managed deployment.
Linux: `TextDrop_X.Y.Z_amd64.AppImage` runs without installation,
`TextDrop_X.Y.Z_amd64.deb` installs through apt. Verify the download against
`SHA256SUMS-Windows.txt` / `SHA256SUMS-Linux.txt`, written by the same run that
built the installers.

Upgrading keeps <what survives>: <schema version, migration or "no migration">.

## What changed

### Features

- **Feature name:** what changed and why it matters
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/abc1234)).

### Fixes

- **Fixed behaviour:** what was broken and what is different now
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/abc1234)).

### Internal

- Tests, CI, dependency or documentation change
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/abc1234)).

**Full Changelog**: https://github.com/KirillGrachev/TextDrop/compare/vPREVIOUS...vX.Y.Z

**Note:** the binaries are not code-signed; Windows SmartScreen may show a
warning.
```

Every `###` change bullet needs its own commit link. A section heading does not.
Check the links before publishing: a draft release has no public tag page, so a
`vPREVIOUS` that was never published has to be replaced by the commit it was
built from.

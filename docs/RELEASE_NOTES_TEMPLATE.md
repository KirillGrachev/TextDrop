# Release notes template

Replace every `X.Y.Z`, file name, commit hash and comparison range. Keep the
same section order as the GitHub releases and store the result as
`docs/release-notes/vX.Y.Z.md`.

Every change bullet must end with the commit link that produced it. When a pull
request landed as one squash commit, link that squash commit. The commit body
itself must be a plain description: no nested commit titles and no
`* feat:` / `* fix:` lines.

```markdown
## Install

Windows: `TextDrop_X.Y.Z_x64-setup.exe`. The
`TextDrop_X.Y.Z_x64_en-US.msi` is the MSI payload for managed deployment.
Linux: `TextDrop_X.Y.Z_amd64.AppImage` runs without installation,
`TextDrop_X.Y.Z_amd64.deb` installs through apt.

Verify the download against `SHA256SUMS-Windows.txt` / `SHA256SUMS-Linux.txt`
from the same release. The binaries are not code-signed; Windows SmartScreen
may show a warning.

## What changed

### Features

- **Feature name:** what changed and why it matters
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/<full-sha>))

### Fixes

- **Fixed behaviour:** what was broken and what is different now
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/<full-sha>))

### Internal

- Tests, CI, dependency or documentation change
  ([abc1234](https://github.com/KirillGrachev/TextDrop/commit/<full-sha>))

## Data and compatibility

- Schema version: N. Migration from N-1 takes a snapshot before it runs.
- Anything a user must do before or after upgrading, or "no action required".

## Verification

- CI: <link to the green run on the tag>
- Manual checklist: Windows 11 <build>, Ubuntu 24.04 — passed / notes

**Full Changelog**: https://github.com/KirillGrachev/TextDrop/compare/vPREVIOUS...vX.Y.Z
```

Every `###` change bullet needs its own commit link. A section heading does not.

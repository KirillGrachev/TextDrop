# TextDrop

A local text-art catalog for game chat: search ASCII art, copy it in one click
and keep your own collection. Built with Tauri 2, React 19/TypeScript and Rust
on an offline SQLite catalog. The starter collection is parsed once from
valoranttextart.com on first run; there is no TextDrop server.

- [Documentation](docs/README.md) — features, stack, setup and checks
- [Architecture](docs/ARCHITECTURE.md) — the crate split and the IPC contract
- [Latest release](https://github.com/KirillGrachev/TextDrop/releases/latest)
- [Changelog](docs/CHANGELOG.md)
- [Security policy](SECURITY.md)

## Quick start

Requirements: Node.js 22.12+, Rust stable (MSRV 1.89), and the Tauri 2 platform
dependencies — WebView2 Runtime on Windows, `libwebkit2gtk-4.1-dev` on Linux.
See [docs/BUILD.md](docs/BUILD.md) for the exact package lists.

```bash
npm ci
npm run tauri dev      # desktop window with hot reload (Vite on port 1420)
```

Browser demo mode, without Tauri, Rust or a network seed:

```bash
npm run dev
```

Checks before a pull request:

```bash
npm run format:check && npm run typecheck && npm run lint
npm test && npm run test:e2e
cargo test --manifest-path src-tauri/Cargo.toml -p textdrop-catalog
```

MIT licensed — see [LICENSE](LICENSE).

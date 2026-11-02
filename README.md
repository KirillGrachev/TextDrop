# TextDrop

Локальный каталог текстового арта: копируй, сохраняй и делись ASCII-артом.
Tauri 2 + React 19 + Rust, офлайн-каталог на SQLite, стартовое наполнение —
одноразовый парсинг valoranttextart.com при первом запуске. Без собственного сервера.

> Баннер и скриншоты добавит автор. Статус работ и архитектура — у команды в рабочих заметках.

## Разработка

```bash
npm install
npm run tauri dev      # окно приложения с горячим релоадом (порт vite 1420)
npm run test:run       # vitest
cargo test --manifest-path src-tauri/Cargo.toml
```

//! Tauri build script: embeds the config, the icons and the frontend assets.
//! tauri-build declares its own inputs, including the window and bundle icons.

fn main() {
    tauri_build::build();
}

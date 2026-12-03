//! Binary entry point. Deliberately thin: all logic lives in the `app_lib`
//! library so integration tests can reuse it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    app_lib::run();
}

//! TextDrop core: the local catalog and the source parser, without Tauri.
//!
//! The crate is deliberately free of GUI dependencies so the whole domain can
//! be compiled and tested on a bare runner (`cargo test -p textdrop-catalog`),
//! and so a future fuzz target can reach the parser without linking a WebView.
//!
//! Layers:
//! - [`error`] — one error type with a stable code for the frontend contract;
//! - [`db`] — SQLite catalog: schema, migrations, reads and writes;
//! - [`seed`] — source client, browse-page parser and the seeding orchestrator.
//!
//! The application crate (`textdrop`) owns everything Tauri-specific: window
//! lifecycle, IPC commands and the event sink that forwards [`seed::SeedEvent`]
//! to the UI.

pub mod db;
pub mod error;
pub mod seed;

pub use error::AppError;

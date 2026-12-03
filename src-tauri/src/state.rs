//! Shared application state: the catalog handle and the seeding flags.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use textdrop_catalog::db::Catalog;
use textdrop_catalog::error::AppError;

/// Tauri-managed state. Every field is cheap to clone or lock briefly.
pub struct AppState {
    /// Local catalog database.
    pub catalog: Catalog,
    /// Whether a seeding run is in flight. Guards against concurrent runs.
    seed_running: Arc<AtomicBool>,
    /// Message of the last failed seeding attempt (banner and status).
    last_seed_error: Mutex<Option<String>>,
    /// Set when the interface reports readiness, read by the reveal fallback.
    window_shown: Arc<AtomicBool>,
}

impl AppState {
    /// Open the database in the application data directory and build the state.
    pub fn open(data_dir: &Path) -> Result<Self, AppError> {
        Ok(Self {
            catalog: Catalog::open(data_dir)?,
            seed_running: Arc::new(AtomicBool::new(false)),
            last_seed_error: Mutex::new(None),
            window_shown: Arc::new(AtomicBool::new(false)),
        })
    }

    /// Claim the seeding slot, or `None` when a run is already in flight.
    ///
    /// The returned guard clears the flag on drop, including on panic and on
    /// cancellation of the seeding future. The previous implementation reset
    /// the flag only on the normal return path, so one panic left the
    /// application permanently convinced a seed was running.
    pub fn try_begin_seed(&self) -> Option<SeedRunGuard> {
        self.seed_running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| SeedRunGuard {
                flag: Arc::clone(&self.seed_running),
            })
    }

    /// Handle to the readiness flag shared with the reveal fallback.
    pub fn window_shown(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.window_shown)
    }

    /// Whether a seeding run is in flight.
    pub fn seed_running(&self) -> bool {
        self.seed_running.load(Ordering::Acquire)
    }

    /// Message of the last failed run, if any.
    pub fn last_seed_error(&self) -> Option<String> {
        self.last_seed_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Record the outcome of a run: `None` clears the banner.
    pub fn set_last_seed_error(&self, message: Option<String>) {
        *self
            .last_seed_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = message;
    }
}

/// Releases the seeding slot when dropped.
pub struct SeedRunGuard {
    flag: Arc<AtomicBool>,
}

impl Drop for SeedRunGuard {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        AppState {
            catalog: Catalog::open_in_memory().unwrap(),
            seed_running: Arc::new(AtomicBool::new(false)),
            last_seed_error: Mutex::new(None),
            window_shown: Arc::new(AtomicBool::new(false)),
        }
    }

    #[test]
    fn only_one_run_can_hold_the_slot() {
        let state = state();
        let guard = state.try_begin_seed().expect("first claim succeeds");
        assert!(state.seed_running());
        assert!(state.try_begin_seed().is_none(), "second claim is refused");
        drop(guard);
        assert!(!state.seed_running());
        assert!(state.try_begin_seed().is_some());
    }

    #[test]
    fn unwinding_releases_the_slot() {
        let state = state();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = state.try_begin_seed().unwrap();
            panic!("seed task blew up");
        }));
        assert!(result.is_err());
        assert!(
            !state.seed_running(),
            "a panicking run must not leave the flag set"
        );
    }

    #[test]
    fn error_slot_survives_a_poisoned_mutex() {
        let state = state();
        state.set_last_seed_error(Some("offline".into()));
        assert_eq!(state.last_seed_error().as_deref(), Some("offline"));
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = state.last_seed_error.lock().unwrap();
            panic!("poison the status mutex");
        }));
        // A poisoned status mutex must not take the whole application down.
        assert_eq!(state.last_seed_error().as_deref(), Some("offline"));
        state.set_last_seed_error(None);
        assert_eq!(state.last_seed_error(), None);
    }
}

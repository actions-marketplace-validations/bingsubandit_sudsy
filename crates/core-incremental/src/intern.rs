//! Equal per-file values stored once.
//!
//! concept: none (infrastructure: memory of a large run)

use std::sync::{Arc, Mutex};

/// The distinct values of one kind that are alive, so that the memos of thousands of files that
/// resolve to the same options or rule settings share one allocation. A value nobody else holds
/// is dropped at the next insertion.
pub struct Interner<T>(Mutex<Vec<Arc<T>>>);

impl<T: PartialEq> Interner<T> {
    pub const fn new() -> Self {
        Interner(Mutex::new(Vec::new()))
    }

    pub fn intern(&self, value: T) -> Arc<T> {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(found) = all.iter().find(|a| ***a == value) {
            return found.clone();
        }
        all.retain(|a| Arc::strong_count(a) > 1);
        let new = Arc::new(value);
        all.push(new.clone());
        new
    }
}

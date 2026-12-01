//! The crate's integration tests: one test binary instead of one per file.

mod background;
mod common;
mod csharp;
mod directory;
mod enabled;
mod index_rules;
#[cfg(feature = "pack-mode")]
mod languages;
mod responsiveness;
mod session;

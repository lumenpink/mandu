//! Mandu Core — Cérebro desacoplado do cofre, SQLite in-memory (FTS5) e resolvedor de notas.

pub mod about;
pub mod autocomplete;
pub mod blocks;
pub mod citations;
pub mod config;
#[cfg(feature = "storage-local")]
pub mod db;
pub mod editor_lists;
pub mod joaju_ffi;
pub mod linter;
#[cfg(feature = "storage-mocambo")]
pub mod mocambo;
#[cfg(feature = "storage-local")]
pub mod peek;
pub mod preview;
pub mod refs;
pub mod service;
pub mod shell;
pub mod updater;
pub mod vault;

/// Versão do núcleo Mandu Core
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

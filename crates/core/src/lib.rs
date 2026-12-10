//! appofholding core: AppImage parsing, library database and desktop integration.

pub mod appstream;
pub mod assets;
pub mod check;
pub mod config;
pub mod db;
pub mod defaults;
pub mod delta;
pub mod desktop;
pub mod download;
mod elf;
pub mod engine;
pub mod error;
pub mod extract;
#[cfg(any(test, feature = "fixtures"))]
pub mod fixture;
pub mod hauler;
pub mod http;
pub mod icon;
pub mod image;
pub mod import;
pub mod launch;
pub mod library;
pub mod notify;
pub mod paths;
pub mod profiles;
pub mod providers;
pub mod running;
pub mod sandbox;
pub mod scan;
pub mod schedule;
pub mod selfupdate;
pub mod source;
pub mod suggest;
pub mod updates;
pub mod uq_diag;
pub mod uq_fs;
// uQ's uq-handoff kit (vendored unchanged): oysterAV's and hauler's contracts.
#[rustfmt::skip]
pub mod uq_handoff;
pub mod version;

pub use db::{AppRecord, SourceRecord};
pub use error::{Error, Result};
pub use library::{AddOptions, FilePolicy, Install, Library, inspect};
pub use paths::Dirs;

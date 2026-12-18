//! LenEditor core.
//!
//! Every change to a document is a [`Command`]. Commands are created through a
//! [`Registry`] from an id and JSON parameters, so the same path serves the UI,
//! presets (`.lenpreset`), batch, macros, the CLI and, later, the AI assistant.
//! Applied commands go into a [`History`] that gives unlimited undo/redo.

mod command;
mod history;
mod registry;

pub use command::{Command, CommandError};
pub use history::{History, HistoryEntry};
pub use registry::{CommandSpec, ParamKind, ParamSpec, Registry};
pub mod preset;

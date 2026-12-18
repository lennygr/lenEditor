use thiserror::Error;

/// Errors raised while building or applying a command.
#[derive(Debug, Error, PartialEq)]
pub enum CommandError {
    #[error("unknown command `{0}`")]
    UnknownCommand(String),
    #[error("missing parameter `{0}`")]
    MissingParam(String),
    #[error("unknown parameter `{0}`")]
    UnknownParam(String),
    #[error("parameter `{name}`: {reason}")]
    InvalidParam { name: String, reason: String },
    #[error("{0}")]
    Failed(String),
}

/// A reversible change to a document of type `D`.
pub trait Command<D>: Send {
    /// Registry id, e.g. `photo.develop.set`.
    fn id(&self) -> &'static str;
    /// Translation key of the label shown in the history panel.
    fn label_key(&self) -> &'static str;
    /// Applies the change. On error the document must be left unchanged.
    fn apply(&mut self, doc: &mut D) -> Result<(), CommandError>;
    /// Reverts a previous successful [`Command::apply`].
    fn revert(&mut self, doc: &mut D);
    /// Merges `next` into `self` when both describe one continuous gesture
    /// (e.g. dragging a slider). Returns `true` when merged.
    fn merge(&mut self, _next: &dyn Command<D>) -> bool {
        false
    }
    /// Downcast support for [`Command::merge`].
    fn as_any(&self) -> &dyn std::any::Any;
}

use crate::{Command, CommandError};

/// One entry of the visible history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: &'static str,
    pub label_key: &'static str,
}

/// Unlimited undo/redo over a document of type `D`.
pub struct History<D> {
    done: Vec<Box<dyn Command<D>>>,
    undone: Vec<Box<dyn Command<D>>>,
    /// When `true`, the next execute may merge into the last command.
    merge_open: bool,
}

impl<D> Default for History<D> {
    fn default() -> Self {
        Self {
            done: Vec::new(),
            undone: Vec::new(),
            merge_open: false,
        }
    }
}

impl<D> History<D> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies `cmd` and records it. Clears the redo stack.
    pub fn execute(
        &mut self,
        doc: &mut D,
        mut cmd: Box<dyn Command<D>>,
    ) -> Result<(), CommandError> {
        cmd.apply(doc)?;
        self.undone.clear();
        if self.merge_open
            && let Some(last) = self.done.last_mut()
            && last.merge(cmd.as_ref())
        {
            return Ok(());
        }
        self.done.push(cmd);
        Ok(())
    }

    /// Starts a continuous gesture: following executes merge when the command allows it.
    pub fn begin_gesture(&mut self) {
        self.merge_open = true;
    }

    /// Ends a continuous gesture.
    pub fn end_gesture(&mut self) {
        self.merge_open = false;
    }

    pub fn undo(&mut self, doc: &mut D) -> bool {
        self.merge_open = false;
        match self.done.pop() {
            Some(mut cmd) => {
                cmd.revert(doc);
                self.undone.push(cmd);
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self, doc: &mut D) -> Result<bool, CommandError> {
        self.merge_open = false;
        match self.undone.pop() {
            Some(mut cmd) => {
                if let Err(e) = cmd.apply(doc) {
                    self.undone.push(cmd);
                    return Err(e);
                }
                self.done.push(cmd);
                Ok(true)
            }
            None => Ok(false),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.done.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.undone.is_empty()
    }

    /// Applied commands, oldest first.
    pub fn entries(&self) -> Vec<HistoryEntry> {
        self.done
            .iter()
            .map(|c| HistoryEntry {
                id: c.id(),
                label_key: c.label_key(),
            })
            .collect()
    }
}

//! `.lenpreset` files: an open JSON list of registry commands.
//! The format is documented in `docs/PRESET_FORMAT.md`.

use serde::Deserialize;
use serde_json::Value;

use crate::{Command, CommandError, Registry};

/// The schema version this build reads.
pub const FORMAT_VERSION: u32 = 1;
/// The `format` field every preset carries.
pub const FORMAT_ID: &str = "leneditor.preset";
/// Upper bound on steps, so a pasted preset cannot exhaust memory.
pub const MAX_STEPS: usize = 256;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preset {
    pub format: String,
    pub version: u32,
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// `photo`, `video`, `audio`, `export` or `mixed`.
    pub target: String,
    #[serde(default)]
    pub author: Option<String>,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub command: String,
    #[serde(default)]
    pub params: Value,
}

/// Errors with a step index, so the UI can point at the line.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PresetError {
    #[error("not valid JSON or wrong shape: {0}")]
    Parse(String),
    #[error("not a LenEditor preset (format must be `{FORMAT_ID}`)")]
    WrongFormat,
    #[error("preset version {0} is newer than this app supports ({FORMAT_VERSION})")]
    TooNew(u32),
    #[error("unknown target `{0}`")]
    BadTarget(String),
    #[error("too many steps ({0}, max {MAX_STEPS})")]
    TooManySteps(usize),
    #[error("step {index}: command `{command}` is not allowed in presets")]
    NotAllowed { index: usize, command: String },
    #[error("step {index}: {source}")]
    Step { index: usize, source: CommandError },
}

impl Preset {
    pub fn parse(text: &str) -> Result<Self, PresetError> {
        let p: Preset =
            serde_json::from_str(text).map_err(|e| PresetError::Parse(e.to_string()))?;
        if p.format != FORMAT_ID {
            return Err(PresetError::WrongFormat);
        }
        if p.version > FORMAT_VERSION {
            return Err(PresetError::TooNew(p.version));
        }
        if !matches!(
            p.target.as_str(),
            "photo" | "video" | "audio" | "export" | "mixed"
        ) {
            return Err(PresetError::BadTarget(p.target));
        }
        if p.steps.len() > MAX_STEPS {
            return Err(PresetError::TooManySteps(p.steps.len()));
        }
        Ok(p)
    }

    /// Validates every step and builds the commands, without applying them.
    pub fn build<D>(
        &self,
        registry: &Registry<D>,
    ) -> Result<Vec<Box<dyn Command<D>>>, PresetError> {
        self.steps
            .iter()
            .enumerate()
            .map(|(index, s)| {
                let spec = registry.get(&s.command).ok_or(PresetError::Step {
                    index,
                    source: CommandError::UnknownCommand(s.command.clone()),
                })?;
                if !spec.preset_safe {
                    return Err(PresetError::NotAllowed {
                        index,
                        command: s.command.clone(),
                    });
                }
                registry
                    .build(&s.command, &s.params)
                    .map_err(|source| PresetError::Step { index, source })
            })
            .collect()
    }
}

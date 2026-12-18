use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::{Command, CommandError};

/// Kind and limits of one command parameter.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ParamKind {
    Number {
        min: f64,
        max: f64,
        default: f64,
    },
    Bool {
        default: bool,
    },
    Choice {
        options: &'static [&'static str],
        default: &'static str,
    },
}

/// A named parameter with its kind and limits.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParamSpec {
    pub name: &'static str,
    #[serde(flatten)]
    pub kind: ParamKind,
}

type Builder<D> = fn(&Map<String, Value>) -> Result<Box<dyn Command<D>>, CommandError>;

/// Description of a registered command.
pub struct CommandSpec<D> {
    pub id: &'static str,
    pub label_key: &'static str,
    pub params: &'static [ParamSpec],
    /// Allowed in `.lenpreset` files.
    pub preset_safe: bool,
    pub build: Builder<D>,
}

/// The single command registry of a document type.
pub struct Registry<D> {
    specs: BTreeMap<&'static str, CommandSpec<D>>,
}

impl<D> Default for Registry<D> {
    fn default() -> Self {
        Self {
            specs: BTreeMap::new(),
        }
    }
}

impl<D> Registry<D> {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a command. Panics on a duplicate id (programming error).
    pub fn register(&mut self, spec: CommandSpec<D>) {
        let id = spec.id;
        assert!(
            self.specs.insert(id, spec).is_none(),
            "duplicate command id `{id}`"
        );
    }

    pub fn get(&self, id: &str) -> Option<&CommandSpec<D>> {
        self.specs.get(id)
    }

    pub fn specs(&self) -> impl Iterator<Item = &CommandSpec<D>> {
        self.specs.values()
    }

    /// Validates `params` against the spec and builds the command.
    pub fn build(&self, id: &str, params: &Value) -> Result<Box<dyn Command<D>>, CommandError> {
        let spec = self
            .get(id)
            .ok_or_else(|| CommandError::UnknownCommand(id.to_owned()))?;
        let empty = Map::new();
        let map = match params {
            Value::Object(m) => m,
            Value::Null => &empty,
            _ => {
                return Err(CommandError::InvalidParam {
                    name: "params".into(),
                    reason: "must be an object".into(),
                });
            }
        };
        validate(spec.params, map)?;
        (spec.build)(map)
    }
}

fn validate(specs: &[ParamSpec], map: &Map<String, Value>) -> Result<(), CommandError> {
    if let Some(k) = map
        .keys()
        .find(|k| !specs.iter().any(|s| s.name == k.as_str()))
    {
        return Err(CommandError::UnknownParam(k.clone()));
    }
    for s in specs {
        let Some(v) = map.get(s.name) else { continue };
        let bad = |reason: String| CommandError::InvalidParam {
            name: s.name.into(),
            reason,
        };
        match &s.kind {
            ParamKind::Number { min, max, .. } => {
                let n = v.as_f64().ok_or_else(|| bad("expected a number".into()))?;
                if !n.is_finite() || n < *min || n > *max {
                    return Err(bad(format!("{n} is outside {min}..={max}")));
                }
            }
            ParamKind::Bool { .. } => {
                v.as_bool()
                    .ok_or_else(|| bad("expected true or false".into()))?;
            }
            ParamKind::Choice { options, .. } => {
                let c = v.as_str().ok_or_else(|| bad("expected a string".into()))?;
                if !options.contains(&c) {
                    return Err(bad(format!("`{c}` is not one of {options:?}")));
                }
            }
        }
    }
    Ok(())
}

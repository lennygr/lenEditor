//! Photo develop model (Lightroom-style, non-destructive).
//!
//! Phase 0 holds only a few global sliders to prove the command path end to end:
//! UI slider → registry command → history → CPU reference render.

use len_core::{Command, CommandError, CommandSpec, ParamKind, ParamSpec, Registry};
use serde::{Deserialize, Serialize};

/// Non-destructive develop settings of one photo.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct DevelopSettings {
    /// Stops, -5..=5.
    pub exposure: f32,
    /// -100..=100.
    pub contrast: f32,
    /// -100..=100 (relative warm/cool shift).
    pub temperature: f32,
    /// -100..=100.
    pub saturation: f32,
}

/// The develop parameters exposed as commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DevelopParam {
    Exposure,
    Contrast,
    Temperature,
    Saturation,
}

impl DevelopParam {
    pub const ALL: [DevelopParam; 4] = [
        Self::Exposure,
        Self::Contrast,
        Self::Temperature,
        Self::Saturation,
    ];

    pub fn command_id(self) -> &'static str {
        match self {
            Self::Exposure => "photo.develop.exposure",
            Self::Contrast => "photo.develop.contrast",
            Self::Temperature => "photo.develop.temperature",
            Self::Saturation => "photo.develop.saturation",
        }
    }

    /// Translation key of the slider label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Exposure => "develop-exposure",
            Self::Contrast => "develop-contrast",
            Self::Temperature => "develop-temperature",
            Self::Saturation => "develop-saturation",
        }
    }

    pub fn range(self) -> (f32, f32) {
        match self {
            Self::Exposure => (-5.0, 5.0),
            _ => (-100.0, 100.0),
        }
    }

    pub fn get(self, s: &DevelopSettings) -> f32 {
        match self {
            Self::Exposure => s.exposure,
            Self::Contrast => s.contrast,
            Self::Temperature => s.temperature,
            Self::Saturation => s.saturation,
        }
    }

    fn slot(self, s: &mut DevelopSettings) -> &mut f32 {
        match self {
            Self::Exposure => &mut s.exposure,
            Self::Contrast => &mut s.contrast,
            Self::Temperature => &mut s.temperature,
            Self::Saturation => &mut s.saturation,
        }
    }
}

/// Sets one develop parameter. Consecutive sets of the same parameter merge
/// (one history entry per slider drag).
pub struct SetDevelop {
    pub param: DevelopParam,
    pub value: f32,
    old: Option<f32>,
}

impl SetDevelop {
    pub fn new(param: DevelopParam, value: f32) -> Self {
        Self {
            param,
            value,
            old: None,
        }
    }
}

impl Command<DevelopSettings> for SetDevelop {
    fn id(&self) -> &'static str {
        self.param.command_id()
    }
    fn label_key(&self) -> &'static str {
        self.param.label_key()
    }
    fn apply(&mut self, doc: &mut DevelopSettings) -> Result<(), CommandError> {
        let (lo, hi) = self.param.range();
        if !(lo..=hi).contains(&self.value) {
            return Err(CommandError::InvalidParam {
                name: "value".into(),
                reason: format!("outside {lo}..={hi}"),
            });
        }
        let slot = self.param.slot(doc);
        self.old.get_or_insert(*slot);
        *slot = self.value;
        Ok(())
    }
    fn revert(&mut self, doc: &mut DevelopSettings) {
        if let Some(old) = self.old {
            *self.param.slot(doc) = old;
        }
    }
    fn merge(&mut self, next: &dyn Command<DevelopSettings>) -> bool {
        match next.as_any().downcast_ref::<SetDevelop>() {
            Some(n) if n.param == self.param => {
                self.value = n.value;
                true
            }
            _ => false,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

macro_rules! develop_spec {
    ($param:expr, $min:expr, $max:expr) => {{
        const P: &[ParamSpec] = &[ParamSpec {
            name: "value",
            kind: ParamKind::Number {
                min: $min,
                max: $max,
                default: 0.0,
            },
        }];
        CommandSpec {
            id: $param.command_id(),
            label_key: $param.label_key(),
            params: P,
            preset_safe: true,
            build: |p| {
                let v = p
                    .get("value")
                    .and_then(|v| v.as_f64())
                    .ok_or(CommandError::MissingParam("value".into()))?;
                Ok(Box::new(SetDevelop::new($param, v as f32)))
            },
        }
    }};
}

/// Registers the photo develop commands.
pub fn register(r: &mut Registry<DevelopSettings>) {
    r.register(develop_spec!(DevelopParam::Exposure, -5.0, 5.0));
    r.register(develop_spec!(DevelopParam::Contrast, -100.0, 100.0));
    r.register(develop_spec!(DevelopParam::Temperature, -100.0, 100.0));
    r.register(develop_spec!(DevelopParam::Saturation, -100.0, 100.0));
}

/// Procedural demo image in linear light, `u`/`v` in 0..1. Used where no photo is loaded
/// (no bundled media) and by the GPU-vs-CPU golden test. The WGSL twin is in len-render.
pub fn demo_pixel(u: f32, v: f32) -> [f32; 3] {
    [
        0.02 + 0.5 * u * u,
        0.05 + 0.3 * (1.0 - v),
        0.08 + 0.4 * v * (1.0 - u),
    ]
}

/// CPU reference: applies `s` to one linear-light RGB pixel. The GPU path
/// (len-render, wgpu) must match this within tolerance in golden tests.
pub fn develop_pixel(s: &DevelopSettings, rgb: [f32; 3]) -> [f32; 3] {
    let gain = 2f32.powf(s.exposure);
    let t = s.temperature / 100.0 * 0.2;
    let mut c = [
        rgb[0] * gain * (1.0 + t),
        rgb[1] * gain,
        rgb[2] * gain * (1.0 - t),
    ];
    let k = 1.0 + s.contrast / 100.0;
    let pivot = 0.18;
    for v in &mut c {
        *v = (pivot * (v.max(0.0) / pivot).powf(k)).max(0.0);
    }
    let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let sat = 1.0 + s.saturation / 100.0;
    c.map(|v| (luma + (v - luma) * sat).max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use len_core::{History, preset::Preset};

    #[test]
    fn neutral_settings_are_identity() {
        let p = [0.1, 0.18, 0.7];
        let out = develop_pixel(&DevelopSettings::default(), p);
        for i in 0..3 {
            assert!((out[i] - p[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn plus_one_stop_doubles() {
        let s = DevelopSettings {
            exposure: 1.0,
            ..Default::default()
        };
        assert!((develop_pixel(&s, [0.18; 3])[1] - 0.36).abs() < 1e-5);
    }

    #[test]
    fn preset_applies_and_undoes() {
        let mut r = Registry::new();
        register(&mut r);
        let p = Preset::parse(
            r#"{"format":"leneditor.preset","version":1,"name":"Caldo","target":"photo",
                "steps":[{"command":"photo.develop.temperature","params":{"value":15}},
                         {"command":"photo.develop.exposure","params":{"value":0.3}}]}"#,
        )
        .unwrap();
        let mut doc = DevelopSettings::default();
        let mut h = History::new();
        for c in p.build(&r).unwrap() {
            h.execute(&mut doc, c).unwrap();
        }
        assert_eq!(doc.temperature, 15.0);
        assert!((doc.exposure - 0.3).abs() < 1e-6);
        while h.undo(&mut doc) {}
        assert_eq!(doc, DevelopSettings::default());
    }

    #[test]
    fn preset_out_of_range_names_the_step() {
        let mut r = Registry::new();
        register(&mut r);
        let p = Preset::parse(
            r#"{"format":"leneditor.preset","version":1,"name":"x","target":"photo",
                "steps":[{"command":"photo.develop.exposure","params":{"value":50}}]}"#,
        )
        .unwrap();
        assert!(matches!(
            p.build(&r),
            Err(len_core::preset::PresetError::Step { index: 0, .. })
        ));
    }
}

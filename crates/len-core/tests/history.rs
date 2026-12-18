use len_core::*;
use serde_json::json;

#[derive(Default)]
struct Doc {
    value: f64,
}

struct Set {
    new: f64,
    old: f64,
}

impl Command<Doc> for Set {
    fn id(&self) -> &'static str {
        "test.set"
    }
    fn label_key(&self) -> &'static str {
        "cmd-test-set"
    }
    fn apply(&mut self, doc: &mut Doc) -> Result<(), CommandError> {
        self.old = doc.value;
        doc.value = self.new;
        Ok(())
    }
    fn revert(&mut self, doc: &mut Doc) {
        doc.value = self.old;
    }
    fn merge(&mut self, next: &dyn Command<Doc>) -> bool {
        match next.as_any().downcast_ref::<Set>() {
            Some(n) => {
                self.new = n.new;
                true
            }
            None => false,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const PARAMS: &[ParamSpec] = &[ParamSpec {
    name: "value",
    kind: ParamKind::Number {
        min: -5.0,
        max: 5.0,
        default: 0.0,
    },
}];

fn registry() -> Registry<Doc> {
    let mut r = Registry::new();
    r.register(CommandSpec {
        id: "test.set",
        label_key: "cmd-test-set",
        params: PARAMS,
        preset_safe: true,
        build: |p| {
            Ok(Box::new(Set {
                new: p.get("value").and_then(|v| v.as_f64()).unwrap_or(0.0),
                old: 0.0,
            }))
        },
    });
    r
}

#[test]
fn undo_redo_roundtrip() {
    let r = registry();
    let mut doc = Doc::default();
    let mut h = History::new();
    h.execute(
        &mut doc,
        r.build("test.set", &json!({"value": 1.0})).unwrap(),
    )
    .unwrap();
    h.execute(
        &mut doc,
        r.build("test.set", &json!({"value": 2.0})).unwrap(),
    )
    .unwrap();
    assert_eq!(doc.value, 2.0);
    assert!(h.undo(&mut doc));
    assert_eq!(doc.value, 1.0);
    assert!(h.undo(&mut doc));
    assert_eq!(doc.value, 0.0);
    assert!(!h.undo(&mut doc));
    assert!(h.redo(&mut doc).unwrap());
    assert_eq!(doc.value, 1.0);
    assert_eq!(h.entries().len(), 1);
}

#[test]
fn new_command_clears_redo() {
    let r = registry();
    let mut doc = Doc::default();
    let mut h = History::new();
    h.execute(
        &mut doc,
        r.build("test.set", &json!({"value": 1.0})).unwrap(),
    )
    .unwrap();
    h.undo(&mut doc);
    h.execute(
        &mut doc,
        r.build("test.set", &json!({"value": 3.0})).unwrap(),
    )
    .unwrap();
    assert!(!h.can_redo());
}

#[test]
fn gesture_merges_into_one_entry() {
    let r = registry();
    let mut doc = Doc::default();
    let mut h = History::new();
    h.begin_gesture();
    for v in [0.5, 1.0, 1.5] {
        h.execute(
            &mut doc,
            r.build("test.set", &json!({ "value": v })).unwrap(),
        )
        .unwrap();
    }
    h.end_gesture();
    assert_eq!(h.entries().len(), 1);
    h.undo(&mut doc);
    assert_eq!(doc.value, 0.0);
}

#[test]
fn validation_rejects_bad_params() {
    let r = registry();
    assert!(matches!(
        r.build("nope", &json!({})),
        Err(CommandError::UnknownCommand(_))
    ));
    assert!(matches!(
        r.build("test.set", &json!({"value": 9.0})),
        Err(CommandError::InvalidParam { .. })
    ));
    assert!(matches!(
        r.build("test.set", &json!({"value": "x"})),
        Err(CommandError::InvalidParam { .. })
    ));
    assert!(matches!(
        r.build("test.set", &json!({"other": 1})),
        Err(CommandError::UnknownParam(_))
    ));
}

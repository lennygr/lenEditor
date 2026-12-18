use len_core::preset::{Preset, PresetError};

#[test]
fn rejects_wrong_format_and_unknown_fields() {
    assert_eq!(
        Preset::parse(r#"{"format":"x","version":1,"name":"a","target":"photo","steps":[]}"#)
            .unwrap_err(),
        PresetError::WrongFormat
    );
    assert!(matches!(
        Preset::parse(
            r#"{"format":"leneditor.preset","version":1,"name":"a","target":"photo","steps":[],"run":"rm -rf"}"#
        ),
        Err(PresetError::Parse(_))
    ));
    assert_eq!(
        Preset::parse(
            r#"{"format":"leneditor.preset","version":99,"name":"a","target":"photo","steps":[]}"#
        )
        .unwrap_err(),
        PresetError::TooNew(99)
    );
}

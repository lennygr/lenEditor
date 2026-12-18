//! Minimal C ABI used by the Phase 0 iOS shell to prove the Rust core links and runs on iPhone.
//! Replaced by UniFFI bindings (option B) or by an egui entry point (option A) after the spike.

#![allow(unsafe_code)]

mod preview;
pub use preview::LenPreview;

use len_core::{History, Registry};
use len_photo::{DevelopParam, DevelopSettings};

pub struct LenSession {
    registry: Registry<DevelopSettings>,
    doc: DevelopSettings,
    history: History<DevelopSettings>,
}

#[unsafe(no_mangle)]
pub extern "C" fn len_session_new() -> *mut LenSession {
    let mut registry = Registry::new();
    len_photo::register(&mut registry);
    Box::into_raw(Box::new(LenSession {
        registry,
        doc: DevelopSettings::default(),
        history: History::new(),
    }))
}

/// # Safety
/// `s` must come from [`len_session_new`] and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_session_free(s: *mut LenSession) {
    if !s.is_null() {
        drop(unsafe { Box::from_raw(s) });
    }
}

/// Sets the exposure (stops) through the command registry. Returns false if rejected.
/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_set_exposure(s: *mut LenSession, stops: f32) -> bool {
    let Some(s) = (unsafe { s.as_mut() }) else {
        return false;
    };
    let Ok(cmd) = s.registry.build(
        DevelopParam::Exposure.command_id(),
        &serde_json::json!({ "value": stops }),
    ) else {
        return false;
    };
    s.history.execute(&mut s.doc, cmd).is_ok()
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_undo(s: *mut LenSession) -> bool {
    unsafe { s.as_mut() }.is_some_and(|s| s.history.undo(&mut s.doc))
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_exposure(s: *const LenSession) -> f32 {
    unsafe { s.as_ref() }.map_or(0.0, |s| s.doc.exposure)
}

fn develop_param(i: u32) -> Option<DevelopParam> {
    DevelopParam::ALL.get(i as usize).copied()
}

/// Sets develop parameter `param` (0 exposure, 1 contrast, 2 temperature, 3 saturation)
/// through the command registry. Returns false if rejected.
/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_set_develop(s: *mut LenSession, param: u32, value: f32) -> bool {
    let (Some(s), Some(p)) = (unsafe { s.as_mut() }, develop_param(param)) else {
        return false;
    };
    let Ok(cmd) = s
        .registry
        .build(p.command_id(), &serde_json::json!({ "value": value }))
    else {
        return false;
    };
    s.history.execute(&mut s.doc, cmd).is_ok()
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_get_develop(s: *const LenSession, param: u32) -> f32 {
    match (unsafe { s.as_ref() }, develop_param(param)) {
        (Some(s), Some(p)) => p.get(&s.doc),
        _ => 0.0,
    }
}

/// Starts a slider drag: following sets of the same parameter become one history entry.
/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_begin_gesture(s: *mut LenSession) {
    if let Some(s) = unsafe { s.as_mut() } {
        s.history.begin_gesture();
    }
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_end_gesture(s: *mut LenSession) {
    if let Some(s) = unsafe { s.as_mut() } {
        s.history.end_gesture();
    }
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_redo(s: *mut LenSession) -> bool {
    unsafe { s.as_mut() }.is_some_and(|s| s.history.redo(&mut s.doc).unwrap_or(false))
}

/// # Safety
/// `s` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn len_history_len(s: *const LenSession) -> u32 {
    unsafe { s.as_ref() }.map_or(0, |s| s.history.entries().len() as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_roundtrip() {
        unsafe {
            let s = len_session_new();
            assert!(len_set_exposure(s, 1.5));
            assert!(!len_set_exposure(s, 50.0));
            assert_eq!(len_exposure(s), 1.5);
            assert!(len_undo(s));
            assert_eq!(len_exposure(s), 0.0);
            len_begin_gesture(s);
            for v in [5.0, 10.0, 20.0] {
                assert!(len_set_develop(s, 1, v));
            }
            len_end_gesture(s);
            assert_eq!(len_history_len(s), 1);
            assert_eq!(len_get_develop(s, 1), 20.0);
            assert!(!len_set_develop(s, 9, 1.0));
            len_session_free(s);
        }
    }
}

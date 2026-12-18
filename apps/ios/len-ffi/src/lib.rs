//! Minimal C ABI used by the Phase 0 iOS shell to prove the Rust core links and runs on iPhone.
//! Replaced by UniFFI bindings (option B) or by an egui entry point (option A) after the spike.

#![allow(unsafe_code)]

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
            len_session_free(s);
        }
    }
}

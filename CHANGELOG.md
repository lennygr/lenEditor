# Changelog

## [Unreleased] — Spike iOS
- `len-render`: anteprima di sviluppo su GPU (wgpu, WGSL) con test golden GPU = riferimento CPU.
- `len-ffi`: anteprima GPU su `UIView` (Metal), tutti i parametri di sviluppo, gesti, redo.
- App iOS SwiftUI (`apps/ios/LenEditor`): apri foto, slider con anteprima GPU, mini-timeline con pinch, indicatore fps/memoria; workflow `ios.yml` che produce un `.ipa` non firmato.

## Fase 0
- Workspace Rust con i crate `len-*` e le app desktop, web, CLI, libreria iOS.
- Registro comandi con validazione dei parametri, undo/redo illimitato e unione dei gesti.
- Formato `.lenpreset` (bozza v1) con validazione; `leneditor-cli check-preset`.
- Traduzioni italiano/inglese (Fluent), tema scuro, Modalità Semplice/Pro, cronologia visibile in Pro.
- Documenti: SPEC, ARCHITECTURE, ROADMAP, PRESET_FORMAT, CRAFT_ANALYSIS, decisioni 0001–0003.
- CI GitHub Actions: formattazione, clippy, test (Linux, Windows, macOS), build web con misura del peso, build libreria iOS.

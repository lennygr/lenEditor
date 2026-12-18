# Architettura di LenEditor

> Stato: Fase 0. Le decisioni sono in `docs/decisions/`.

## Principi
1. Un solo core Rust per tutte le piattaforme.
2. Ogni modifica è un **comando** del registro (`len-core`): undo/redo illimitato, cronologia, preset, batch, macro, CLI, futuro assistente AI.
3. Rendering wgpu con riferimento CPU (i test confrontano GPU e CPU).
4. Non distruttivo: gli originali non si toccano; le modifiche sono dati.
5. Caricamento progressivo: codec rari, modelli AI e asset solo quando servono.

## Strati
Un crate può dipendere solo da crate di strati più bassi. Nessun crate sotto `len-ui` dipende da egui/eframe/winit.

| Strato | Crate | Ruolo |
|---|---|---|
| L0 | `len-core`, `len-i18n` | Comandi, parametri, cronologia, preset; traduzioni |
| L1 | `len-media`, `len-text`, `len-audio` | Import/decodifica/codifica, metadati, proxy; testo e sottotitoli; DSP audio |
| L2 | `len-render`, `len-photo`, `len-video` | Compositor wgpu + CPU; sviluppo foto; timeline |
| L3 | `len-ai`, `len-library`, `len-project` | Inferenza e gestore modelli; catalogo SQLite; formato `.lenproj`, autosalvataggio, sync |
| L4 | `len-ui` | UI egui condivisa e design system (tema scuro, Semplice/Pro) |
| L5 | `apps/desktop`, `apps/web`, `apps/cli`, `apps/ios` | Punti d'ingresso |

`third_party/` conterrà i crate copiati da `craft-libs` (vedi `CRAFT_ANALYSIS.md`), ognuno con licenze, `NOTICE` e `ORIGIN.md`.

## Registro comandi (`len-core`)
- `CommandSpec`: id stabile (`photo.develop.exposure`), chiave di traduzione, parametri con tipo e limiti (`ParamSpec`), flag `preset_safe`, costruttore da JSON.
- `Registry::build(id, params)`: valida i parametri (sconosciuti, fuori limite, tipo errato) e crea il comando.
- `History`: `execute`, `undo`, `redo`; `begin_gesture`/`end_gesture` uniscono i passi di un gesto continuo in una voce.
- `preset::Preset`: legge un `.lenpreset`, controlla formato/versione/limiti, costruisce i comandi senza applicarli (anteprima prima di applicare).

Oggi il registro è generico sul tipo di documento (`Registry<D>`). In Fase 1 il documento diventa il progetto `.lenproj` (foto + timeline) e i comandi agiscono su un suo nodo.

## Flusso di una modifica
UI (slider) → `Registry::build` → `History::execute` → documento aggiornato → render (`len-render`, wgpu; su iOS su un `CAMetalLayer`) → anteprima. Il test `len-render/tests/golden.rs` verifica che il risultato GPU coincida con `len_photo::develop_pixel`.

## Piattaforme
| Piattaforma | Ingresso | Stato Fase 0 |
|---|---|---|
| Windows, macOS (e Linux per sviluppo) | `apps/desktop` (eframe + wgpu) | Si avvia (verificato su Linux); build Windows/macOS in CI |
| Browser | `apps/web` (wasm + `eframe::WebRunner`) | Si avvia in Chromium; 2,35 MB gzip |
| iPhone/iPad | `apps/ios/LenEditor` (SwiftUI, progetto generato con XcodeGen) + `apps/ios/len-ffi` (libreria statica, API C in `include/len_ffi.h`) | Spike: `.ipa` non firmato da GitHub Actions (`ios.yml`) |
| CLI | `apps/cli` | `commands`, `check-preset` |

## Test
- Unit test per ogni comando e per il registro.
- Golden test GPU vs CPU (da Fase 1, con `len-render`).
- Round-trip import/export (Fase 1).
- Benchmark e misura del peso in CI.

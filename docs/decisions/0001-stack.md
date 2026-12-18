# 0001 — Stack tecnico di base

- Stato: **proposta** (da approvare da Leo)
- Data: 2026-12-18

## Contesto
SPEC §4: un core Rust condiviso, wgpu, ogni modifica è un comando, desktop + web + iOS, leggerezza.

## Scelte
| Tema | Scelta | Note |
|---|---|---|
| Linguaggio | Rust stabile, edition 2024, MSRV 1.95 | Come le Crafting Apps, per poter riusare `craft-libs` |
| UI desktop e web | egui/eframe **0.37** ufficiale (crates.io), renderer wgpu | Stessa versione maggiore delle Crafting Apps; niente fork `storytold/egui` |
| GPU | wgpu (Metal, DX12, Vulkan, WebGPU; WebGL2 come riserva nel browser) | Fallback CPU di riferimento in `len-photo::develop_pixel` e poi `len-render` |
| Web | `wasm32-unknown-unknown` + `wasm-bindgen` + `eframe::WebRunner`; build con `apps/web/build.sh` | Niente trunk: meno strumenti da installare |
| Comandi | Registro unico in `len-core` (id, parametri con limiti, `preset_safe`), cronologia con undo/redo illimitato e unione dei gesti (un trascinamento di slider = una voce) | Stessa via per UI, preset, batch, CLI e futura AI |
| Traduzioni | Project Fluent (`fluent-bundle`), file `.ftl` incorporati; italiano predefinito, inglese | Test che verifica che ogni lingua abbia tutte le chiavi |
| Preset | JSON `.lenpreset` con schema versionato (`docs/PRESET_FORMAT.md`) | Validato contro il registro; niente codice eseguibile |
| Database | SQLite (crate `rusqlite` con `bundled`) da Fase 1 | Su web: SQLite wasm o catalogo in OPFS, da decidere in Fase 1 |
| AI | `ort` (ONNX Runtime) su desktop/iOS; onnxruntime-web o candle nel browser | Da Fase 1 |
| Licenza | MIT | |

## Conseguenze
- Si possono copiare crate di `craft-libs` senza portarsi dietro egui/winit forkati.
- Aggiornare egui (0.38 è già uscita) sarà un passo voluto, non automatico.

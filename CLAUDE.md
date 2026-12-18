# LenEditor — istruzioni per Claude Code

Editor foto e video open source (MIT), core Rust condiviso, desktop/web/iOS. Specifica: `docs/SPEC.md`. Architettura: `docs/ARCHITECTURE.md`. Stato: `docs/ROADMAP.md`.

## Regole
- Modifica minima necessaria; analizza solo i file pertinenti; non toccare codice estraneo.
- Riporta codice, comandi, percorsi ed errori esattamente.
- Prima controlli mirati (`cargo test -p <crate>`), poi la suite completa solo se serve; non ripetere operazioni già riuscite.
- Mai cancellare file sul computer dell'utente senza permesso.
- Piccoli passi, commit chiari; aggiorna `docs/ROADMAP.md` e `CHANGELOG.md`.
- Scelte architetturali importanti → `docs/decisions/NNNN-titolo.md` (contesto, opzioni, scelta, conseguenze).
- Fermati e chiedi prima di decisioni difficili da annullare: UI iOS, formato `.lenproj`, licenza, dipendenze pesanti.
- Ogni modifica al documento è un comando registrato in un `Registry` (con test). Nessuna stringa UI scritta nel codice: usa `len-i18n` e aggiungi la chiave a **tutti** i file `.ftl`.
- Nessun crate sotto `len-ui` dipende da egui/eframe/winit.
- Niente binari, modelli o media pesanti in git. Niente marchi ArtCraft/Adobe/CapCut. Clean-room: solo funzionalità.
- Crate copiati da `craft-libs` vanno in `third_party/` con `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ORIGIN.md` (commit e modifiche) e voce in `THIRD_PARTY_NOTICES.md`.
- Report di fine sessione: risultato, modifiche, verifica, errori irrisolti.

## Comandi
```sh
cargo test --workspace                       # test
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo run -p leneditor                       # app desktop
cargo run -p leneditor-cli -- commands       # elenco comandi
cargo run -p leneditor-cli -- check-preset FILE.lenpreset
apps/web/build.sh                            # web → dist/web (serve: python3 -m http.server -d dist/web 8765)
cargo build -p len-ffi --target aarch64-apple-ios --release   # libreria iOS
```
Requisiti web: `rustup target add wasm32-unknown-unknown` e `wasm-bindgen-cli` della stessa versione del crate `wasm-bindgen` in `Cargo.lock`.
Linux (solo sviluppo): servono `libxkbcommon-x11-0` e un driver Vulkan/GL (es. `mesa-vulkan-drivers`).

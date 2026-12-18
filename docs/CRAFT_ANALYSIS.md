# Analisi delle Crafting Apps

> Fase 0, 18 dicembre 2026. Repository clonati e letti in questa data; i numeri di righe sono `wc -l` sui file `.rs`.
> I progetti cambiano ogni giorno: ogni riuso va fissato ai commit qui sotto o a commit più recenti verificati.

## 1. Commit di riferimento

| Repo | Commit (HEAD letto) | Data | `craft-libs` usato | Righe Rust | Licenza |
|---|---|---|---|---|---|
| photocraft | `76fc61a09332c46050de51312809cfc4c8c79d14` | 2026-12-18 | `78a6d780c5ad30621a2da299da101f49ef006563` | ~1,45 M | MIT OR Apache-2.0 |
| filmcraft | `2b73242aa68e6e0dfee1e53066547fbc05d78a3a` | 2026-12-18 | `a754ce614e68eaa6f767c8ede383085666f89264` | ~0,44 M | MIT OR Apache-2.0 |
| lightcraft | `4ae55be5e9bb5cdb7abef4c6370de60833b9914f` | 2026-12-18 | `ef61dfcc77558e2c2caea9664c19b35c31a54456` | ~0,60 M | MIT OR Apache-2.0 |
| effectcraft (solo lettura) | `8d1b159afc4ae55741147105eb02c86e5bd2dd1d` | 2026-12-18 | `96d844229469f2d40ee567162f3179991e3bcd5c` | ~0,64 M | MIT OR Apache-2.0 |

Tutti: Rust edition 2024, `rust-version = 1.95` (PhotoCraft fissa il toolchain 1.100.0), stato dichiarato **alpha / early alpha**.

## 2. Architettura comune (scoperta importante)

Le quattro app non sono indipendenti: poggiano su tre repository condivisi, tutti MIT OR Apache-2.0.

1. **`storytold/craft-libs`**: ~250 crate condivisi (codec immagine e video, RAW, sviluppo, timeline, sottotitoli, PSD, i18n, tema, GPU, metadati, PDF, …). **È questo il vero strato riutilizzabile**, più delle app.
2. **Fork di `egui` e `winit`** (`storytold/egui`, `storytold/winit`), ognuna delle app a un commit diverso del fork.
3. **`storytold/craft-ai-integrations`** (integrazioni AI).

Ogni app è un workspace a strati: modello/algoritmi senza UI → engine (sessione, **registro comandi**, cronologia) → frontend `ui-egui` sostituibile → app desktop / CLI / web / server MCP. Un test (`cargo xtask layers`) impedisce che gli strati bassi dipendano da egui/winit. È lo stesso schema che vogliamo per LenEditor.

Conseguenza: **non possiamo mescolare crate di app diverse nello stesso workspace così come sono**: ognuna punta a un commit diverso di `craft-libs` e del fork egui, e Cargo li tratterebbe come pacchetti distinti (duplicati o conflitti). Il riuso va fatto **a livello di crate `craft-libs` senza UI**, a un solo commit.

## 3. Crate riutilizzabili per LenEditor

Priorità: crate senza UI, senza egui/winit, con test propri.

| Crate (origine) | Righe | Uso in LenEditor | Motivo | Maturità |
|---|---|---|---|---|
| `craft-video` (craft-libs) | ~133k | `len-media`: decodifica H.264/HEVC/VP8/VP9/ProRes/AV1 in Rust puro | Codec clean-room, nessun FFmpeg, funziona anche in wasm | Buona per la decodifica; encoder H.264/HEVC: preferire comunque quelli di sistema (brevetti, velocità) |
| `craft-media` (craft-libs) | ~42k | `len-media`: demux/mux MP4/MOV/MKV/WebM/MXF | Unico punto per i contenitori | Buona |
| `craft-image-codecs`, `craft-jpeg`, `craft-webp`, `craft-tiff`, `craft-exr`, `craft-heif` | ~60k | `len-media`: import/export foto | Profondità e metadati preservati, limiti di memoria | Buona; HEIF è opzionale |
| `craft-raw` + `craft-develop` + `craft-develop-model` | ~70k | `len-photo`: RAW e pipeline di sviluppo stile Lightroom | Modello di sviluppo non distruttivo già separato dalla UI | Media-buona (LightCraft ~83% delle voci Lightroom) |
| `lightcraft-pipeline`, `lightcraft-gpu` | ~45k | `len-photo` / `len-render`: pipeline float CPU + gemello wgpu | Stesso approccio "CPU di riferimento, GPU uguale" che vogliamo | Media |
| `craft-timeline` + `filmcraft-edit` | ~56k | `len-video`: tempo esatto, timecode, algebra di montaggio (ripple/roll/slip/slide) | Algebra pura e testata | Buona |
| `craft-captions` / `filmcraft-captions` | ~12k | `len-text`: SRT, WebVTT (e SCC, TTML) | Formati sottotitoli pronti | Buona |
| `filmcraft-audio-dsp` | ~16k | `len-audio`: loudness EBU R128, effetti | Misura LUFS per i social | Buona |
| `filmcraft-scopes` | ~1,4k | `len-render`: istogramma, forma d'onda, vettorscopio | Piccolo e isolato | Buona |
| `craft-psd` | ~38k | `len-media` (F2): PSD/PSB | Round-trip quasi completo dichiarato e testato | Buona |
| `lightcraft-catalog` (idee), `lightcraft-preview` | ~30k | `len-library`: modello catalogo e cache anteprime | Da adattare: usa journal proprio, noi SQLite | Media |
| `lightcraft-fetch` | ~2k | `len-ai`: download modelli con SHA-256 e ripresa | Esattamente il requisito §8 | Buona |
| `photocraft-algo` | ~107k | `len-photo` (F2): filtri (sfocature, nitidezza, rumore) | Tile-aware, profondità agnostica | Buona, ma grande |
| `effectcraft-keyframe`, `effectcraft-track` | ~18k | F2/F3: keyframe Bézier, motion tracking | Indipendenti dalla UI | Media |

## 4. Crate da evitare (o solo come riferimento)

| Crate | Motivo |
|---|---|
| Tutti i `*-ui-egui` (fino a ~594k righe in PhotoCraft) | UI di altri programmi, enormi, legati al fork egui; LenEditor ha UI e identità proprie (Semplice/Pro, touch) |
| `*-engine` completi | Sessioni modellate su Photoshop/Premiere/Lightroom; il nostro registro comandi è unico per foto+video. Da leggere come riferimento per i comandi |
| `*-automation`, `*-mcp`, `craft-control` | Utili in F4; oggi aggiungono `rmcp` e dipendenze di rete |
| `effectcraft-expr`, `effectcraft-script` (boa JS) | Peso elevato, fuori scopo fino a F3 |
| `photocraft-plugins`, `effectcraft-plugin` (wasmi) | Plugin in F3; da rivalutare |
| `lightcraft-segment` (SAM 3), `effectcraft-sam2` | Interessanti per F2, ma la licenza dei **pesi** va verificata modello per modello |
| `filmcraft-platform` | Decodifica hardware di sistema: utile, ma prima verificare che il supporto VideoToolbox valga anche per iOS (oggi pensato per macOS) |
| Fork `storytold/egui` e `storytold/winit` | Evitarli: usiamo egui/winit ufficiali da crates.io per non legarci a un fork alpha |

Marchi: non usiamo i nomi ArtCraft/PhotoCraft/FilmCraft/LightCraft/EffectCraft né loghi e icone. I crate copiati verranno rinominati (`len-*` o mantenendo `craft-*` solo come nome del crate di origine in `third_party/`) con nota d'origine.

## 5. Compilazione (sezione 14.1)

Ambiente: container Linux x86_64, 4 core, Rust 1.97 (PhotoCraft scarica 1.100.0 da solo).

| Cosa | Risultato |
|---|---|
| FilmCraft desktop (`cargo build -p filmcraft`, debug) | ✓ riuscita (~33 min a freddo; il primo tentativo è fallito per `libasound2-dev` mancante, dipendenza di sistema ALSA) |
| PhotoCraft desktop (`cargo build -p photocraft`, debug) | ✓ riuscita (~25 min a freddo, scarica da sé il toolchain 1.100.0) |
| Build web delle Crafting Apps (`cargo xtask web`) | Non eseguita in Fase 0: la build web di LenEditor (stessa catena eframe + wasm-bindgen) è stata eseguita e verificata, vedi `0003-web-iphone.md` |

Le build desktop su Windows e macOS si eseguono in CI (GitHub Actions) quando si inizia a copiare i crate in `third_party/`.

## 6. Piano di riuso (proposto)

1. Fase 1 parte con **un solo commit di `craft-libs`** (il più recente verificato) e copia in `third_party/` solo i crate della tabella §3 che servono all'MVP: `craft-media`, `craft-video` (solo decodifica), `craft-image-codecs`/`jpeg`/`webp`/`tiff`, `craft-raw`, `craft-develop(-model)`, `craft-timeline`, `craft-captions`.
2. Per ogni crate copiato: `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, file `ORIGIN.md` con repo, commit e modifiche; voce in `THIRD_PARTY_NOTICES.md`.
3. Test di regressione nostri sopra i crate copiati (round-trip import/export, golden image).
4. Aggiornamenti: periodici e voluti, mai automatici.

## 7. Rischi

- Alpha e ritmo altissimo (centinaia di PR al mese): API instabili → vendoring a commit fisso.
- Dimensioni: il solo albero di dipendenze di un'app conta ~1.000 crate; va tenuto sotto controllo il peso (budget §5 della SPEC) copiando solo il necessario.
- Codec video in Rust puro: rischio brevetti per H.264/HEVC → export con encoder di sistema.
- Nessun supporto iOS nelle Crafting Apps: la parte iPhone/iPad è lavoro nostro.

# LenEditor — Specifica

> Derivata dal prompt di progetto (dicembre 2026). Le decisioni prese dopo stanno in `docs/decisions/`; il catalogo funzioni con lo stato è in `docs/ROADMAP.md`.

LenEditor è un editor di foto e video open source (MIT), leggero e locale, con tre sezioni (Libreria, Foto, Video), Modalità Semplice e Pro, per Windows, macOS, iPhone/iPad e browser.

---

## 1. Obiettivo

Un'unica app con tre sezioni — **Libreria**, **Foto**, **Video** — che:
- sia semplice come CapCut per chi inizia (**Modalità Semplice**), con strumenti professionali attivabili (**Modalità Pro**);
- sia leggera da installare e da usare anche su dispositivi medi;
- non richieda account, server o abbonamenti;
- conservi le modifiche in modo **non distruttivo** (gli originali non vengono mai toccati).

---

## 2. Decisioni già prese (non rimetterle in discussione senza motivo)

| Tema | Decisione |
|---|---|
| Nome | LenEditor |
| Piattaforme | Windows, macOS, iPhone e iPad, browser (web) |
| Architettura | A tua scelta, con i vincoli della sezione 4 (core Rust condiviso) |
| Elaborazione | Tutta in locale, offline di default |
| Licenza | MIT |
| Struttura | Un'unica app con sezioni Libreria / Foto / Video |
| Interfaccia | Scuro minimal (il contenuto in primo piano) |
| Complessità | Modalità Semplice + Modalità Pro |
| Formato video | Verticale 9:16 e orizzontale 16:9, cambio formato con un tocco e riposizionamento |
| Export video | Fino a 4K nella prima versione; architettura pronta per 8K e ProRes in futuro |
| Foto | Sviluppo stile Lightroom + livelli stile Photoshop + ritocco/selezione + grafica e testo |
| Libreria | Semplice: cartelle, album, stelle, preferiti, ricerca |
| Batch | Sì: copia/incolla impostazioni, preset, export multiplo |
| Formati foto | Il maggior numero possibile (vedi sezione 7), incluso RAW, PSD e formato progetto proprio |
| AI | Locale di default; opzionale: chiave API propria dell'utente o modelli locali per l'AI generativa |
| Modelli AI | Scaricati su richiesta; cancellati automaticamente se non usati per 30 giorni |
| Assistente AI testuale | Fase successiva; l'architettura a comandi va predisposta da subito |
| Preset creati da AI esterne | Formato preset aperto e documentato, che Claude, ChatGPT, Gemini o qualsiasi AI può generare e l'utente importa nell'app (sezione 6.15) |
| Sync | Opzionale, tramite cartella cloud scelta dall'utente (iCloud Drive, OneDrive, Google Drive); nessun server proprio |
| Lingue | Sistema di traduzione predisposto per più lingue; italiano e inglese al lancio |
| Strumento di sviluppo | Claude Code |
| MVP | Foto e video base insieme |
| Distribuzione | Solo GitHub per ora; se il repository supera ~1 GB, dividere in più repository |
| Dispositivi | Deve funzionare su tutti, anche vecchi: sui deboli può impiegare più tempo a **caricare** le funzioni, ma non a **usarle**. Consigliati dispositivi medi |

---

## 3. Base di partenza: le Crafting Apps

> Analisi dettagliata in `docs/CRAFT_ANALYSIS.md`.

Esistono app open source in Rust che reimplementano in clean-room i programmi Adobe, con licenza **MIT OR Apache-2.0** (compatibile con MIT, con obbligo di mantenere i copyright e le note):

| Repo | Equivalente | Note utili |
|---|---|---|
| https://github.com/storytold/photocraft | Photoshop | egui + wgpu, modello documento a tile 256² copy-on-write, 24 crate, livelli/maschere/16 livelli di regolazione/stili/testo/vettori/pennelli, PSD/PSB lettura e scrittura, ICC, CMYK/Lab/32 bit, registro di 500+ comandi, CLI, canale JSON, server MCP, build WebAssembly |
| https://github.com/storytold/filmcraft | Premiere Pro | Workspace Cargo a strati; nessun FFmpeg: codec propri (H.264, HEVC, VP9, ProRes, AAC, Opus, AV1 decode…), decodifica hardware VideoToolbox / Media Foundation / VA-API / NVDEC; color grading in float lineare, 90+ effetti, ~30 transizioni, keyframe, mixer audio, sottotitoli SRT/WebVTT/SCC, interchange FCPXML/OTIO/EDL/AAF; 650+ comandi; build web (`apps/filmcraft-web`) |
| https://github.com/storytold/lightcraft | Lightroom | Libreria foto e sviluppo RAW |
| https://github.com/storytold/effectcraft | After Effects | Motion graphics e compositing (per fasi future) |

Come usarle (decisione dell'utente):
- **Riusa il codice utile** (moduli/crate Rust) **citando gli autori**, ma LenEditor resta **un progetto nostro**, con architettura, interfaccia e identità proprie.
- Fissa ogni dipendenza a un **commit/tag preciso** (i progetti sono in alpha e cambiano molto velocemente; per loro stessa stima sono parzialmente pronti). Preferisci copiare (vendoring) i crate selezionati in `third_party/` con il loro `LICENSE-MIT`, `LICENSE-APACHE` e `NOTICE`, annotando commit di origine e modifiche.
- **Non** usare i nomi "ArtCraft", "PhotoCraft", ecc., né i loro loghi e icone (sono marchi esclusi dalla licenza).
- Le Crafting Apps **non supportano iOS**: la parte iPhone/iPad è lavoro nostro.

---

## 4. Architettura richiesta

### 4.1 Principi
1. **Un solo core in Rust** condiviso da tutte le piattaforme (modello dati, comandi, rendering, codec, AI).
2. **Ogni modifica è un comando** in un registro unico (come nelle Crafting Apps): abilita undo/redo illimitato, cronologia, preset, batch, macro, CLI e, in futuro, l'assistente AI e un server MCP.
3. **Rendering GPU con wgpu** (Metal, DirectX 12, Vulkan, WebGPU) con fallback CPU di riferimento (usato anche per i test).
4. **Non distruttivo**: originali intatti; le modifiche sono dati nel progetto/catalogo.
5. **Caricamento progressivo**: funzioni pesanti, codec rari, modelli AI e asset (LUT, font, template) si caricano solo quando servono.

### 4.2 Proposta di stack (da validare nella Fase 0)
- **Desktop (Windows, macOS)**: app nativa Rust, UI egui (come le Crafting Apps), finestra winit, wgpu.
- **Web**: stesso core compilato in WebAssembly, WebGPU con fallback WebGL2, codec del browser (WebCodecs) come accelerazione quando disponibili. Pubblicabile gratis su GitHub Pages.
- **iPhone/iPad**: da decidere con uno **spike** confrontando:
  - **A)** egui su iOS con layout touch dedicato (meno codice, UX meno nativa);
  - **B)** UI SwiftUI nativa + core Rust via FFI (UniFFI) + canvas wgpu su Metal (UX migliore, più codice).
  Criteri: facilità d'uso touch, fluidità, peso dell'app, gesti (pinch, swipe, trascinamento timeline), tastiera e Apple Pencil su iPad, accesso a Foto/Files, consumo di memoria. Documenta la scelta in `docs/decisions/`.
- **Codec**: codec delle Crafting Apps + encoder/decoder **hardware del sistema** (VideoToolbox su Apple, Media Foundation su Windows, WebCodecs nel browser). Per l'export H.264/HEVC preferisci gli encoder del sistema. Eventuale FFmpeg solo come plugin opzionale desktop, licenza LGPL, collegato dinamicamente.
- **AI**: ONNX Runtime tramite il crate `ort` (CoreML su Apple, DirectML su Windows, CPU come riserva); nel browser onnxruntime-web (WebGPU/WASM) o candle. Trascrizione con whisper.cpp o candle.
- **Database**: SQLite per catalogo e impostazioni.
- **Traduzioni**: Project Fluent (crate `fluent`), file `.ftl` per lingua.

### 4.3 Struttura del workspace (proposta, adattabile)
```
leneditor/
  crates/
    len-core/        # modello documento, registro comandi, undo/redo, eventi
    len-media/       # import/decodifica/codifica, metadati, proxy
    len-render/      # compositor wgpu + riferimento CPU, gestione colore
    len-photo/       # pipeline di sviluppo, livelli, maschere, ritocco
    len-video/       # timeline, motore di riproduzione, transizioni, keyframe
    len-audio/       # mixer, DSP, analisi loudness
    len-text/        # testo, titoli, sottotitoli
    len-ai/          # runtime inferenza, gestore modelli, provider API esterni
    len-library/     # catalogo SQLite, album, stelle, ricerca
    len-project/     # formato .lenproj, autosalvataggio, recupero, sync su cartella
    len-i18n/        # traduzioni Fluent
    len-ui/          # UI condivisa (egui) e design system
  apps/
    desktop/         # Windows + macOS
    web/             # WebAssembly
    ios/             # progetto Xcode + binding FFI
    cli/             # interfaccia a riga di comando sui comandi
  third_party/       # crate copiati dalle Crafting Apps con licenze e NOTICE
  docs/              # SPEC, ARCHITECTURE, ROADMAP, decisions/
```

---

## 5. Requisiti non funzionali

**Leggerezza (obiettivi da misurare in CI):**
- Installer desktop base, senza modelli AI: < 100 MB.
- App iOS base: < 150 MB.
- Web: primo caricamento < 10 MB compressi, resto caricato a moduli.
- Avvio a freddo < 2 s su dispositivi medi.

**Fluidità:**
- UI a 60 fps su dispositivi medi.
- Anteprima video 1080p in tempo reale su dispositivi medi; su dispositivi deboli: anteprima a risoluzione adattiva e **proxy** automatici per 4K, così l'uso resta fluido.
- Le operazioni lunghe (export, AI, batch) girano in background, con avanzamento e annullamento.

**Dispositivi (indicativi, da verificare in Fase 0):**
- Consigliati: iPhone 12 o successivi, PC/Mac con 8 GB di RAM.
- Minimi: i più vecchi supportati dalle librerie scelte (es. Windows 10 64 bit, macOS e iOS di qualche versione fa, browser con WebGPU o WebGL2). Sui deboli è accettabile un caricamento più lento delle funzioni, non un uso lento.

**Altro:**
- Offline completo; nessuna telemetria senza consenso esplicito.
- Autosalvataggio, recupero dopo crash, undo/redo illimitato con cronologia visibile.
- Accessibilità: contrasto, dimensione testo, navigazione da tastiera, VoiceOver dove possibile.
- Gestione colore: ICC, sRGB/Display P3/Rec.709, elaborazione in float lineare; HDR in fasi successive.

---

## 6. Catalogo funzioni

Riferimento completo delle funzioni da coprire, ricavato da CapCut, Premiere Pro, Photoshop e Lightroom (versioni 2026). Ogni voce ha una fase: **[F1]** = MVP, **[F2]**, **[F3]**, **[F4]** (vedi sezione 10). Non copiare asset, testi, effetti, template o codice proprietari di quei programmi: solo le funzionalità.

### 6.1 Comune
- [F1] Progetti, autosalvataggio, recupero crash, undo/redo illimitato, cronologia
- [F1] Modalità Semplice / Pro, tema scuro, traduzioni
- [F1] Import da file, da app Foto (iOS), trascinamento (desktop/web)
- [F1] Scorciatoie da tastiera (mappa simile a Premiere/Lightroom, personalizzabile in [F2])
- [F2] Preset e macro (sequenze di comandi registrate)
- [F2] Sync opzionale su cartella cloud
- [F3] Plugin (effetti/filtri esterni) con API stabile
- [F4] Assistente AI testuale che esegue comandi ("rendi la foto più calda e taglia i silenzi")

### 6.2 Libreria (Lightroom, versione semplice)
- [F1] Cartelle, album, stelle, preferiti, rifiuto, ricerca per nome/data/tipo
- [F1] Miniature e anteprime veloci con cache
- [F2] Confronto prima/dopo e affiancato, copie virtuali, istantanee
- [F2] Filtri all'importazione (stelle, tipo file)
- [F3] Parole chiave, metadati EXIF/IPTC modificabili, rilevamento duplicati, raggruppamento automatico, selezione assistita delle foto migliori

### 6.3 Foto — Sviluppo (Lightroom)
- [F1] Ritaglio, raddrizza, ruota, rifletti, proporzioni (inclusi 9:16, 4:5, 1:1, 16:9)
- [F1] Bilanciamento bianco (temperatura/tinta), esposizione, contrasto, luci, ombre, bianchi, neri
- [F1] Vividezza, saturazione, nitidezza (texture), chiarezza, rimozione foschia
- [F1] Curve dei toni (parametrica e a punti, RGB e per canale)
- [F1] HSL / colore per tonalità, color grading (ombre, mezzitoni, luci)
- [F1] Vignettatura, grana
- [F1] Preset (creazione, import/export) e copia/incolla impostazioni su più foto
- [F1] Apertura RAW
- [F2] Maschere locali: pennello, lineare, radiale, intervallo luminanza/colore
- [F2] Maschere AI: soggetto, cielo, persone (viso, capelli, pelle), sfondo, profondità
- [F2] Riduzione rumore (anche AI), nitidezza avanzata
- [F2] Correzioni obiettivo (distorsione, aberrazione, vignettatura) e prospettiva automatica
- [F2] Colore puntuale (point color), sfocatura obiettivo simulata
- [F3] Rimozione distrazioni: persone, riflessi, polvere del sensore, imperfezioni della pelle
- [F3] Unione HDR e panorama, effetto bagliore (glow)
- [F3] Preset adattivi (che si adattano a soggetto/cielo)

### 6.4 Foto — Livelli e ritocco (Photoshop)
- [F2] Livelli, gruppi, opacità, metodi di fusione, maschere di livello e vettoriali, maschere di ritaglio
- [F2] Livelli di regolazione (luminosità/contrasto, livelli, curve, esposizione, vividezza, tonalità/saturazione, bilanciamento colore, bianco e nero, filtro fotografico, mixer canali, chiarezza/foschia, grana, LUT)
- [F2] Strumenti di selezione: rettangolo/ellisse, lazo, bacchetta magica, selezione rapida, **seleziona soggetto/cielo (AI)**, perfeziona bordo (capelli)
- [F2] Pennello correttivo, timbro clone, toppa, **strumento rimuovi (AI)**, occhi rossi
- [F2] Trasformazioni: scala, rotazione, distorsione, prospettiva, alterazione (warp)
- [F2] Pennelli, gomma, sfumature, secchiello
- [F2] Filtri: sfocature (gaussiana, movimento, obiettivo), nitidezza, rumore, stilizzazione — con anteprima dal vivo e modificabili (smart filter)
- [F2] Oggetti avanzati (smart object)
- [F2] Apertura/salvataggio PSD con livelli
- [F3] Fluidifica, ritocco viso
- [F3] Armonizza (adatta luce e colore di un livello allo sfondo)
- [F3] Ricomponi/estendi tela (anche con AI generativa opzionale, vedi 6.12)

### 6.5 Grafica e testo
- [F1] Testo con font, colore, contorno, ombra, allineamento
- [F2] Forme vettoriali, strumento penna, stili di livello (ombra, bagliore, traccia, rilievo)
- [F2] Collage e griglie, template per social (post, storie, copertine)
- [F3] Testo su tracciato, stili di carattere/paragrafo

### 6.6 Video — Montaggio (CapCut + Premiere)
- [F1] Timeline con traccia principale + sovrapposizioni + audio; ingrandimento timeline, aggancio (magnete), marcatori
- [F1] Taglia, dividi, elimina, duplica, sposta, sostituisci clip
- [F1] Velocità costante, inverti, fermo immagine
- [F1] Volume, dissolvenza in/out audio
- [F1] Transizioni base (dissolvenza, scorrimento, zoom…)
- [F1] Formato tela 9:16 / 16:9 / 1:1 / 4:5 con riposizionamento; sfondo (sfocato, colore)
- [F1] Musica ed effetti sonori da file propri
- [F2] Multitraccia illimitato, sequenze annidate
- [F2] Montaggio a tre punti, ripple/roll/slip/slide, rifilatura dinamica
- [F2] Curve di velocità (speed ramp), interpolazione fotogrammi
- [F2] Picture-in-picture, metodi di fusione, opacità
- [F2] **Montaggio dal testo**: modifica il video cancellando parole dalla trascrizione
- [F2] Proxy automatici per file pesanti
- [F3] Multicamera, sincronizzazione clip tramite audio
- [F3] Interchange: FCPXML, OTIO, EDL

### 6.7 Video — Testi, sottotitoli, grafica
- [F1] Titoli e testi con animazioni di entrata/uscita
- [F1] **Sottotitoli automatici** dalla voce (italiano incluso), modificabili, con stili
- [F1] Import/export SRT e WebVTT
- [F2] Sottotitoli evidenziati parola per parola (stile reel), template di stile
- [F2] Sticker ed elementi grafici, template di titoli
- [F3] Template di progetto stile CapCut (sostituisci i media e ottieni il video)

### 6.8 Video — Effetti, keyframe, compositing
- [F1] Filtri colore pronti, effetti base (sfocatura, vignetta, grana, zoom)
- [F2] **Keyframe** su ogni parametro, con editor delle curve (Bézier)
- [F2] Maschere (forme e disegnate) con sfumatura, **maschere AI che seguono l'oggetto**
- [F2] Chroma key (green screen), rimozione sfondo AI senza green screen
- [F2] Stabilizzazione, correzione obiettivo
- [F2] Ritaglio, trasformazione, rotazione, specchio
- [F3] Motion tracking (testo/oggetti che seguono un punto)
- [F3] Motion graphics di base (After Effects/EffectCraft): composizioni, livelli forma, animatori testo, preset di animazione

### 6.9 Colore (video e foto)
- [F1] Regolazioni base identiche alla sezione Foto (stesso motore, coerenza tra foto e video)
- [F2] Ruote colore, curve, HSL secondario, LUT `.cube`
- [F2] Scope: istogramma, forma d'onda, vettorscopio, parade RGB
- [F2] Correzione colore automatica e abbinamento colore tra clip
- [F3] Spazi colore estesi, log camera, HDR

### 6.10 Audio
- [F1] Volume, dissolvenze, separazione audio dal video, muto
- [F2] Mixer con tracce, pan, meter di loudness (LUFS), normalizzazione per i social
- [F2] Riduzione rumore, **miglioramento voce** (AI), equalizzatore, compressore
- [F2] Ducking automatico della musica sotto la voce
- [F2] Rilevamento battiti (beat) per tagli a tempo
- [F3] Separazione voce/musica (stems), cambia-voce
- [F3] Voice-over registrato dall'app

### 6.11 AI locale (default, nessun costo, offline dopo il download del modello)
- [F1] Sottotitoli automatici (trascrizione)
- [F1] Rimozione sfondo dalle foto
- [F2] Selezione soggetto/cielo/persone e maschere AI su foto
- [F2] Segmentazione e tracking oggetti su video
- [F2] Rimozione oggetti (inpainting) su foto
- [F2] Riduzione rumore foto, upscaling
- [F2] Miglioramento voce, riduzione rumore audio
- [F2] Taglio automatico dei silenzi, rilevamento cambi scena
- [F2] Auto-reframe 16:9 → 9:16 seguendo il soggetto
- [F3] Rimozione oggetti su video, interpolazione fotogrammi, mappa di profondità
- [F3] Sintesi vocale (text-to-speech) locale in italiano

### 6.12 AI generativa (opzionale, sempre disattivata di default)
Tre modalità scelte dall'utente:
1. **Locale leggera** (default): solo le funzioni della sezione 6.11.
2. **Chiave API propria**: l'utente collega i propri provider (immagini, video, voce); l'app mostra stima dei costi e non invia nulla senza conferma.
3. **Modelli generativi locali**: scaricabili a parte, consigliati solo su PC potenti.

Funzioni [F4]: riempimento/estensione generativa, genera immagine da testo, ricomponi, riluce (relight), estensione clip video, voce AI, script → video.
Le chiavi API vanno salvate nel portachiavi di sistema (Keychain, Credential Manager), mai nei file di progetto o nel repository.

### 6.13 Esportazione
- [F1] Foto: JPG, PNG, HEIC, WebP, TIFF, con qualità, ridimensionamento, metadati sì/no, export multiplo
- [F1] Video: MP4 H.264 fino a 4K, 24/25/30/60 fps, preset social (Reels, TikTok, Shorts, YouTube)
- [F2] Video: HEVC, export solo audio, GIF, sequenze di immagini, coda di export
- [F2] Preset di export personalizzati
- [F4] 8K, ProRes, DNxHR, AV1, alpha/trasparenza

### 6.14 Sync tra dispositivi
- [F2] Disattivato di default. Se attivato, l'utente sceglie una cartella cloud (iCloud Drive, OneDrive, Google Drive): progetti e catalogo vi vengono salvati.
- Gestire i conflitti (file di blocco, copia di backup in caso di modifiche contemporanee) e i media mancanti (ricollega file).

### 6.15 Preset creati da AI esterne (Claude, ChatGPT, Gemini, …)
Ponte verso l'assistente AI prima della Fase 4, senza modelli nell'app.
- [F1] Formato preset **aperto, testuale e documentato** (JSON con schema versionato, estensione `.lenpreset`): un preset è una lista di comandi del registro con i loro parametri (es. temperatura +15, curva, LUT, taglio silenzi sopra 0,5 s, stile sottotitoli).
- [F1] Import da file, da testo incollato e da link; **validazione** contro lo schema, anteprima delle modifiche prima di applicarle, errori comprensibili.
- [F1] File `docs/PRESET_FORMAT.md` + **prompt pronto da copiare** nell'app ("Crea preset con un'AI"): l'utente lo incolla in Claude/ChatGPT/Gemini insieme alla sua richiesta e riceve un `.lenpreset` valido.
- [F2] Preset foto (sviluppo, maschere), video (colore, velocità, transizioni, stile titoli/sottotitoli), audio ed export; preset combinati.
- [F2] Export dei preset propri nello stesso formato, per condividerli.
- Sicurezza: un preset contiene solo comandi ammessi e parametri entro i limiti; nessun codice eseguibile, nessun accesso a file o rete.

---

## 7. Formati

- **Foto, import**: JPG, PNG, HEIC/HEIF, WebP, AVIF, TIFF, BMP, GIF, EXR, HDR, SVG (come forme), PSD/PSB, RAW delle fotocamere (DNG, CR2/CR3, NEF, ARW, RAF, ORF, RW2, …) — il massimo copribile con le librerie disponibili; i formati non supportati devono dare un messaggio chiaro.
- **Video, import**: MP4/MOV (H.264, HEVC, ProRes), MKV, WebM (VP9, AV1), AVI; video iPhone (HEVC, HDR, ProRes); audio MP3, AAC, WAV, FLAC, ALAC, Ogg/Opus.
- **Progetto**: formato proprio **`.lenproj`** (pacchetto/cartella con JSON o SQLite + riferimenti ai media + anteprime), versionato e con migrazioni tra versioni.

---

## 8. Gestione dei modelli AI

- Nessun modello incluso nell'app: **download su richiesta** al primo uso della funzione, con dimensione mostrata prima.
- Scelta automatica della variante (piccola/media/grande) in base al dispositivo.
- **Cancellazione automatica dopo 30 giorni di non utilizzo**, con avviso e possibilità di "tenere sempre" un modello.
- Pannello Impostazioni → Modelli: elenco, spazio occupato, elimina, riscarica.
- Verifica integrità (hash) di ogni download; manifest dei modelli versionato.
- Ospitare i modelli **fuori dal repository git** (GitHub Releases o Hugging Face).
- Candidati da valutare (**verifica sempre la licenza al momento dell'integrazione**; solo licenze compatibili con distribuzione open source, niente licenze non commerciali):
  - Trascrizione: Whisper (whisper.cpp/candle); rilevamento voce: Silero VAD
  - Scontorno: BiRefNet, MODNet
  - Segmentazione/tracking: SAM 2, MobileSAM, EfficientSAM
  - Rimozione oggetti: LaMa, MI-GAN
  - Upscaling: Real-ESRGAN
  - Audio: DeepFilterNet, RNNoise (pulizia voce), Demucs (stems)
  - Profondità: Depth Anything V2 Small (le varianti grandi hanno licenze diverse)
  - Sintesi vocale: valutare opzioni con voce italiana e licenza compatibile
- Registra ogni modello con licenza e fonte in `THIRD_PARTY_NOTICES.md`.

---

## 9. Interfaccia (UX)

- **Tema scuro minimal**: contenuto al centro, controlli discreti, un solo colore d'accento.
- **Modalità Semplice** (default): strumenti essenziali, slider con nomi chiari, preset in evidenza, nessun pannello tecnico.
- **Modalità Pro**: pannelli completi (livelli, scope, keyframe, mixer), layout desktop simile a Premiere/Lightroom, pannelli ridimensionabili e agganciabili.
- **iPhone**: interfaccia touch dedicata stile CapCut — anteprima in alto, timeline al centro, barra strumenti in basso; gesti: pinch per zoom timeline, trascina per spostare, tocco lungo per opzioni; feedback aptico.
- **iPad**: layout intermedio, supporto tastiera, trackpad e Apple Pencil.
- Passaggio diretto Libreria → Foto → Video (es. aggiungi foto modificate a un video).
- Prima/dopo con un tocco o tasto, cronologia visibile, ripristino singolo parametro con doppio clic/tocco.
- Ogni testo dell'interfaccia passa dal sistema di traduzione: nessuna stringa scritta nel codice.

---

## 10. Roadmap e criteri di accettazione

### Fase 0 — Fondamenta (vedi sezione 14)

### Fase 1 — MVP: foto e video base insieme
Funzioni marcate [F1]. Criteri di accettazione:
- Gira su Windows, macOS, browser e iPhone (anche se l'iPhone richiede build da Xcode, vedi sezione 11).
- Apro una foto JPG, HEIC e RAW, la sviluppo con slider/curve/HSL, applico un preset a 20 foto in batch, esporto in JPG.
- Rimuovo lo sfondo di una foto con l'AI locale.
- Genero un `.lenpreset` con Claude, ChatGPT o Gemini usando il prompt fornito dall'app, lo importo e lo applico a una foto.
- Creo un video 9:16 con 5 clip, tagli, una transizione, un titolo animato, musica, sottotitoli automatici in italiano, ed esporto in 1080p e 4K.
- Chiudo l'app durante il lavoro e al riavvio ritrovo il progetto.
- Obiettivi di peso e prestazioni della sezione 5 misurati e riportati.

### Fase 2 — Strumenti Pro
Funzioni [F2]: livelli e ritocco Photoshop, maschere locali e AI, timeline avanzata, keyframe, colore e audio pro, montaggio dal testo, AI di pulizia e montaggio automatico, sync opzionale.

### Fase 3 — Creatività avanzata
Funzioni [F3]: motion graphics, template stile CapCut, motion tracking, multicam, interchange, libreria completa, rimozione distrazioni, HDR/panorama, TTS locale.

### Fase 4 — AI generativa e professionale
Funzioni [F4]: AI generativa (API propria o modelli locali), assistente AI testuale sui comandi, export 8K/ProRes/AV1, plugin.

Ogni fase termina con: test verdi, note di rilascio, release su GitHub.

---

## 11. Repository, build e distribuzione

- **GitHub** come unica piattaforma di distribuzione per ora.
- Il repository del codice deve restare piccolo: **nessun binario, modello o media pesante in git** (GitHub blocca i file oltre i 100 MB e sconsiglia repository oltre ~1 GB; verifica i limiti attuali).
- Modelli, LUT, font, template e media di test pesanti → **GitHub Releases** o repository separati. Se servono più repository: `leneditor` (codice), `leneditor-models` (manifest e release dei modelli), `leneditor-assets` (preset, LUT, font, template).
- **GitHub Actions**: build Windows e macOS (installer), build web pubblicata su **GitHub Pages**, build iOS non firmata; test, lint (`clippy`, `rustfmt`), misura del peso degli artefatti.
- **iPhone**: da GitHub non si installa direttamente un'app iOS. Fornisci: (1) la versione web/PWA utilizzabile da Safari; (2) istruzioni per installare dalla build tramite Xcode (account gratuito, da rifirmare ogni 7 giorni) o AltStore/SideStore. L'App Store è un'opzione futura (richiede account sviluppatore Apple a pagamento).

---

## 12. Licenze e conformità

- Licenza del progetto: MIT. File `LICENSE`, `THIRD_PARTY_NOTICES.md` con ogni dipendenza, crate copiato e modello AI (licenza, fonte, versione/commit).
- Codice dalle Crafting Apps: mantieni i loro avvisi di copyright e `NOTICE`; niente marchi/loghi ArtCraft.
- **Clean-room** rispetto ad Adobe e CapCut: nessun codice, asset, icona, preset, effetto, template, nome di prodotto o interfaccia copiata pixel per pixel. Si replicano solo funzionalità.
- Verifica che ogni dipendenza sia compatibile con MIT; niente GPL statica; FFmpeg eventuale solo LGPL e caricato dinamicamente.
- Per H.264/HEVC preferisci encoder/decoder del sistema operativo o del browser.

---

## 15. Rischi noti

- Le Crafting Apps sono in alpha e cambiano spesso: dipendenze fissate a un commit e test di regressione.
- iOS non è supportato dalle Crafting Apps: è la parte con più lavoro nuovo.
- Il browser su iPhone ha limiti di memoria: editing 4K nel web su iPhone probabilmente non praticabile.
- "Tutto in uno" e "leggero" sono in tensione: rispettare caricamento a moduli, modelli su richiesta e budget di peso misurati in CI.
- Licenze dei modelli AI e brevetti dei codec: verificare prima di integrare.
- Distribuzione solo su GitHub: installazione su iPhone non immediata per utenti comuni.

---

## Riferimenti

- PhotoCraft — https://github.com/storytold/photocraft
- FilmCraft — https://github.com/storytold/filmcraft
- LightCraft — https://github.com/storytold/lightcraft
- EffectCraft — https://github.com/storytold/effectcraft
- Novità Premiere 2026 — https://helpx.adobe.com/premiere-pro/using/whats-new.html
- Novità Photoshop 2026 — https://helpx.adobe.com/photoshop/using/whats-new.html
- Novità Lightroom Classic 2026 — https://helpx.adobe.com/lightroom-classic/desktop/introduction-to-lightroom-classic/whats-new.html
- Funzioni CapCut Desktop — https://www.capcut.com/resource/capcut-desktop-tutorial

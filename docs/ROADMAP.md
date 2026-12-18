# Roadmap LenEditor

Stato delle voci del catalogo (SPEC §6). `[x]` fatto, `[ ]` da fare, `[~]` parziale.
Fasi: F1 = MVP, F2 = strumenti Pro, F3 = creatività avanzata, F4 = AI generativa e professionale.

## Fase 0 — Fondamenta (questa PR)

- [x] Studio delle Crafting Apps → `docs/CRAFT_ANALYSIS.md`
- [~] Compilazione FilmCraft/PhotoCraft: desktop ✓, web non eseguita (vedi CRAFT_ANALYSIS §5)
- [x] Decisione UI iOS: B, SwiftUI + core Rust → `docs/decisions/0002-ui-ios.md`
- [~] Spike iOS: app SwiftUI (foto, slider con anteprima wgpu/Metal, mini-timeline, misure fps/memoria) compilata in CI come `.ipa`; misure sul dispositivo da raccogliere
- [x] Verifica web (WebGPU/WebGL2, WebCodecs, memoria Safari) → `docs/decisions/0003-web-iphone.md`
- [x] SPEC, ARCHITECTURE, ROADMAP, PRESET_FORMAT, CLAUDE.md
- [x] Workspace, CI di base, traduzioni it/en, tema scuro, registro comandi con undo/redo
- [x] App vuota: desktop (verificata su Linux), web (verificata in Chromium); iPhone: libreria statica compilata, app Xcode da fare

## Catalogo

Riferimento completo delle funzioni da coprire, ricavato da CapCut, Premiere Pro, Photoshop e Lightroom (versioni 2026). Ogni voce ha una fase: **[F1]** = MVP, **[F2]**, **[F3]**, **[F4]** (vedi sezione 10). Non copiare asset, testi, effetti, template o codice proprietari di quei programmi: solo le funzionalità.

### 6.1 Comune
- [ ] [F1] Progetti, autosalvataggio, recupero crash, undo/redo illimitato, cronologia
- [ ] [F1] Modalità Semplice / Pro, tema scuro, traduzioni
- [ ] [F1] Import da file, da app Foto (iOS), trascinamento (desktop/web)
- [ ] [F1] Scorciatoie da tastiera (mappa simile a Premiere/Lightroom, personalizzabile in [F2])
- [ ] [F2] Preset e macro (sequenze di comandi registrate)
- [ ] [F2] Sync opzionale su cartella cloud
- [ ] [F3] Plugin (effetti/filtri esterni) con API stabile
- [ ] [F4] Assistente AI testuale che esegue comandi ("rendi la foto più calda e taglia i silenzi")

### 6.2 Libreria (Lightroom, versione semplice)
- [ ] [F1] Cartelle, album, stelle, preferiti, rifiuto, ricerca per nome/data/tipo
- [ ] [F1] Miniature e anteprime veloci con cache
- [ ] [F2] Confronto prima/dopo e affiancato, copie virtuali, istantanee
- [ ] [F2] Filtri all'importazione (stelle, tipo file)
- [ ] [F3] Parole chiave, metadati EXIF/IPTC modificabili, rilevamento duplicati, raggruppamento automatico, selezione assistita delle foto migliori

### 6.3 Foto — Sviluppo (Lightroom)
- [ ] [F1] Ritaglio, raddrizza, ruota, rifletti, proporzioni (inclusi 9:16, 4:5, 1:1, 16:9)
- [ ] [F1] Bilanciamento bianco (temperatura/tinta), esposizione, contrasto, luci, ombre, bianchi, neri
- [ ] [F1] Vividezza, saturazione, nitidezza (texture), chiarezza, rimozione foschia
- [ ] [F1] Curve dei toni (parametrica e a punti, RGB e per canale)
- [ ] [F1] HSL / colore per tonalità, color grading (ombre, mezzitoni, luci)
- [ ] [F1] Vignettatura, grana
- [ ] [F1] Preset (creazione, import/export) e copia/incolla impostazioni su più foto
- [ ] [F1] Apertura RAW
- [ ] [F2] Maschere locali: pennello, lineare, radiale, intervallo luminanza/colore
- [ ] [F2] Maschere AI: soggetto, cielo, persone (viso, capelli, pelle), sfondo, profondità
- [ ] [F2] Riduzione rumore (anche AI), nitidezza avanzata
- [ ] [F2] Correzioni obiettivo (distorsione, aberrazione, vignettatura) e prospettiva automatica
- [ ] [F2] Colore puntuale (point color), sfocatura obiettivo simulata
- [ ] [F3] Rimozione distrazioni: persone, riflessi, polvere del sensore, imperfezioni della pelle
- [ ] [F3] Unione HDR e panorama, effetto bagliore (glow)
- [ ] [F3] Preset adattivi (che si adattano a soggetto/cielo)

### 6.4 Foto — Livelli e ritocco (Photoshop)
- [ ] [F2] Livelli, gruppi, opacità, metodi di fusione, maschere di livello e vettoriali, maschere di ritaglio
- [ ] [F2] Livelli di regolazione (luminosità/contrasto, livelli, curve, esposizione, vividezza, tonalità/saturazione, bilanciamento colore, bianco e nero, filtro fotografico, mixer canali, chiarezza/foschia, grana, LUT)
- [ ] [F2] Strumenti di selezione: rettangolo/ellisse, lazo, bacchetta magica, selezione rapida, **seleziona soggetto/cielo (AI)**, perfeziona bordo (capelli)
- [ ] [F2] Pennello correttivo, timbro clone, toppa, **strumento rimuovi (AI)**, occhi rossi
- [ ] [F2] Trasformazioni: scala, rotazione, distorsione, prospettiva, alterazione (warp)
- [ ] [F2] Pennelli, gomma, sfumature, secchiello
- [ ] [F2] Filtri: sfocature (gaussiana, movimento, obiettivo), nitidezza, rumore, stilizzazione — con anteprima dal vivo e modificabili (smart filter)
- [ ] [F2] Oggetti avanzati (smart object)
- [ ] [F2] Apertura/salvataggio PSD con livelli
- [ ] [F3] Fluidifica, ritocco viso
- [ ] [F3] Armonizza (adatta luce e colore di un livello allo sfondo)
- [ ] [F3] Ricomponi/estendi tela (anche con AI generativa opzionale, vedi 6.12)

### 6.5 Grafica e testo
- [ ] [F1] Testo con font, colore, contorno, ombra, allineamento
- [ ] [F2] Forme vettoriali, strumento penna, stili di livello (ombra, bagliore, traccia, rilievo)
- [ ] [F2] Collage e griglie, template per social (post, storie, copertine)
- [ ] [F3] Testo su tracciato, stili di carattere/paragrafo

### 6.6 Video — Montaggio (CapCut + Premiere)
- [ ] [F1] Timeline con traccia principale + sovrapposizioni + audio; ingrandimento timeline, aggancio (magnete), marcatori
- [ ] [F1] Taglia, dividi, elimina, duplica, sposta, sostituisci clip
- [ ] [F1] Velocità costante, inverti, fermo immagine
- [ ] [F1] Volume, dissolvenza in/out audio
- [ ] [F1] Transizioni base (dissolvenza, scorrimento, zoom…)
- [ ] [F1] Formato tela 9:16 / 16:9 / 1:1 / 4:5 con riposizionamento; sfondo (sfocato, colore)
- [ ] [F1] Musica ed effetti sonori da file propri
- [ ] [F2] Multitraccia illimitato, sequenze annidate
- [ ] [F2] Montaggio a tre punti, ripple/roll/slip/slide, rifilatura dinamica
- [ ] [F2] Curve di velocità (speed ramp), interpolazione fotogrammi
- [ ] [F2] Picture-in-picture, metodi di fusione, opacità
- [ ] [F2] **Montaggio dal testo**: modifica il video cancellando parole dalla trascrizione
- [ ] [F2] Proxy automatici per file pesanti
- [ ] [F3] Multicamera, sincronizzazione clip tramite audio
- [ ] [F3] Interchange: FCPXML, OTIO, EDL

### 6.7 Video — Testi, sottotitoli, grafica
- [ ] [F1] Titoli e testi con animazioni di entrata/uscita
- [ ] [F1] **Sottotitoli automatici** dalla voce (italiano incluso), modificabili, con stili
- [ ] [F1] Import/export SRT e WebVTT
- [ ] [F2] Sottotitoli evidenziati parola per parola (stile reel), template di stile
- [ ] [F2] Sticker ed elementi grafici, template di titoli
- [ ] [F3] Template di progetto stile CapCut (sostituisci i media e ottieni il video)

### 6.8 Video — Effetti, keyframe, compositing
- [ ] [F1] Filtri colore pronti, effetti base (sfocatura, vignetta, grana, zoom)
- [ ] [F2] **Keyframe** su ogni parametro, con editor delle curve (Bézier)
- [ ] [F2] Maschere (forme e disegnate) con sfumatura, **maschere AI che seguono l'oggetto**
- [ ] [F2] Chroma key (green screen), rimozione sfondo AI senza green screen
- [ ] [F2] Stabilizzazione, correzione obiettivo
- [ ] [F2] Ritaglio, trasformazione, rotazione, specchio
- [ ] [F3] Motion tracking (testo/oggetti che seguono un punto)
- [ ] [F3] Motion graphics di base (After Effects/EffectCraft): composizioni, livelli forma, animatori testo, preset di animazione

### 6.9 Colore (video e foto)
- [ ] [F1] Regolazioni base identiche alla sezione Foto (stesso motore, coerenza tra foto e video)
- [ ] [F2] Ruote colore, curve, HSL secondario, LUT `.cube`
- [ ] [F2] Scope: istogramma, forma d'onda, vettorscopio, parade RGB
- [ ] [F2] Correzione colore automatica e abbinamento colore tra clip
- [ ] [F3] Spazi colore estesi, log camera, HDR

### 6.10 Audio
- [ ] [F1] Volume, dissolvenze, separazione audio dal video, muto
- [ ] [F2] Mixer con tracce, pan, meter di loudness (LUFS), normalizzazione per i social
- [ ] [F2] Riduzione rumore, **miglioramento voce** (AI), equalizzatore, compressore
- [ ] [F2] Ducking automatico della musica sotto la voce
- [ ] [F2] Rilevamento battiti (beat) per tagli a tempo
- [ ] [F3] Separazione voce/musica (stems), cambia-voce
- [ ] [F3] Voice-over registrato dall'app

### 6.11 AI locale (default, nessun costo, offline dopo il download del modello)
- [ ] [F1] Sottotitoli automatici (trascrizione)
- [ ] [F1] Rimozione sfondo dalle foto
- [ ] [F2] Selezione soggetto/cielo/persone e maschere AI su foto
- [ ] [F2] Segmentazione e tracking oggetti su video
- [ ] [F2] Rimozione oggetti (inpainting) su foto
- [ ] [F2] Riduzione rumore foto, upscaling
- [ ] [F2] Miglioramento voce, riduzione rumore audio
- [ ] [F2] Taglio automatico dei silenzi, rilevamento cambi scena
- [ ] [F2] Auto-reframe 16:9 → 9:16 seguendo il soggetto
- [ ] [F3] Rimozione oggetti su video, interpolazione fotogrammi, mappa di profondità
- [ ] [F3] Sintesi vocale (text-to-speech) locale in italiano

### 6.12 AI generativa (opzionale, sempre disattivata di default)
Tre modalità scelte dall'utente:
1. **Locale leggera** (default): solo le funzioni della sezione 6.11.
2. **Chiave API propria**: l'utente collega i propri provider (immagini, video, voce); l'app mostra stima dei costi e non invia nulla senza conferma.
3. **Modelli generativi locali**: scaricabili a parte, consigliati solo su PC potenti.
Funzioni [F4]: riempimento/estensione generativa, genera immagine da testo, ricomponi, riluce (relight), estensione clip video, voce AI, script → video.

### 6.13 Esportazione
- [ ] [F1] Foto: JPG, PNG, HEIC, WebP, TIFF, con qualità, ridimensionamento, metadati sì/no, export multiplo
- [ ] [F1] Video: MP4 H.264 fino a 4K, 24/25/30/60 fps, preset social (Reels, TikTok, Shorts, YouTube)
- [ ] [F2] Video: HEVC, export solo audio, GIF, sequenze di immagini, coda di export
- [ ] [F2] Preset di export personalizzati
- [ ] [F4] 8K, ProRes, DNxHR, AV1, alpha/trasparenza

### 6.14 Sync tra dispositivi
- [ ] [F2] Disattivato di default. Se attivato, l'utente sceglie una cartella cloud (iCloud Drive, OneDrive, Google Drive): progetti e catalogo vi vengono salvati.
- Gestire i conflitti (file di blocco, copia di backup in caso di modifiche contemporanee) e i media mancanti (ricollega file).

### 6.15 Preset creati da AI esterne (Claude, ChatGPT, Gemini, …)
Ponte verso l'assistente AI prima della Fase 4, senza modelli nell'app.
- [ ] [F1] Formato preset **aperto, testuale e documentato** (JSON con schema versionato, estensione `.lenpreset`): un preset è una lista di comandi del registro con i loro parametri (es. temperatura +15, curva, LUT, taglio silenzi sopra 0,5 s, stile sottotitoli).
- [ ] [F1] Import da file, da testo incollato e da link; **validazione** contro lo schema, anteprima delle modifiche prima di applicarle, errori comprensibili.
- [ ] [F1] File `docs/PRESET_FORMAT.md` + **prompt pronto da copiare** nell'app ("Crea preset con un'AI"): l'utente lo incolla in Claude/ChatGPT/Gemini insieme alla sua richiesta e riceve un `.lenpreset` valido.
- [ ] [F2] Preset foto (sviluppo, maschere), video (colore, velocità, transizioni, stile titoli/sottotitoli), audio ed export; preset combinati.
- [ ] [F2] Export dei preset propri nello stesso formato, per condividerli.
- Sicurezza: un preset contiene solo comandi ammessi e parametri entro i limiti; nessun codice eseguibile, nessun accesso a file o rete.

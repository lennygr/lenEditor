# 0003 — Cosa fa la versione web, anche su iPhone

- Stato: **accettata** (Leo, 2026-12-18)
- Data: 2026-12-18

## Verifiche eseguite in Fase 0
- Build web di LenEditor (`apps/web/build.sh`, profilo `release-web`): **wasm 7,9 MB, 2,35 MB gzip** (budget SPEC: < 10 MB compressi al primo caricamento). Senza `wasm-opt`: con binaryen recente si scende ancora.
- Chromium headless (Playwright): l'app si avvia e disegna con **WebGL2** quando WebGPU non ha adattatore; `VideoEncoder`, `VideoDecoder`, `AudioDecoder` e OPFS presenti. Con WebGPU via SwiftShader il canvas risultava vuoto nello screenshot headless: **da riverificare su GPU reale** (Chrome, Safari) prima di Fase 1.
- Pagina non ancora cross-origin isolated (COOP/COEP): servirà per thread wasm (`SharedArrayBuffer`). GitHub Pages non permette header personalizzati → si usa un service worker che li aggiunge (tecnica `coi-serviceworker`), da provare in Fase 1.

## Safari su iPhone (fonti pubbliche, non provato su dispositivo)
- **WebGPU** attivo di default da Safari 26 (iOS 26) — note di rilascio Safari 26. Sui dispositivi con iOS precedente resta WebGL2.
- **WebCodecs**: decodifica/codifica video disponibili in Safari da alcune versioni; supporto audio e codec specifici (HEVC, AV1) da verificare sul dispositivo.
- **Memoria**: WebKit bug 269777 ("Only ~300 MB of RAM is reliably available to WebAssembly pages"); oltre si rischia la chiusura della scheda.

## Proposta: cosa fa il web su iPhone
| Funzione | Web su iPhone | Web desktop |
|---|---|---|
| Foto: sviluppo, preset, export JPG/PNG/WebP | Sì, con anteprima ridotta e tile | Sì |
| Foto RAW | Sì, una alla volta (decodifica a tile) | Sì |
| Batch | Fino a poche decine di foto, in sequenza | Sì |
| Video | Leggero: fino a 1080p, poche clip, export 1080p con WebCodecs | Fino a 4K con proxy |
| 4K su iPhone nel browser | **No** (limite memoria) → usare l'app iOS | Sì |
| AI locale | Solo modelli piccoli (scontorno, trascrizione *tiny/base*) | Sì |

Budget di memoria web su iPhone: **≤ 250 MB** per l'app; oltre si passa a proxy e anteprime ridotte.

## Fonti
- Safari 26 release notes: https://developer.apple.com/documentation/safari-release-notes/safari-26-release-notes
- WebKit bug 269777: https://bugs.webkit.org/show_bug.cgi?id=269777

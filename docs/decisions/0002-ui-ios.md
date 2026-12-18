# 0002 — Interfaccia iPhone/iPad: egui (A) o SwiftUI + core Rust (B)

- Stato: **accettata: B (SwiftUI + core Rust)**, approvata da Leo il 2026-12-18; misure dello spike da riportare qui
- Data: 2026-12-18

## Contesto
SPEC §4.2: confrontare A) egui su iOS con layout touch e B) SwiftUI nativa + core Rust via FFI (UniFFI) + canvas wgpu su Metal, misurando fps, memoria e peso su un prototipo (apri foto, slider esposizione con anteprima GPU, mini-timeline).

## Cosa è stato fatto in Fase 0
- `apps/ios/len-ffi`: libreria statica Rust con un'API C minima (sessione, esposizione via registro comandi, undo). **Compila per `aarch64-apple-ios`** (libreria `.a` di ~18 MB non ottimizzata per dimensione; il peso finale dipende da LTO e strip).
- `len-ui` (egui + eframe + wgpu) **supera `cargo check` per `aarch64-apple-ios`**: l'opzione A è tecnicamente percorribile, ma eframe non ha un runner iOS ufficiale (servirebbe un piccolo shell `UIApplication` + `winit`).
- **Non eseguito**: il prototipo su iPhone e le misure. Il container di sviluppo è Linux e non ha Xcode né simulatore; GitHub Actions ha runner macOS ma non misura fps su un iPhone reale.

## Confronto (da confermare con le misure)
| Criterio | A) egui su iOS | B) SwiftUI + Rust |
|---|---|---|
| Touch e gesti (pinch, swipe, timeline) | Da costruire a mano; egui gestisce multitouch base | Nativi (`MagnifyGesture`, `DragGesture`), feedback aptico |
| Fluidità | Ridisegno completo a ogni frame: va bene con GPU, consuma più batteria | UI nativa + canvas Metal solo per l'anteprima |
| Peso app | Più piccolo (un solo binario) | +UniFFI e SwiftUI (pochi MB) |
| Tastiera, trackpad, Apple Pencil su iPad | Parziale (Pencil come tocco) | Completo (PencilKit, pressione, hover) |
| Accesso a Foto/File | Via FFI verso PhotosUI comunque | Diretto (`PhotosPicker`, `fileImporter`) |
| VoiceOver | Limitato (accesskit non copre iOS) | Completo |
| Codice da scrivere | Meno: stessa UI di desktop/web | Più: UI iOS separata (circa 1/3 delle schermate) |

## Proposta
**B (SwiftUI + core Rust)**, perché la SPEC chiede una UX touch stile CapCut, Apple Pencil, accesso alle Foto e VoiceOver: sono i punti dove A è più debole. Il costo è una UI iOS separata, contenuto perché tutta la logica (comandi, render, codec) resta nel core Rust.

## Spike (senza Mac)
Leo non ha un Mac. L'app iOS si compila su runner macOS di GitHub Actions (`.github/workflows/ios.yml`), che produce un `.ipa` non firmato; Leo lo installa sull'iPhone con il suo strumento di sideload (che lo firma). Fps e memoria si leggono da un indicatore dentro l'app (CADisplayLink e `task_vm_info`), il peso dal `.ipa`. Si misura solo la variante B.

## Risultati spike — simulatore iPhone 17 Pro (GitHub Actions, macOS 26), 2026-12-18
Test automatico (`LEN_AUTOTEST=1`): foto sintetica 12 MP (4032×3024), anteprima wgpu/Metal disegnata a ogni fotogramma, esposizione mossa dal registro comandi per 20 s.
| Misura | Valore |
|---|---|
| Fps anteprima (ogni fotogramma) | 53–60 (limite del display del simulatore: 60) |
| Memoria (phys_footprint) | 72 MB massimo con la foto 12 MP caricata |
| Peso `.ipa` | ~1,8 MB |
| Cronologia | 600 modifiche dello slider = 1 voce (gesto unito) |

Note: la GPU del simulatore è quella del Mac, quindi gli fps sono indicativi. Correzione trovata: su simulatore (e iPhone vecchi) servono i limiti `downlevel_defaults` di wgpu, con i limiti predefiniti il dispositivo GPU non si crea. Misure su iPhone reale: da fare.

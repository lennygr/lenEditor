# Formato `.lenpreset` (bozza, versione 1)

Un preset è un file **JSON UTF-8** con estensione `.lenpreset`. Contiene una lista di comandi del registro di LenEditor con i loro parametri. È pensato per essere scritto anche da un'AI (Claude, ChatGPT, Gemini…) e importato nell'app.

## Struttura
```json
{
  "format": "leneditor.preset",
  "version": 1,
  "name": "Tramonto caldo",
  "description": "Più caldo e un po' più luminoso",
  "target": "photo",
  "author": "facoltativo",
  "steps": [
    { "command": "photo.develop.temperature", "params": { "value": 15 } },
    { "command": "photo.develop.exposure", "params": { "value": 0.3 } }
  ]
}
```

| Campo | Obbligatorio | Regole |
|---|---|---|
| `format` | sì | Esattamente `leneditor.preset` |
| `version` | sì | Intero; l'app rifiuta versioni più nuove di quella che conosce |
| `name` | sì | Testo |
| `description` | no | Testo |
| `target` | sì | `photo`, `video`, `audio`, `export` o `mixed` |
| `author` | no | Testo |
| `steps` | sì | Da 0 a 256 passi, applicati in ordine |
| `steps[].command` | sì | Id di un comando del registro marcato come ammesso nei preset |
| `steps[].params` | no | Oggetto; ogni parametro deve esistere e stare nei limiti |

Campi non previsti → errore (niente estensioni silenziose).

## Comandi disponibili (Fase 0)
| Comando | Parametro | Limiti | Neutro |
|---|---|---|---|
| `photo.develop.exposure` | `value` (stop) | −5 … 5 | 0 |
| `photo.develop.contrast` | `value` | −100 … 100 | 0 |
| `photo.develop.temperature` | `value` | −100 … 100 | 0 |
| `photo.develop.saturation` | `value` | −100 … 100 | 0 |

L'elenco aggiornato si ottiene con `leneditor-cli commands`. L'elenco crescerà in Fase 1 (curve, HSL, color grading, video, sottotitoli, export).

## Sicurezza
- Solo comandi del registro con `preset_safe = true`.
- Parametri validati per tipo e limiti; numeri non finiti rifiutati.
- Nessun codice, percorso di file o URL eseguito o letto dal preset.
- Errori con il numero del passo (es. "step 0: parameter `value`: 50 is outside -5..=5").
- L'app mostra l'anteprima prima di applicare; il preset applicato è annullabile.

## Validazione
```sh
cargo run -p leneditor-cli -- check-preset mio.lenpreset
```

## Prompt per le AI (bozza, da mostrare nell'app in "Crea preset con un'AI")
```
Crea un preset per LenEditor. Rispondi solo con JSON valido, senza commenti.
Formato: {"format":"leneditor.preset","version":1,"name":"...","description":"...","target":"photo","steps":[{"command":"...","params":{"value":N}}]}
Comandi ammessi e limiti:
- photo.develop.exposure: value da -5 a 5 (stop)
- photo.develop.contrast: value da -100 a 100
- photo.develop.temperature: value da -100 a 100 (positivo = più caldo)
- photo.develop.saturation: value da -100 a 100
Non usare altri comandi o campi. Richiesta: <descrivi l'effetto che vuoi>
```

## Versioni future
- Versione 2 (F1/F2): comandi video, audio, export; preset combinati; campo `requires` con la versione minima dell'app.
- Le migrazioni tra versioni sono fatte dall'app all'import.

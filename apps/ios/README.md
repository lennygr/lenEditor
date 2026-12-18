# LenEditor per iPhone/iPad

Fase 0: c'è solo `len-ffi`, una libreria statica Rust con un'API C minima (sessione, esposizione tramite registro comandi, undo). La UI iOS dipende dalla decisione `docs/decisions/0002-ui-ios.md`.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p len-ffi --release --target aarch64-apple-ios        # dispositivo
cargo build -p len-ffi --release --target aarch64-apple-ios-sim    # simulatore (Mac Apple Silicon)
```

Installazione su iPhone senza App Store (Fase 1): build da Xcode con account Apple gratuito (da rifirmare ogni 7 giorni) oppure AltStore/SideStore; in alternativa la versione web da Safari.

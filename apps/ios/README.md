# LenEditor per iPhone/iPad

Scelta: **SwiftUI + core Rust** (`docs/decisions/0002-ui-ios.md`).

- `len-ffi/`: libreria statica Rust con API C (`include/len_ffi.h`): sessione, comandi di sviluppo, undo/redo, anteprima GPU wgpu su `UIView` (Metal).
- `LenEditor/`: app SwiftUI; il progetto Xcode si genera con XcodeGen da `project.yml`.

## Build senza Mac (GitHub Actions)
Il workflow `.github/workflows/ios.yml` compila tutto su un runner macOS e pubblica `LenEditor.ipa` (non firmato) tra gli artifact dell'esecuzione. Si installa sull'iPhone con uno strumento di sideload che lo firma (AltStore, SideStore, Sideloadly).

## Build su un Mac
```sh
rustup target add aarch64-apple-ios
cargo build -p len-ffi --release --target aarch64-apple-ios
brew install xcodegen && (cd apps/ios/LenEditor && xcodegen generate && open LenEditor.xcodeproj)
```

## Spike: cosa misurare sull'iPhone
L'indicatore in alto a sinistra mostra fotogrammi disegnati al secondo e memoria (attuale e massima). Attiva "Disegna ogni fotogramma" per misurare gli fps massimi; muovi gli slider con una foto grande; scorri e pizzica la timeline.

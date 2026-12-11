# Building K86 Studio

The app is [Tauri 2](https://tauri.app) with a [Svelte 5](https://svelte.dev) interface. It only builds and runs on Windows: the keyboard, audio, tray and startup code use Win32 APIs directly.

## Prerequisites

- Windows 10 or 11, 64-bit
- [Node.js](https://nodejs.org) 22 or newer (Vite 8 needs 20.19+)
- [Rust](https://rustup.rs) stable, with the MSVC toolchain (`rustup default stable-msvc`)
- Microsoft C++ Build Tools ("Desktop development with C++")
- WebView2 Runtime (already present on Windows 11 and on up-to-date Windows 10)

Tauri's own guide covers these in detail: <https://tauri.app/start/prerequisites/>.

## Run in development

```powershell
cd app
npm ci
npm run tauri dev
```

The interface reloads on save; Rust changes rebuild and restart the app. Close any other running copy first: the app is single-instance, and a second launch only focuses the first window.

## Build the installer

```powershell
cd app
npm run tauri build
```

The installer lands in `app/src-tauri/target/release/bundle/nsis/K86 Studio_<version>_x64-setup.exe`. It installs per user (no administrator prompt) and downloads the WebView2 Runtime if it is missing.

## Checks

The same ones CI runs:

```powershell
cd app
npm run build                       # interface
cd src-tauri
cargo clippy --all-targets --locked # lints
cargo test --locked                 # unit tests
```

## Project layout

```
app/
  src/                 Svelte interface
    App.svelte         window shell: sidebar, sections, section-change camera
    lib/k86.svelte.js  shared state and the calls to Rust
    lib/*.svelte       one component per section (Inicio = Home, Luz = Lighting, Tela = Screen, Knob, Backup)
  src-tauri/
    src/lib.rs         Tauri commands and app setup
    src/teclado.rs     the worker thread that owns the keyboard (cable, 2.4G relay, Bluetooth)
    src/hid.rs         HID access through Win32
    src/audio.rs       Windows audio (Core Audio) for the knob
    src/musica.rs      music mode: loopback capture and FFT
    src/tela.rs        screen gallery and send record
    src/backup.rs      backups
    src/bandeja.rs     tray icon and popup
    src/bloqueio.rs    key lock (keyboard hook)
    src/inicio.rs      start with Windows
    src/atualizacao.rs update notice
    dados/matriz_137.bin  factory key map, used to translate matrix indexes to key codes
```

Identifiers are in Portuguese (the project started that way); comments are in English. A short glossary: `luz` = light, `lateral` = side strip, `tela` = screen, `tecla` = key, `desenho` = drawing, `quadro` = frame, `gravar` = write, `ler` = read, `aviso` = event, `bandeja` = tray, `bloqueio` = key lock, `perfil` = profile, `giro` = turn, `aperto` = press, `saída` = audio output.

## Releasing

1. Update the version in `app/package.json`, `app/package-lock.json` and `app/src-tauri/Cargo.toml` (Tauri reads it from `Cargo.toml`).
2. Add the release to `CHANGELOG.md`.
3. Commit, then tag and push: `git tag v1.2.3 && git push origin v1.2.3`.
4. The *Release* workflow builds the installer, creates a **draft** release with it and attaches `SHA256SUMS.txt`. Review the draft on GitHub and publish it.

The installer is not code-signed. The app does not update itself; it only checks the latest release on GitHub and links to it (see `atualizacao.rs`).

# Contributing

Thanks for helping. This project has two halves, and both welcome contributions:

- **K86 Studio**, the Windows app in `app/`.
- **The protocol research** in `docs/` and `scripts/`: what each USB command does, measured on real hardware.

## Before you start

- **Read [docs/SAFETY.md](docs/SAFETY.md).** Some commands erase the key map, the screen or the Bluetooth pairings, and the flash has limits. Never send unknown write commands to find out what they do.
- **Back up your keyboard first**, with the app's Backup section or `scripts/estado.py <name>`.
- For anything bigger than a small fix, open an issue first so we can agree on the approach. Questions and loose ideas fit better in [Discussions](https://github.com/P0sseid0n/k86-keyboard/discussions).

## Working on the app

Setup, checks and the project layout are in [docs/BUILDING.md](docs/BUILDING.md). In short:

```powershell
cd app
npm ci
npm run tauri dev
```

Guidelines:

- Keep the existing style: small modules, Portuguese identifiers (see the glossary in BUILDING.md), **English comments and interface text**.
- Every write to the keyboard should wait for the flash (`0F 00`) and verify by reading back, like the existing commands in `teclado.rs`.
- The interface must work with the keyboard only (focus, arrows, Enter/Space) and respect `prefers-reduced-motion`.
- Run `npm run build`, `cargo clippy --all-targets` and `cargo test` before opening a pull request.

Good first areas: the **Keys & Fn** and **Macros** sections are not built yet, but their commands are mapped in [PROTOCOL.md](docs/PROTOCOL.md) (§10 and §11) and the backup code already reads and writes them.

## Working on the protocol

- Mark what you tested on the keyboard (✅), what you only saw in code or other docs (📄) and what does not work (❌), as PROTOCOL.md does.
- Include the firmware version (`cmd 128`), the connection (cable, 2.4G, Bluetooth) and the date.
- Raw captures go in `captures/`. Don't commit captures with text you typed, device serials or MAC addresses (mask them as `XX:XX:XX:…`).
- Don't commit code or assets extracted from the official app; `.gitignore` already excludes the extraction outputs.

## Other keyboards

The K86 belongs to a family of ROYUAN/RongYuan keyboards (`yc500` / `yc3121`, VID `3151`) sold under several brands. If you have a sibling model, an issue with the output of `python scripts/hidlist.py` and the reply to `cmd 143` (model ID) and `cmd 128` (firmware) is a great start. Use the *Other keyboard model* issue template.

## Commits and pull requests

- Commit messages follow `type(scope): Subject`, for example `feat(app): Add macro editor` or `docs(protocol): Document cmd 39`. Types: `feat`, `fix`, `ref`, `perf`, `docs`, `test`, `build`, `ci`, `chore`.
- One change per pull request, with a description of what you tested and on which connection.

By contributing, you agree that your contribution is licensed under the [MIT License](LICENSE).

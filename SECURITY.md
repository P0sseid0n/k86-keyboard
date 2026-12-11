# Security

## What the app can do on your PC

K86 Studio needs a few powerful Windows features. This is the full list, so nothing comes as a surprise:

| Feature | Why | Where |
|---|---|---|
| Raw HID access to the keyboard | To send commands and read events. Only devices with VID `3151` are opened | `hid.rs`, `teclado.rs` |
| Low-level keyboard hook (`WH_KEYBOARD_LL`) | **Only while "Lock keys" is on**, to block every key until you unlock with the mouse. The pressed keys go to the on-screen drawing and nowhere else. The hook is removed when you unlock or the app exits | `bloqueio.rs` |
| Audio loopback capture | **Only in Music mode**, to turn the PC's sound into the keyboard's 32 light bars. The audio is analyzed in memory and never stored or sent | `musica.rs` |
| Core Audio control | Knob actions: volumes, mute, default output | `audio.rs` |
| Simulated volume keys | So Windows shows its volume flyout when the knob changes the volume | `audio.rs` |
| Registry `HKCU\…\Run` | Only when "Start with Windows" is on | `inicio.rs` |
| One HTTPS request to `api.github.com` | Update notice, once per launch, can be turned off. Sends no data besides the request itself | `atualizacao.rs` |

The app has no telemetry, no account and no other network access.

## Reporting a vulnerability

Please **don't open a public issue** for security problems. Use GitHub's private reporting instead: *Security → Report a vulnerability* on this repository. Include what an attacker could do, the steps to reproduce and the app version.

You should get a reply within a week. Fixes go into a new release, and the report is credited unless you prefer otherwise.

## Supported versions

Only the latest release gets fixes.

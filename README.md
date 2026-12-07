# k86-keyboard

A complete map of the **Attack Shark K86RGB** keyboard over the USB cable, the 2.4G receiver and Bluetooth (2026-11-12 to 11-14): protocol, scripts, backups and measurements. It is the foundation for our own app to replace the official one.

> Unofficial project, not affiliated with Attack Shark or ROYUAN. Some commands write to the keyboard's flash or can erase it: read [SAFETY.md](docs/SAFETY.md) before sending anything.

## Where to start
| File | Contents |
|---|---|
| [PROTOCOL.md](docs/PROTOCOL.md) | **Every command**: lights, screen, keys, Fn layer, macros, options, settings, keyboard events, with what was tested and what was not |
| [FEATURES.md](docs/FEATURES.md) | What our own app can offer beyond the official one, and the suggested development order |
| [SAFETY.md](docs/SAFETY.md) | Dangerous commands, flash limits, safe pacing and incidents |
| [SCRIPTS.md](docs/SCRIPTS.md) | What each script does and how to run it |
| [REFERENCES.md](docs/REFERENCES.md) | External documentation and where the official app's code lives |

The code (scripts and app) still uses Portuguese names and comments; [SCRIPTS.md](docs/SCRIPTS.md) has a short glossary. The app's interface is in English.

## Folders
```
docs/                     protocol, safety, features, scripts and references
app/                      our own app (Tauri 2 + Svelte)
design/                   HTML prototypes of the app's interface
scripts/                  Python tools (direct USB via ctypes); dependencies in requirements.txt
  reverse_engineering/    searches in the official app's bundle and in iot_driver
backups/
  keymap/                 factory key map (matriz_137.bin), factory Fn layer (fn_144_idx0.bin), profiles
  per_key_color/          drawings (number 2 has 1–6, QWER, ASDF in red)
  state/                  full snapshots: before, after the reset, restored
  screen/                 "Pato Baila" GIF (104 frames, 20 ms) and app data
  usb/                    USB configuration descriptor
captures/
  events/                 keyboard events captured in the tests (ev1..ev15: cable, 2.4G, Bluetooth, Fn + 1–4, Fn + Esc/Backspace held)
  polling_rate/           polling rate measurements (cable and 2.4G, 1000 Hz and 125 Hz)
  misc/                   keys, battery, sleep, Fn + 1–4, BLE scan, read scan, diagnostic images
```

## Summary of what was mapped
- **Main light**: modes 1–24, 66, speed, brightness, color and directions ✅
- **Side light**: modes 0–5 ✅
- **Live reactive light**: screen color and 32 music bars ✅
- **Per-key color**: 3 drawings ✅
- **Per-key animated light** (mode 66, not offered by the official app) ✅
- **240×135 screen**: still images, GIF, clock, language and wipe; sending about 14× faster than the official app ✅
- **Key map**: key by key and whole ✅
- **Fn layer**: writable with cmd 16; the official app uses cmd 21, which the K86 ignores ✅
- **Rotary knob** ✅
- **Macros**: 50 slots, 3 modes ✅
- **Options** (Win lock, WASD/arrows, ledOff/power saving), profile, debounce, Auto-OS ✅
- **Keyboard events to the PC**: Fn shortcuts, flash writes, screen wipe, "open program" ✅
- **Factory reset**: what changes and what does not ✅
- **Wireless**: mode detection (cable / 2.4G / Bluetooth); lights, macros, key map, Fn layer and events through the 2.4G receiver and over Bluetooth; battery ✅. Screen: cable only (Bluetooth accepts a still image blind; a GIF over Bluetooth and any image over 2.4G get stuck at 100%)
- **Does not work over the cable**: polling rate (not wireless either), sleep, wireless channels (Fn + 1–4); the battery reading over the cable stays frozen ❌
- **Static audit** (11/14, Fable 5.2 subagent): formats checked against the new app's code; fixes applied to the documents and scripts

## Keyboard state when the mapping was finished (2026-11-13)
| Item | Value |
|---|---|
| Main light | static white `87 01 04 04 07 B4 B4 B4` |
| Side light | **static white** `88 01 00 04 07 FF FF FF` |
| Options | `86 00 02 00 00` |
| Profile | 0 |
| Debounce | 1 |
| Polling rate | 1000 Hz (no real effect) |
| Sleep | 180/180/1620/1620 s |
| Auto-OS | off |
| Key map and Fn layer | factory |
| Macros | empty |
| Color drawings | 1 = all green, 2 = 1–6/QWER/ASDF red, 3 = empty |
| Screen | only the "Pato Baila" GIF |
| Firmware | V114, screen OLEDV106 |

## License
[MIT](LICENSE). "Attack Shark" and "K86" are trademarks of their owners; this project only documents how to talk to the hardware.

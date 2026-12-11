# Features

What the K86 can do over USB, what K86 Studio already uses, and what is left for whoever wants to build on it. The bytes behind each item are in [PROTOCOL.md](PROTOCOL.md).

Legend: **App** = in K86 Studio today. **Protocol** = mapped and tested with the scripts, not in the app yet. **No** = the keyboard does not support it (or not over that connection).

## Status

| Feature | Status | Notes |
|---|---|---|
| Main light: 24 effects, color, speed, brightness, direction | App | Cmd 7 / read 135 |
| Side strip: 6 modes, color, speed | App | Cmd 8 / read 136 |
| Sync the side strip with the keys (color, effect, speed) | App | Done by the app, not the firmware |
| Music mode with the PC's real sound | App | WASAPI loopback + cmd 13, 32 bars every 40 ms. Needs the app open |
| Per-key color drawings (3 slots) | App | Cmd 12 / read 140; editor with brush, fill, picker, eraser |
| Per-key animated light (mode 66) | App | Cmds 24/25. Not offered by the official app on the K86 |
| Screen 240×135: GIF and 5 still images | App | Cable only. ~14× faster than the official app |
| Screen wipe and resend | App | Cmd 172 wipes everything; the app resends what you keep |
| Profiles 1–4 | App | Cmd 5 / read 133 |
| Win key lock, WASD as arrows, all lights off | App | Options, cmd 6 / read 134 |
| Rotary knob: factory actions (volume, mute, play, scroll, zoom…) | App | Written to the key map; works without the app |
| Rotary knob: app actions (per-app volume, linked outputs, mic mute, switch output) | App | Code `06 80 00 n`; needs the app open |
| Key lock (block every key on the PC until unlocked with the mouse) | App | Windows keyboard hook, see [SECURITY.md](../SECURITY.md) |
| Live connection status, battery, firmware | App | Cable, 2.4G receiver and Bluetooth |
| Follow Fn shortcuts in real time | App | Keyboard events on col05 |
| Full backup and restore, export/import, automatic backup before restore | App | Lights, options, sleep, key map, Fn layer, macros, drawings |
| Detect a factory reset done on the keyboard | App | Event `05 0D`; Backup offers to restore |
| Key map, key by key and whole profile | Protocol | Cmds 19 and 9, read 137 (`scripts/teclas.py`, `fnlayer.py`). Backup/restore already uses it |
| Fn layer (126 Fn combinations) | Protocol | Cmd 16, read 144. The official app writes cmd 21, which the K86 ignores |
| Macros: 50 slots, 3 modes | Protocol | Cmd 22, read 139 (`scripts/macro.py`). Backup/restore already uses it |
| Screen color mode (whole keyboard in one live color) | Protocol | Mode 21 + cmd 14, no flash writes |
| Screen clock and language | Protocol | Cmds 40 and 39 |
| Debounce, sleep timers, Auto-OS | Protocol | Backup/restore covers debounce and sleep |
| Polling rate | No | Accepted but has no real effect |
| Sleep, wireless channels (Fn + 1–4) over the cable | No | Only meaningful wireless |
| Screen over 2.4G | No | Gets stuck at 100% |
| Screen over Bluetooth | No | A small still image works blind; GIFs get stuck |
| Firmware update | Not planned | Risky and unrecoverable; see [SAFETY.md](SAFETY.md) |

## What the official app does not do on the K86

| Feature | Official app (V2.1.48 and V3.1.12) | K86 Studio |
|---|---|---|
| Per-key animated light | Not offered for the K86 | Mode 66 editor |
| Side strip settings | Not shown for the K86 | Full control, plus sync with the keys |
| Music with the PC's sound | Did not react to sound in our test | Real audio capture |
| Follow Fn shortcuts | Goes out of date | Real-time events |
| Show and undo the lights-off/power-saving state | Not shown | Shown, one click to undo |
| Sending a 104-frame GIF to the screen | ~20 min | ~1.5 min |
| Full backup and restore | No | Yes |
| Fn layer editing | Writes a command the K86 ignores | Protocol mapped (not in the app yet) |

## Ideas that the protocol allows

- **The keyboard controlling the PC.** Any key, Fn + key or knob gesture can be given the code `06 80 00 n`. When pressed, the keyboard sends `05 80 00 n` and the app can run any action: switch audio output, mute the microphone, open a project, run a script. F13–F24 work too, as regular keys.
- **The keyboard showing the PC's state.** The music bars (32 columns from 0 to 6) and the screen color mode update every 40 ms without writing to flash, so they can show CPU, network traffic or a status color live.
- **Per-app profiles.** Change light, screen or knob actions when a game or program gets focus.

## What not to promise

- **Live per-key light**: each drawing change writes to flash and blinks the keyboard. At most one every ~5 s.
- **Video on the screen**: each image writes to flash. At most about one image per second, with wear.
- **Live option changes**: every options write (cmd 6) blinks the lights once.

# Safety, limits and incidents

## Commands that must never be sent
| Command | Effect |
|---|---|
| `7F 55 AA 55 AA` | enters the bootloader and **erases the key map** |
| 48, 49, 64, 65, 50, 186 (C0/C2), 176/177, 192/193, 178 | firmware updates for the screen, MLED and flash (the K86 has no MLED) |
| 172 | erases **all** screen images. It works, but only use it on purpose and with a backup of the GIFs |
| 2 | factory reset: erases the per-key color drawings and changes the main light and the debounce (over 2.4G it also changes the side light) |

## Screen over wireless
- **GIFs and images over the cable only.** Over 2.4G the screen gets stuck at "100%"; over Bluetooth a small still image worked blind, but a GIF got stuck at "100%". To unlock it: wipe (cmd 172) + resend over the cable (`scripts/gif_pausa.py`).

## The flash (keyboard memory) and lockups
- Almost every write goes to flash: light, side light, options, drawings, key map, macros and screen.
- While writing, the keyboard sends `05 0F 01 00`; when done, `05 0F 00 00`. **Wait for the end before the next command.**
- Several light changes in a row (10 in 75 s) made the keyboard **go dark and stop typing for 2–3 s**, without dropping the USB connection.
- A per-key drawing every 1 s leaves the keyboard almost always dark and dropping keys. Use at most 1 every ~5 s.
- When writing keys one by one (cmd 19), wait 0.5 s between writes; with less, the first ones get lost.
- The live channels do **not** write to flash and can be used nonstop: screen color (cmd 14) and music bars (cmd 13).

## Screen
- Safe pacing: **0.32 ms per packet, 0.3 s between frames and ≥0.5 s before each announcement**.
- 0.27 ms is the limit: it worked several times, but once left a white stripe in one frame.
- 0.21 ms drops packets, and the screen gets stuck at "loading X%".
- The keyboard does not report an incomplete image. If one frame is lost, the following ones come out wrong.
- Announcing right after another send causes a ~34 s lockup (announcements rejected).
- Sending images nonstop wears the flash. The screen is not suitable for video or for a dashboard updated every second.

### Incident of 2026-11-12
- After 30 images in a row in a stress test, the GIFs started coming out with broken frames.
- After a wipe (cmd 172), the 104-frame GIF stayed white.
- **Fixed by:** reconnecting the keyboard and resending slowly, at the official app's pace.
- The cause was mapped later: each frame's 64 KB area is erased before writing, and the pause between frames and before the announcement is mandatory.

## Lights off that do not come back
- It is almost always **Fn + ]**, which turns on `ledOff` and power saving together. Check cmd 134: bit 4 of byte 2 and byte 4.
- The official app blocks the effects when power saving is on and does not say why.

## Fn + Esc / Fn + Backspace
- ⚠️ **Fn + Esc held ~3–5 s = factory reset from the keyboard** (tested on 11/13). The lights go off and come back as a rainbow, and the event `05 0D` arrives.
  - Changes the main light, the side light and the debounce, and erases the per-key color drawings (like cmd 2).
  - **Erases the Bluetooth pairings.** Channel 1 goes back to pairing mode with a **new address**, and every device (PC, laptop) has to remove the keyboard and pair again.
  - Short tap: nothing.
  - Before any test near Esc, save a snapshot (`scripts/estado.py`). To restore: `scripts/restaurar_sem_fio.py` or the light scripts over the cable.
- **Fn + Backspace** (`0A 08`): nothing, neither a short tap nor held ~5 s.

## Firmware update
- `iot_driver` has updates over the cable (bootloader `7F 55 AA 55 AA`) and **over Bluetooth** (`upgradeOTAGATT`, "RY KB OTA"). Do not use either: the firmware comes from the manufacturer's server, and it is unclear whether the K86 can be recovered if the update fails.
- Do not scan unknown write commands (0–127).
- Key codes `02 00 81/82/83 00` power off, suspend and wake the PC. Only write them to a key on purpose.

## Before changing anything big
Run `scripts/estado.py <name>` to save a full snapshot of the keyboard to `estado_<name>.json`. It does not include per-key color drawings 2 and 3 or the screen images, which cannot be read back.

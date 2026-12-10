# Attack Shark K86RGB USB protocol

Everything discovered, measured and tested on the real keyboard between 2026-11-12 and 2026-11-13.

Legend:
- ✅ = tested on the keyboard.
- 📄 = only seen in the official app's code or in the documentation (sharkfin).
- ❌ = tested and does not work on the K86.

---

## 1. Identification

| Item | Value |
|---|---|
| Model | Attack Shark K86RGB |
| VID | `0x3151` |
| PID over the cable | `0x4015` |
| PID of the 2.4G receiver | `0x4011` |
| PID over Bluetooth | `0x4013` (`vid&023151_pid&4013`) |
| Model ID (cmd 143 → `8F 90 04`) | 1168 (`0x0490`) |
| Configuration in the new app | `layer: 3` (3 profiles), `fnSysLayer: {win: 1}` (only the Windows Fn layer is edited), `deBounce: 10` (maximum), screen `layer: ["1"…"5"]` |
| Firmware (cmd 128 → `80 14 01`, u16 LE = 0x0114) | V114; the latest version, according to the official app |
| Screen (cmd 173 → `AD 06 01 00 00`) | OLEDV106 |
| Family in the official app | `yc500_sg8967_soc` (old app) / `yc3121_sg8967_3m_soc` (new app, `dist/js/b74085e4.js`, base class `CommonKbYc500` in `438d24dc.js`), group `rongyuan_k_rgb` (manufacturer ROYUAN) |
| USB | 2.0, bcdDevice `0x0114` |

### USB interfaces (read from the descriptors, `scripts/usbdesc.py`)

| Interface | Endpoint | Size | bInterval | Use |
|---|---|---|---|---|
| MI_00 | `0x81` IN interrupt | 8 bytes | 1 ms | standard keyboard (boot) |
| MI_01 | `0x82` IN interrupt | 16 bytes | 1 ms | 5 collections: col01 consumer/media (page 0C), col02 system (01/80), col03 full keyboard (NKRO), col04 mouse, **col05 keyboard events (page FFFF, usage 1)** |
| MI_02 | `0x83` IN interrupt | 8 bytes | 1 ms | **command channel**: 65-byte Feature Report (ID 0 + 64), page FFFF usage 2 |

---

## 2. How to talk to the keyboard

### Direct path (recommended)
- Open the interface `\\?\hid#vid_3151&pid_4015&mi_02#...` with `CreateFileW`.
- Send: `HidD_SetFeature(handle, buffer, 65)`, with buffer = `[0x00] + the 64 command bytes`.
- Read the reply: `HidD_GetFeature(handle, buffer, 65)`. The 64 bytes after ID 0 are the reply.
- Works while the official app is open.
- Scripts: `scripts/hid.py` (class `Hid`) and `scripts/hidlist.py` (lists the paths).

### Through the official app's iot_driver (alternative)
- `iot_driver.exe` exposes gRPC-web on `127.0.0.1:3814`:
  - `/driver.DriverGrpc/sendMsg` sends (devicepath, 64-byte msg, checksumtype: BIT7=0, BIT8=1, NONE=2);
  - `readMsg` reads the reply;
  - `watchDevList` gives the exact device paths;
  - `getItemFromDb` reads the app's database.
- New app: `%APPDATA%\Attack Shark Driver v4\iot_driver_v215.exe`, same port.
- Script: `scripts/kb.py`. Reuse one HTTP connection; a new connection per packet exhausts the Windows ports (WinError 10048).

### Checksums (a packet with a wrong checksum is silently ignored)
- **BIT7**: `byte[7] = 255 − (sum of bytes 0..6) & 0xFF`. Most commands use this one.
- **BIT8**: `byte[8] = 255 − (sum of bytes 0..7) & 0xFF`. Used by the main light (7) and the side light (8).
- In commands with data (12, 16, 9, 22, 25, 37), the header is 8 bytes (with the BIT7 checksum in byte 7) and the data goes in bytes 8..63 (56 bytes per packet).

### Reads
Read commands (128 and above) use BIT7. After sending, wait ~80–100 ms and call `GetFeature`. If the keyboard does not recognize the command, `GetFeature` returns the previous reply. So always check byte 0 of the reply.

---

## 3. Command table

| Write | Read | Function | Status |
|---|---|---|---|
| 2 | — | factory reset | ✅ |
| 4 | 132 | polling rate | ❌ stores and returns the value, but changes nothing (section 13) |
| 5 | 133 | profile | ✅ |
| 6 | 134 | options | ✅ |
| 7 | 135 | main light | ✅ |
| 8 | 136 | side light | ✅ |
| 9 | 137 | full key map / key map read | ✅ |
| 12 | 140 | full per-key color drawing | ✅ |
| 13 | — | music (32 live bars) | ✅ |
| 14 | — | screen color (live color) | ✅ |
| 16 | 144 | full Fn layer | ✅ |
| 17 | 145 | debounce | ✅ |
| 18 | 146 | sleep time (write in bytes 8..15; **read in bytes 1..8**) | ✅ writes (only takes effect wireless) |
| 19 | — | one key of the map | ✅ |
| 20 | — | one key of the color drawing | ✅ |
| 21 | — | one key of the Fn layer | ❌ ignored on the K86 |
| 22 | 139 | macro | ✅ |
| 23 | 151 | Auto-OS | ✅ writes and reads (effect only on a Mac) |
| 24, 25 | — | per-key animated light | ✅ |
| 37 | — | screen image data | ✅ |
| 39 | — | screen language (toggle) | ✅ |
| 40 | — | screen clock | ✅ |
| 165 | — | screen image announcement | ✅ |
| 172 | — | screen wipe (erases all pages) | ✅ ⚠️ |
| — | 128 | firmware version | ✅ |
| — | 143 | model ID (u32 LE in bytes 1–4); byte 5 = 1 wireless (Bluetooth and 2.4G), 0 on the cable | ✅ |
| — | 173 | screen version | ✅ |
| — | 131 | **battery**: `83 %battery usb_mode` (see §16) | ✅ |
| 32, 34, 38, 42, 43, 171, 174 | — | screen indexes, system, weather, screen effects | ❌ ignored (the app builds 34 as `[34, 0, 0, 0, 0, 0, 0, ck, year_hi, year_lo, month, day, hour, min, sec, …system data]`, no effect on the K86) |
| — | 147, 148, 149, 150 | "simple" reads | ❌ no reply |
| 10 / 138 | — | enable/disable keys (`SET/GET_KEYENABLE`) | 📄 defined in the app, unused |
| 0x7F 55 AA 55 AA | — | bootloader | ⛔ NEVER (erases the key map and enters update mode) |
| 48/49/176/177, 64/65/192/193, 50/178, 186 | — | firmware updates (screen, MLED, flash, transfer) | ⛔ do not use |

---

## 4. Main light ✅

**Write:** `[7, mode, raw_speed, brightness, option, R, G, B, ck BIT8]`
**Read:** `[135]` → `87 mode raw_speed brightness option R G B`

- **Speed:** the new app uses `raw_speed = 5 − speed` (`MAXSPEED = 5`), with the on-screen speed from 0 to 4 → raw value from **1 (fastest) to 5 (slowest)**. ⚠️ 11/14 (wave, repeated twice): the value 5 is accepted, but makes the wave **faster** than 4. The K86's useful scale is **0 (fastest) to 4 (slowest)**; 5 is outside it. In the new app, the minimum speed becomes 5 and the K86 runs fast (an app bug). Compared with 0, 5 was also **much faster**: the real order of the values is still unclear. **Pending (the user will do it later):** `scripts/vel_rampa.py 4,3,2,1,0,5,6,8 10` and note whether each change speeds up or slows down. **In our own app: use `4 − speed` (0–4).**
- `brightness` goes from 0 to 4.
- `option` = `direction << 4 | color_type`. Color type: `07` = chosen color (RGB); multicolor ("dazzle") = `08`. ⚠️ The new app sends `06` (`DAZZLE = 6` in the base class), but on the K86 `06` is **solid purple** (tested 11/14): an official app bug.
- **Low-nibble palette (tested 11/14, static mode):** 0 red, 1 yellow, 2 green, 3 teal, 4 light blue, 5 dark blue, 6 purple, 7 = RGB color from bytes 5–7, 8 = multicolor. (The new app's `COMMONCOLOR` gives a different order; the test wins.)
- **Directions** (high nibble of the option), according to the new app for the K86 (✅ wave tested on 11/14: 0 right, 1 left, 2 down, 3 up):
  - Wave (4): 0 = to the right, 1 = to the left, 2 = down, 3 = up;
  - Snake (7): 0 = zigzag, 1 = around ("回形");
  - Kaleidoscope (11): 0 = outward, 1 = inward;
  - LineWave (12): 0 = to the right, 1 = to the left;
  - CircleWave (15): 0 = counterclockwise, 1 = clockwise;
  - Per-key color (13): 0/1/2 = drawing 1/2/3; Music (20/22): 0/1/2 = style (section 6).
- The official app replaces pure white with `FA FF FA`.
- **The firmware lowers gray/white** (tested on 2026-12-03, main light, over the cable): with R = G = B above `B4`, the color is stored as `B4 B4 B4` (`FF FF FF` and `C8 C8 C8` read back as `B4 B4 B4`). Colors with different channels stay as sent (`FF FF 00`, `FF FF 80`, `00 FF FF`, `FF 00 00`). So `B4 B4 B4` is the brightest white of the main light; the app accepts this difference when verifying and shows `B4 B4 B4` as White. Side light and drawings: not tested, the app uses the same rule.
- **RGB goes raw to the LED, with no gamma** (checked on 2026-12-03): the on-screen red `EF 44 44` lit up pinkish in music and in the drawing, and `FF 00 00` looked the same as the factory red (nibble 0). Our app converts the screen color with gamma 2.2 before sending (`paraLed` in `app/src/lib/luz.js`). The exact RGB of the other factory colors has not been measured yet.
- The K86 has no "off" mode; to turn it off, use brightness 0 or `ledOff` (section 7).

| Mode | Name (old app / new app) |
|---|---|
| 1 | Static |
| 2 | Breathing |
| 3 | Neon |
| 4 | Wave |
| 5 | Ripple: reactive, each key press sends out a wave ✅ |
| 6 | Raindrop / Starlight |
| 7 | Snake / Stream |
| 8 | PressAction / Shadow |
| 9 | Converage |
| 10 | SineWave: waves that move on their own, does not react to keys ✅ |
| 11 | Kaleidoscope |
| 12 | LineWave |
| 13 | **Per-key color** (drawing 1/2/3, see section 8) |
| 14 | Laser |
| 15 | CircleWave |
| 16 | Dazzing |
| 17 | RainDown |
| 18 | Meteor |
| 19 | PressActionOff |
| 20 / 22 | **Music** (see section 6) |
| 21 | **Screen color** (see section 6) |
| 23 | Train 📄 (not enabled for the K86) |
| 24 | FireWorks 📄 (not enabled for the K86) |
| 66 | **Per-key animated light** (see section 9) |

The user's state is `87 01 04 04 07 B4 B4 B4` (static white, brightness 4). The factory state, after a reset, is `87 04 02 04 08 FF FF FF` (multicolor wave).

---

## 5. Side light ✅

**Write:** `[8, mode, speed, brightness, option, R, G, B, ck BIT8]`
**Read:** `[136]`

- **Speed is direct**, unlike the main light: 4 is the fastest.
- Brightness: 0 turns the side light off; 1 to 4 look almost the same.
- Option: `07` = chosen color, `08` = multicolor. Through Fn + V, colors 00, 01, 02... also show up (solid palette colors).

| Mode | Effect |
|---|---|
| 0 | turns off only the side light |
| 1 | static (option 07 = one color, 08 = several still colors) |
| 2 | breathing (with speed 0 it stays lit ~4 s; with 4, ~2 s) |
| 3 | neon (the whole strip in one color, cycling through the rainbow) |
| 4 | wave (high nibble of the option: 0 = back to front, 1/2/3 = front to back) |
| 5 | snake (option 07 = back to front; option 17 turns the side light off) |
| 20 / 22 | music: on the K86 the side light **turns off** and does not follow the bars (cmd 13) ✅ tested 11/14 |
| 21 | screen color: the side light **turns off** and does not follow the live color (cmd 14) ✅ tested 11/14 |

In the new app, the side light in neon mode is written with option `08`.

Solid option palette (the app's `COMMONCOLOR`): 0 red, 1 orange, 2 yellow, 3 green, 4 cyan, 5 blue, 6 magenta.

---

## 6. Reactive light (live, no memory write) ✅

These two channels can be updated nonstop, because they do not write to flash.

### Screen color (whole keyboard in one color)
1. Main light in mode 21: `[7, 21, 4, 4, 7, ...]`.
2. Send `[14, R, G, B, A, ...]` (BIT7) every ~40 ms (25 Hz). The color change is smooth.
3. If sending stops, the keyboard keeps the last color.

### Music (32 bars)
1. Main light in mode 20 or 22. Option = `style << 4 | 4` for the chosen color, or `style << 4 | 0` for multicolor. Styles:
   - 0 = upright: 32 columns from left to right, height = number of lit rows;
   - 1 = separate: a geometric shape moving down;
   - 2 = crossed: only works on the left side of the keyboard.
2. Send `[13, 0, 0, 0, 0, 0, 0, 0xF2, 32 bars from 0 to 6]` every ~40 ms.
3. All bars at 0 turn the keyboard off.

**The keyboard does not listen to audio by itself.** The PC has to capture the sound and send the bars. The official app does it like this: Windows sound capture, 2048-point FFT, bands 27 to 58, normalized to 0–6. This has not been tested with real audio yet; only with synthetic bars.

The official app blocks the reactive light when options byte 4 (power saving) is 1.

---

## 7. Options ✅

**Write:** `[6, 0, byte2, byte3, byte4, ...]` (read, change and write back)
**Read:** `[134]` → `86 00 byte2 byte3 byte4`

| Bit (byte 2) | Function | Result on the K86 |
|---|---|---|
| 0 | Win key lock (also Fn + left Win) | ✅ works |
| 1 | "Mac" (in the app's read: `system = bit1 ? mac : win`) | no visible effect on Windows. It is on in the user's keyboard; factory value is 0 |
| 2 | ? (the **old** app writes "system" to this bit, `system << 2`, but reads bit 1; on the K86 the new app does not write the options) | no effect |
| 3 | WASD ↔ arrows | ✅ (WASD become arrows; the arrows stay arrows) |
| 4 | **ledOff** (turns off all lights) | ✅ |
| 5 | side light off (according to sharkfin) | no effect on the K86 |
| 6 | keyboard mode | no effect |
| 7 | keyboard lock | no effect |

- **Byte 3:** bit 0 = Fn matrix (used by the app). The code `0A 0D` changes bit 1. Tested on 11/13 with the bit on: it does **not** change the rotary knob (still volume), it is **not** Fn lock (F11/F12 stay F11/F12), it does **not** enable the Mac Fn layer (Fn+F6 stays Print Screen) and the screen still shows "WIN". Effect still unknown; in the app, names tied to code `[10,13]`: "fn锁屏" (Fn screen lock) and "音量<->键盘亮度2" (volume ↔ keyboard brightness 2).
- **Byte 4:** power saving.
- ⚠️ **Fn + ]** toggles `ledOff` (bit 4) and power saving (byte 4) together: (0,0) ↔ (1,1). This was the original cause of the "lights that would not turn on". When turning them back on from the PC, change both; if you change only one, the next Fn + ] seems to do nothing.
- ⚠️ **Writing ledOff via cmd 6 does not turn the lights off or on right away** (tested on 2026-12-03, over the cable): the keyboard blinks, the read shows the written bit, but the lights stay as they were. The firmware only applies ledOff when the light is rewritten: cmd 7 (same values) turns the keys off/on and cmd 8 (same values) the sides. To turn off or back on from the PC: cmd 6 and then rewrite 7 and 8 with the values read from 135 and 136. The three can go back to back, 50 ms apart, without waiting for the flash: turns everything off and on in ~0.1 s, almost like Fn + ] (tested both ways). There is no PC command that triggers `0A 0C` directly; it only exists as a key code.
- ⚠️ **Every cmd 6 write blinks the keyboard** (tested on 2026-12-08, Win lock on and off, over the cable): the lights blink once per write. Sending cmd 7 and 8 right after (same values) does **not** hide the blink. ledOff does not seem to blink only because the lights go out (or come back) at the same time. No way around it is known; Fn + Win does it without blinking because it does not go through the PC.
- ⚠️ **Don't run scripts while the app is open without checking byte 0 of each read.** On 2026-12-08 a write built from an unchecked read of 134 left power saving at 7 (probably the read got the reply to another query from the app). Fixed by writing `86 00 02 00 00` back.
- User's state: `86 00 02 00 00`.

---

## 8. Per-key color (drawings) ✅

- **Show:** main light in mode 13, with option `00`, `10` or `20` for drawing 1, 2 or 3. The app sends the color `00 C8 C8`.
- **One key:** `[20, drawing, index, 0, 0, 0, 0, ck, R, G, B]` (BIT7, ~0.3 s between writes).
- **Full drawing:** 7 packets `[12, 0, 0x80, 0x01, page 0..6, 0, 0, ck] + 56 bytes`, 384 bytes total = 128 keys × RGB. Writes to the drawing currently shown.
- **Read:** `[140, 0, page 0..7]`, 3 bytes per key. Always returns the drawing currently shown.
- **Indexes:** the same as the key map, column by column (6 keys per column, left to right, top to bottom).
- ⚠️ **Writes to flash.** Each update blinks the whole keyboard and keeps it busy for ~1.5 s.
  - One update every 2 s works, with a blink.
  - Every 1 s, the keyboard stays almost always dark and drops keys.
  - sharkfin recommends at most 2 every 10 s, with 100 ms between pages.
  - **Not suitable for live animation.** For that, use section 6 or section 9.
- A factory reset erases the drawings.

---

## 9. Per-key animated light (mode 66) ✅

Each key with its own color in each frame, running in a loop. Works on the K86, but the official app does not offer this option for it.

1. Main light in mode 66: `[7, 66, 4, 4, 0, 0, 0, 0]`.
2. Start command: `[24]` (BIT7). Wait 0.5 s.
3. For each frame, 7 packets: `[25, page 0..6, frame, total_frames, delay_in_hundredths, 0, 0, ck BIT7] + 56 bytes`. The 384 bytes are 128 keys × RGB.

Tested with 4 frames (red, green, blue, white) at 50 hundredths: they looped in the right order. Script: `scripts/luzgif.py`.

- **Frames are kept when switching modes** (tested on 2026-12-04, over the cable): with a 5-frame animation sent by the app, switching to drawing 1 (mode 13) and then sending only `[7, 66, 4, 4, 0, 0, 0, 0]`, without `[24]` or `[25]`, brought the same animation back. That is why the app only resends the frames when saving in the editor. They also survive **unplugging the cable and switching to wireless** (tested on 2026-12-04: the animation kept playing). And they survive **turning the keyboard off with the switch and on again** (tested on 2026-12-04): the frames stay in flash.
- While the frames are being sent, the keyboard does not respond (a few seconds for 5 frames); the app shows progress frame by frame.

---

## 10. Key map, Fn layer and rotary knob ✅

### Normal map
- 128 keys × 4 bytes = 512 bytes. A full write sends only 504 (126 keys); the last 8 bytes are zero.
- **Read:** `[137, profile, page 0..7]` → 8 × 64 bytes.
- **One key:** `[19, profile, index, 0, 0, 0, 0, ck, 4-byte code in bytes 8..11]`. **Wait ~0.5 s between writes**; with 50 ms, the first ones get lost.
- **Full map:** `[9, profile, 0xF8, 0x01, page 0..8, 0, 0, ck] + 56 bytes` (0x01F8 = 504 bytes). ~30 ms between pages and 1 s at the end. Takes about 1.3 s, versus more than 1 minute key by key.
- Factory backup: `backups/keymap/matriz_137.bin`.

### Fn layer
- **Read:** `[144, 0, page 0..7]` → 512 bytes. Layers 0 and 1 are identical.
- **Write:** `[16, 0, 0xF8, 0x01, page 0..8, 0, 0, ck] + 56 bytes`, in the same format as the full map. ✅ Tested: Fn + Esc became "x" and everything else stayed the same.
- ❌ cmd 21 (one Fn key at a time, used by the official app) is ignored on the K86.
- Factory backup: `backups/keymap/fn_144_idx0.bin`.

### Rotary knob
| Index | Action | Factory code |
|---|---|---|
| 96 | turn left | `03 00 EA 00` (volume −) |
| 97 | turn right | `03 00 E9 00` (volume +) |
| 78 | press | `03 00 E2 00` (mute) |
| Fn + press | screen menu | `13 03 00 00` |

There is no Fn + turn.

### Key codes (4 bytes)
| Code | Function | Status |
|---|---|---|
| `00 mod k1 k2` | regular key or combination (mod = Ctrl/Shift/Alt/Win bits; k = HID). F13/F14 reach the PC | ✅ |
| `03 00 lo hi` | media/consumer (E9 vol+, EA vol−, E2 mute, 70/6F PC screen brightness) | ✅ |
| `01 00 F5 01` / `01 00 F5 FF` | mouse scroll up/down | ✅ |
| `01 00 F0/F1/F2/F3/F4 00` | left / right / middle / back / forward click | ✅ F1 (right) tested 11/14 |
| `01 00 F6 FB` / `01 00 F6 05` | **move the cursor** on the X axis (`XUP`/`XDOWN`; not horizontal scroll) | ✅ 11/14 |
| `01 00 F7 FB` / `01 00 F7 05` | move the cursor on the Y axis (`YUP`/`YDOWN`) | ✅ 11/14 |
| `01 00 F5..F8 00` | wheel buttons (WheelLeft F5, WheelRight F6, WheelForward F7, WheelBack F8), from the mouse table | 📄 |
| `14 00 00/01/02/04 00` (hex `14`) | DPI (mice); meaningless on the K86 | 📄 |
| `09 mode no 00` | macro (section 11) | ✅ |
| `06 80 00 n` | sends the event `05 80 00 n` to the PC (n = 0–3; tested). In the app: n = 0 is "toggle microphone", n = 1–3 are "open program 1–3". The PC decides what to do | ✅ |
| `02 00 81/82/83 00` | system: power off / sleep / wake the PC (HID System Control) | 📄 81/82 not tested (they power off/suspend the PC); 83 (wake) accepted, no visible effect with the PC on (11/14) |
| `03 00 92 01` ✅ opened the calculator (11/14); `03 00 B7 00`, `03 00 83 01`, `03 00 8A 01`, `03 00 94 01`, `03 00 21/23/24/27 02` | stop, player, calculator, e-mail, my computer, search / home page / back / refresh | 📄 |
| `12 00 00 00` (hex `12`) | "open website": on the K86 **nothing**, not even an event to the PC (11/14). The app has to open the site by itself | ❌ |
| `0A 18 00 00` | "AI" / countdown: on the K86 **nothing**, no event (11/14) | ❌ |
| `16 ...` (hex `16`) | "压枪" (weapon recoil control, games) | 📄 |
| `13 03 00 00` | screen menu | ✅ |
| `0A 03` | Win lock | ✅ |
| `0A 0C` | power saving + ledOff (Fn + ]) | ✅ |
| `0A 02` | **Fn + Esc held ~3–5 s = factory reset** (lights go off and come back as a rainbow; event `05 0D`; changes light, side light and debounce, like cmd 2) **and erases the Bluetooth pairings**: channel 1 went back to pairing mode with a **new address** (`XX:XX:XX:EE:96:95`; before `…95:95`, and before that `…94:95`: the second-to-last byte goes up with each reset). The PC and the laptop need to remove the keyboard and pair again. Short tap: nothing | ✅ |
| `0A 08` | Fn + Backspace: nothing, neither with a short tap nor held ~5 s (no event, nothing changed) | ✅ no effect |
| `0A 0D` | makes the keyboard blink and changes bit 1 of options byte 3. In the app: "fn锁屏" and "音量<->键盘亮度2" | no visible effect |
| `0A 0E`, `0A 0F` | nothing. In the app: "音量<->键盘亮度3" / "音量<->键盘亮度" (rotary knob volume ↔ brightness, on other models) | no effect |
| `0A 11` | Caps Lock LED (sharkfin) | 📄 |
| `0A 01 00/01` | Fn key | 📄 |
| `0D 01` | changes the main light effect | ✅ |
| `0D 02 01/02` | brightness + / − | ✅ |
| `0D 03 01/02` | main light speed (01 slower, 02 faster) | ✅ |
| `0D 05 01` | main light color | ✅ |
| `0D 08 00` | side light mode | ✅ |
| `0D 08 01` | side light speed | ✅ |
| `0D 08 02` | side light brightness | ✅ |
| `0D 08 03` | side light color | ✅ |
| `0E 00 channel 00` (hex `0E` = decimal 14) | wireless channel switch (Fn + 1–4): channel 00/01/02 = Bluetooth 1/2/3, 05 = probably 2.4G. Does nothing on the cable; on Bluetooth it switches the channel (§16) | ✅ |
| `08 00 00/01/02/03 00`, `08 00 04 n` | profile: current / + / − / cycle / go to profile n. `08 00 01 00` ✅ (11/14): the keyboard blinks, goes to the next profile and sends the event `05 01 nn 00`. ⚠️ The map changes along with it: keys written only in profile 0 go back to normal in profile 1 | ✅ |
| `0B 00 00 00` | "fire" (repeated firing) | 📄 |
| `12 00 E3 2C` | Siri | 📄 |
| `15 ...` (hex `15` = decimal 21) | game controller | 📄 |

### Factory Fn layer
| Fn + | Code | Function |
|---|---|---|
| Esc | `0A 02` | held = factory reset |
| F1 / F2 | `03 00 70` / `03 00 6F` | PC screen brightness |
| F3 / F4 / F5 | `00 00 E3 07` / `00 00 E3 2B` / `00 00 E3 37` | Win+D / Win+Tab / Win+. (E3 = Win as a key) |
| F6 | `00 00 46 00` | Print Screen |
| F7–F12 | `03 00 B6/CD/B5/E2/EA/E9` | previous, play/pause, next, mute, vol−, vol+ |
| 1 / 2 / 3 / 4 | `0E 00 00/01/02/05` | wireless channel (nothing on the cable) |
| Z / X / C / V | `0D 08 01/02/00/03` | side light speed / brightness / mode / color |
| Left Win | `0A 03` | Win lock |
| ] | `0A 0C` | power saving + ledOff |
| \ | `0D 01` | changes the effect |
| Enter | `0D 05 01` | main light color |
| ↑ / ↓ | `0D 02 01/02` | brightness |
| ← / → | `0D 03 01/02` | speed |
| Backspace | `0A 08` | nothing (not even held) |
| knob press | `13 03` | screen menu |

---

## 11. Macros ✅

- **50 slots** (0 to 49; 0, 19 and 49 were tested). Each macro holds up to 256 bytes.
- **Write:** `[22, no, page, 56, 1 on the last page / 0 on the others, 0, 0, ck BIT7] + 56 bytes`. Wait ~0.5 s at the end. (Sending the real size in byte 3 also worked.)
- **Read:** `[139, no, page 0..3]` (BIT7) → 4 × 64 = 256 raw bytes.
- **Format:**
  - `u16 LE` with the repeat count;
  - then the events `[hid, flag]`, where `flag = (1 for press, 0 for release) << 7 | delay`. A delay of 1 to 127 ms goes in the flag itself;
  - if the delay is 0 or greater than 127, the flag goes with no delay and the delay follows as `u16 LE` (the event takes 4 bytes);
  - the end is marked by 4 zero bytes.
- Modifiers: HID E0–E7 (Shift = E1, tested).
- **Mouse clicks inside the macro** ✅ (11/14, right click): the same `[code, flag]` format as keys, with code 240 = left, 241 = right, 242 = middle, 243 = back, 244 = forward. Codes 4–239 are HID keys.
- **Mouse movement inside the macro** ✅ (11/14: 100 px right and 100 down, then right click; macro `01 00 f9 14 64 00 f9 14 00 64 f1 94 f1 14` on F12): `[249, delay_or_0, dx, dy]` (signed dx and dy, −128 to 127); if the delay is greater than 127, byte 1 is 0 and the delay follows as `u16 LE` (6 bytes total). Note: the app writes the delay directly, but when reading it does `delay = byte1 >> 1` (an inconsistency in the app itself).
- In the app, the limit is 256 bytes per macro, counting 2 bytes per key/click, +1 per movement and +1 or +3 per delay.
- **Delete:** write 2 zero bytes.
- **Bind to a key:** code `09 mode no 00`:

| Mode | Behavior |
|---|---|
| 0 | repeats N times (N = repeat count stored in the macro) |
| 1 | toggle: one press starts repeating, another press stops |
| 2 | repeats while the key is held |

Script: `scripts/macro.py` (`codificar` = encode, `decodificar` = decode, `gravar` = write, `ler` = read).

---

## 12. 240×135 screen ✅

### Sending an image
1. **Announcement** `[165, frame_or_slot, total, delay_ms, size0, size1, 0, ck, left, top, right, bottom, left>>8, top>>8, right>>8, bottom>>8, size2, size3]`:
   - the size is a u32 LE (bytes 4, 5, 16, 17);
   - the rectangle goes in bytes 8..15;
   - wait for the reply `a5 01`. Send it once, wait ~10 ms + 1 ms per frame, and read every 50 ms. If 0 comes back, resend every 50–100 ms.
2. **Data:** `[37, frame, total, delay, index_lo, index_hi, chunk_size, ck] + 56 bytes`.
   - Pixels in big-endian RGB565, **column by column**, only for the rectangle with content; the rest of the screen stays black.
3. There is no command to read the image back, and the keyboard does not report whether the image arrived complete.

### Pages
- **Still images:** slots 0, 2, 3 and 4 (announcement with byte 1 = slot and total = 1). Slot 1 seemed ignored in the 11/12 test (the day of the stress incident), but it **works** ✅ (11/14: image "ESPACO 1" displayed). The new app offers layers "1"–"5" = slots 0–4 (`layer = value − 1`).
- Observed on 11/14: after writing the still image to slot 1, the screen went back to the GIF before the next wipe, with no identified cause. **Not reproduced:** a second image in slot 1 stayed on screen for more than 3 min; rewriting the main light did not remove it; the wipe (172) shows the **clock** page (status), not the GIF, until something is resent.
- Next comes the **GIF** page (only one), with up to 122 frames and a delay of up to 255 ms.
- **Real time per frame = delay + ~70 ms** (measured on 2026-12-03 with the Duck, 104 full-screen frames, through our own app): delay 20 → ~9.5 s per loop (~91 ms per frame); delay 100 → ~17.5 s per loop (~168 ms per frame). The delay is in ms, but the keyboard spends ~70 ms reading and drawing each full-screen frame. In practice, the maximum is ~12 fps at full screen. With a smaller area (only the rectangle with content is sent), the extra time should drop, but this was **not measured**; the app assumes it is proportional to the area.
- Last, the **status** page: date, day, battery, Win/Mac and connection icon. Not customizable.
- The **main page** is the last one written. The keyboard menu (Fn + knob press, turn to navigate) only navigates and goes back to the main page afterwards.
- Keyboard settings menu: Connect Mode, Lighting Effect, Sidelight Effect, Light intensity, Light speed, Light color.

### Other screen commands
- **Clock:** `[40, 0, 0, 0, 0, 0, 0, ck, year_hi, year_lo, month, day, hour, min, sec]`. The keyboard keeps time by itself afterwards.
- **Language:** `[39]` toggles the language on each send; the value sent does not matter. The menu only updates when reopened.
- **Erasing a single slot: not possible** (tested on 2026-12-03 on Image 5, slot 4). An announcement with 0 frames (`a5 04 00 …`, size 0) and one with 1 frame of size 0 (`a5 04 01 …`) are neither confirmed nor rejected (the read returns the announcement itself). The screen turns blue (waiting for data), gives up and goes back to the previous image; in the 2nd test, pressing a key showed the Attack Shark logo before going back. Nothing was erased. To empty a slot, the only way is a full wipe (172) followed by resending the others.
- **Wipe:** `[172]` erases all pages. Replies `AC AA AA 55 55` and, ~15 s later, sends the event `05 2C 00 00`.

### Send pacing (measured)
| Method | Time |
|---|---|
| Official app | ~12.5 s per frame (104-frame GIF ≈ 20–23 min) |
| Direct over USB, **0.32 ms per packet + 0.3 s between frames + ≥0.5 s before each announcement** | 104-frame GIF in ~92 s ✅ **safe default** |
| 0.27 ms per packet | 65–85 s, but once came out with a white stripe in one frame. This is the limit |
| 0.21 ms per packet | drops packets; the screen gets stuck at "loading X%" |

- Before writing each frame, the keyboard **erases that frame's 64 KB area** (~0.2–0.3 s). Packets arriving in the meantime are discarded. That is why the pause between frames is needed: 0.1 and 0.2 s fail, 0.3 s works.
- If a frame is lost, the following ones land on the same area (dark or mixed image).
- Announcing a new image right after the previous one finishes causes a **~34 s lockup** (announcements rejected). Wait **≥0.5 s** before each announcement.
- Back-to-back full-screen sends, on average: 0.06 images per second. **Not suitable for video or a dashboard updated every second**, and it wears the flash.

---

## 13. Settings

| Setting | Write | Read | Notes |
|---|---|---|---|
| Profile | `[5, n]` | `[133]` → byte 1 | ✅ switching blinks the keyboard. Light, side light and options are global |
| Debounce | `[17, 0, value]` | `[145]` → byte 2 | ✅ probable maximum 10; factory 3 (another K86: 5); user: 1 |
| Sleep | `[18, 0, 0, 0, 0, 0, 0, ck, BT_lo, BT_hi, 24_lo, 24_hi, deepBT_lo, deepBT_hi, deep24_lo, deep24_hi]` (seconds) | `[146]` → the same 4 × u16 LE in **bytes 1..8** | stores, but **has no effect on the cable**. On Bluetooth: 1st = light sleep (lights go off, still responds), 3rd = deep sleep (disconnects). See §16. App limits for the K86: light sleep 60–3600 s, deep sleep 600–3600 s (the keyboard accepted 10 s in the tests). App default if the read fails: 120/120/1680/1680. User: 180/180/1620/1620 |
| Auto-OS | `[23, 0/1]` | `[151]` → byte 1 | ✅ accepted; effect only on a Mac |
| Polling rate | `[4, profile, 1/2/4/8]` (1000/500/250/125 Hz) | `[132]` → byte 2 | ❌ **changes nothing** |

### Polling rate over 2.4G (tested 11/13)
- The value is stored through the receiver (`84 00 08` read back), but **also has no effect**: at 1000 Hz and at 125 Hz the histogram is the same.
- Over 2.4G, keys arrive in **~6.7 ms steps** (peaks at 0, 6–7, 13, 20, 27, 34 ms), i.e. ~150 reports/s, fixed by the radio. On the cable the intervals are continuous (no steps). Captures: `captures/polling_rate/t24g_1000.txt`, `t24g_125.txt`.
- For the app: do not offer a polling rate setting on the K86; over 2.4G the extra latency is up to ~7 ms.

### Why the polling rate does not work
- Measurement: at 1000 Hz, at 125 Hz and at 125 Hz after reconnecting, the intervals between keys had the same distribution (~1,400 events each).
- USB descriptors: `bInterval = 1` (1 ms) on all three endpoints, unchanged by the setting.
- New app: `setReportRate = async t => !1` (empty) in the K86 class.
- Old app: the rate screen only appears for mice.
- sharkfin: in the yc500 family, the rate is "absent".
- Unconfirmed hint: the keyboard scans the keys every ~2 ms (about 500 Hz in practice).

---

## 14. Keyboard events to the PC ✅

- **Channel:** HID collection `vid_3151&pid_4015&mi_01&col05` (usage page FFFF, usage 1). 4-byte input report with report ID 5.
- Open with `GENERIC_READ` and read with a blocking `ReadFile`, in a thread. Coexists with the official app.
- Script: `scripts/eventos.py`.

| Event | Meaning |
|---|---|
| `05 03 01 09` / `05 03 00 09` | power saving and ledOff on / off (Fn + ]) |
| `05 03 xx 01` | options byte 2 changed; xx = new value (e.g. Fn + Win: 03 lock, 02 unlock) |
| `05 04 mm 00` | main light effect changed; mm = new mode (Fn + \) |
| `05 05 vv 00` | main light speed changed; vv = raw speed (Fn + ←/→) |
| `05 06 bb 00` | main light brightness changed; bb = 0–4 (Fn + ↑/↓) |
| `05 07 oo 00` | **color** changed, of the main light (Fn + Enter) or the side light (Fn + V). The event does not say which: reread 135 and 136 |
| `05 08 mm 00` | side light mode (Fn + C) |
| `05 09 vv 00` | side light speed (Fn + X), cycle 0–3 |
| `05 0A bb 00` | side light brightness (Fn + Z), cycle 0–4 |
| `05 0F 01 00` … `05 0F 00 00` | **start and end of a flash write** (~0.2 s; ~1 s when the PC writes the light; ~2.6 s on reset). Use it to know when it is safe to send the next command |
| `05 2C 00 00` | screen wipe finished |
| `05 80 00 n` | "open program" key n pressed |
| `05 01 nn 00` | profile changed from the keyboard (nn = new profile) ✅ 11/14 with key `08 00 01 00`; changing it from the PC does not send this event |
| `05 0D 00 00` | reset done **from the keyboard** (Fn + Esc held) ✅; a reset from the PC (cmd 2) does not send this event |
| `05 13 00 00` | sleep 📄 (does not happen on the cable, and was not seen on Bluetooth or 2.4G) |
| `05 03 xx 08` / `05 03 xx 00` / `05 03 xx 02` / `05 03 xx 04` | in the app: Fn layer change / Win ↔ Mac / other option events 📄 (only `xx 01` and `xx 09` were seen) |

---

## 15. Factory reset (cmd 2) ✅

- Only sends a ~2.6 s `0F` pair; no event of its own.
- **Changes:** the main light (`87 04 02 04 08 FF FF FF`), the debounce (3) and **erases the per-key color drawings**.
- **Does not change:** key map, Fn layer, macros, side light, options, sleep, polling rate, profile, Auto-OS and the screen.
- **Over 2.4G (tested 11/13):** the reset **goes through the receiver** (contrary to sharkfin) and also changed the **side light** (`88 04 03 04 08 FF FF FF`), in addition to the main light, debounce and drawings. Restored with `scripts/retrato_sem_fio.py` (snapshot before) + `scripts/restaurar_sem_fio.py`; the final comparison only differed in the side light, fixed right after.
- **Clock (cmd 40) and per-key animated light (mode 66 + cmds 24/25) also work over 2.4G** (2 frames sent in 2.9 s).

---

## 16. Wireless (2.4G and Bluetooth), tested on 2026-11-13

### Switch on the back of the keyboard: **2.4G | USB | Bluetooth** (left to right)
- **USB:** only works with the cable plugged in. Without the cable, the keyboard does nothing.
- **2.4G and Bluetooth:** the cable, if plugged in, **only charges**. The keyboard does not show up as USB.

### How to detect the mode (`scripts/sem_fio.py` → `modo()`, `scripts/monitor_conexao.py`)
| Mode | Signal on Windows | Time to appear |
|---|---|---|
| Cable | device `3151:4015` present (collections mi_00, mi_01 col01–05, mi_02) | immediate |
| 2.4G | receiver `3151:4011` present **and** `F7` byte 3 = 0 (keyboard online) | ~1 s |
| Bluetooth | BLE device `vid&023151_pid&4013` present (6 HID collections) | ~1 s |
| Receiver present, keyboard offline, nothing else | keyboard asleep (2.4G sleep: 180 s), turned off or switch on USB without the cable | — |

Devices appear and disappear in the Windows HID list. Reread the list on every query: `hidlist.caminhos()` was fixed so it does not keep a stale list.

### 2.4G receiver (`3151:4011`)
- Has the same collections as the keyboard on the cable: commands on `mi_02` (65-byte Feature), events on `mi_01&col05`.
- **The receiver's own commands** (BIT7; the replies do not echo the command):
  - `F7` = status: `[reply_ready, battery %, mouse battery, keyboard_offline (0 = online), mouse_offline, accepts_command (1), target, ...]`;
  - `F6 10` = send the next packet to the keyboard;
  - `FC` = release the keyboard's reply for reading;
  - `FB` = link state.
- **Forwarding to the keyboard (tested ✅):**
  1. wait for `F7` with byte 5 = 1;
  2. send `F6 10`;
  3. send the normal command;
  4. wait for `F7` with byte 0 = 1;
  5. send `FC`;
  6. read the reply. Check that byte 0 of the reply is the command itself; otherwise, repeat.

  About **370 ms per read**. Read this way: version, ID, light, side light, profile, sleep and screen.
- **Sleep through the receiver (tested ✅):** the sleep write **goes through** the receiver, contrary to what sharkfin says. The 2nd value = 2.4G light sleep (lights go off; still online in F7 and responds), the 4th = 2.4G deep sleep (F7 reports the keyboard offline; forwarded reads come back zeroed). A key press wakes it. Fn + 1–4 do nothing on 2.4G (short tap).
- According to sharkfin, these **do not go through the receiver**: screen images (confirmed), reset and sleep write (sleep and reset do go through; images do not). The official app disables image sending in wireless mode.
- **Battery:** byte 1 of `F7`. The first read after reconnecting is 0, and the following ones fluctuate (89–100%). Ignore the 0 and average.
- With the keyboard offline, forwarding gets no reply.
- **Writing through the receiver (tested ✅):** same as forwarding, but without steps 4–6. Use the command's own checksum: cmd 8 (side light) and cmd 7 (main light) use BIT8. The write shows on the keyboard immediately, and a reread confirms it. Tested with a red side light and with both lights going back to white.
- **Also tested through the receiver ✅:** macro (write, read and bind to F12, which typed "abc"), key map and Fn layer (Fn + Esc became "x"). Everything was restored afterwards. `sem_fio.Receptor()` has the same `set`/`get` interface as `hid.Hid`, so `macro.py`, `teclas.py`, `fnlayer.py` etc. work unchanged. Right after a write, the first reread may be stale: wait for the flash write to finish (event `0F 00`, ~1–2 s).
- **Screen through the receiver ❌:** the `165` announcement is not confirmed (zeroed reply). Sending blind, each `37` packet takes ~108 ms (97 packets = 10.5 s), and the screen **gets stuck at "100%"** without showing the image (test with a small still image in slot 2). It only unlocks with a wipe and a resend over the cable. **Screen only over the cable (or a still image over Bluetooth).**
- **Events through the receiver (tested ✅):** they arrive on `pid_4011&mi_01&col05`, in the same format as the cable (`05 04 xx` mode, `05 03 xx 09` options, `05 0F 01/00` flash write), but **each event arrives twice**, about 10 ms apart. The app has to discard the copy. Writes made by the PC itself also generate `05 0F`. `scripts/eventos.py` picks the cable or the receiver by itself. Capture: `captures/events/ev9_24g.txt`.
- ⚠️ **Two programs on the receiver at the same time get in each other's way:** with the official app open, `F7` reads picked up replies meant for it. Close the official app and `iot_driver`.

### Bluetooth (`3151:4013`, BLE, name "K86BT 5.0_1")
- 6 HID collections: keyboard, consumer, system, full keyboard, mouse and **vendor col06** (`page FF55`, `usage 0x0202`, **report 6**, 66-byte input and output, no Feature).
- **Battery:** Windows reads it by itself. Property `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` of the device `BTHLE\DEV_...` (84% in the test). `{83DA6326-97A6-4088-9453-A1923F573B29} 15` = connected.
- GATT services: HID `1812`, battery `180F`, device info `180A` and **vendor `FFF0`**.
- **Commands (decoded and tested ✅, `scripts/bt.py`):**
  - **Send:** output report on col06 (`HidD_SetOutputReport`, 66 bytes) = `[06, 55]` + **the same 64-byte message as on the cable**, with the command's own checksum. Works without `iot_driver`.
  - **Reply:** input report `[06, 55]` + the same reply as on the cable, in **20 to 50 ms**, much faster than 2.4G. Read with `ReadFile` in a thread, with separate handles for reading and writing.
  - Tested: reads 128, 134, 135 and 136; side light (cmd 8) and main light (cmd 7) writes, confirmed on the keyboard.
  - **During a flash write** (between the events `0F 01` and `0F 00`, about 1 s), the keyboard does not answer reads. Wait for `0F 00` before reading.
  - Found by using `iot_driver` as an oracle (`scripts/bt_oraculo.py`). `[6] + command` without the `55` comes back with the first byte replaced by `0x88` (invalid header).
  - On open, `iot_driver` reads `8F`, which replies `8f 90 04 00 00 01 00 70` (ID 1168 + `01` = wireless; `70` is the checksum), and `87`.
  - Also tested over Bluetooth ✅: macro (write, read and bind to F12, which typed "abc"), key map (cmd 19 and read 137) and Fn layer (cmd 16 and read 144; Fn + Esc became "x"). Everything was restored afterwards.
  - **Screen over Bluetooth ✅, but blind:** the keyboard accepts the `165` announcement (the screen shows "loading 0%"), but **does not send back the `a5 01` confirmation**, and no reply arrives. Just send the announcement, wait ~0.5 s and send the `37` packets without waiting for anything. Each `HidD_SetOutputReport` takes ~23 ms (max 50), so 97 packets took 3.8 s. A full screen (~1160 packets) should take ~30–40 s, and a large GIF is not practical (prefer the cable). Tested with a small still image in slot 2 ("BT OK" in red), which showed up correctly.
  - **GIF over Bluetooth ⚠️ not recommended:** a GIF of 5 small frames with 10 ms between packets froze Bluetooth for ~32 s at frame 3, and frames 3–5 were lost (the screen showed leftovers of the old GIF). With **a 3 s pause between frames**, all 5 went through without failure (~3.4 s per frame), but the screen got **stuck at "100%"** (probably because of the earlier interrupted attempt). It only unlocked with a wipe (`172`) and a resend over the cable. Since there is no confirmation, a failure midway only shows by looking at the screen. **In the app: GIF only over the cable; over Bluetooth, at most a still image.**
- **Events over Bluetooth (tested ✅):** they arrive on the same col06 as report `[06, 66]` + the same event as on the cable (`03` options, `04` mode, `0F` write...). **Each event arrives twice**, as on 2.4G. Capture: `captures/events/ev10_bt.txt`; listener: `scripts/bt_avisos.py`.
- **The keyboard's own battery: cmd 131 ✅** → `83 %battery usb_mode`. Byte 2 is 1 with the switch on USB and 0 on Bluetooth (with or without the cable). On Bluetooth, the value always matches what Windows shows (60, 99, 82, 28%...). Works over any path (cable, receiver, Bluetooth). The app's UI does not use it, but `iot_driver` has the official name `GET_BATTERY 0x83`. Over the cable (switch on USB) it is always charging, so the value stays frozen as described below: only useful as a rough indication.
  - **While charging, the value stays frozen:** on 2.4G with the cable plugged in (keyboard screen and LED showing charge), 131 and F7 stayed at 20% for 5 min straight (`captures/misc/bateria_24g_carregando.txt`). No byte of 131, 143 or F7 indicated "charging".
  - **When the cable is unplugged, the value jumps to ~100%** and drops ~1% every 9 s at first, more and more slowly (`captures/misc/bateria_24g_sem_cabo.txt`); again no other byte changed. The keyboard screen shows the same value as 5 bars (full when the cable is unplugged, 4 bars right after). **The keyboard does not report "charging" to the PC.** In the app: jump to ~100% = cable unplugged (show "calculating"); value unchanged for minutes = probably charging.
  - Observed on 11/13: when the cable was unplugged the reading went to 99% and dropped steadily to 27% in ~35 min (1% every 10–40 s), with white light at maximum brightness and a GIF on the screen. Plugging and unplugging the cable did not cause a jump. Unknown whether it is real consumption, a weak battery or a voltage-based estimate. Recordings: `captures/misc/bateria_*.txt`, script `scripts/bateria_monitor.py`.
- **ID and mode: cmd 143** → `8f 90 04 00 00 MM` (1168 = K86); `MM` = 1 wireless (Bluetooth and 2.4G), 0 on the cable. This is what the official app reads on connect (`getCommonDeviceId`).
- **Sleep on Bluetooth (tested ✅, `scripts/sono_*.py`, `acordar.py`):** `[18 ...] + 4 × u16 LE` in seconds = `[BT light sleep, 2.4G light sleep, BT deep sleep, 2.4G deep sleep]`. Writes over Bluetooth and applies immediately, even while charging.
  - **Light sleep:** the lights go off; the keyboard stays connected and **responds normally** to commands, and commands do **not** turn the lights on. No event is sent on sleep.
  - **PC queries prevent sleep:** reading every 2 s, the lights never went off. The app should not poll the keyboard nonstop; use the events.
  - **Deep sleep:** the keyboard **disconnects from Bluetooth** (the HID collections disappear and Windows marks it disconnected). A key press reconnects in under 1 s, and it responds right away.
  - Once, asleep and still connected, it replied `06 88 <cmd>` (rejected) to every request until someone pressed a key. Treat `88` as "asleep; press a key". Not reproduced on purpose.
- **Fn + 1–4 on Bluetooth (tested ✅):** Fn + 1, 2 and 3 pick the **Bluetooth channel** (device). Each channel advertises its own name, `K86BT 5.0_1`, `_2` and `_3`. A channel not yet paired blinks the number key (2 = blue, 3 = green) while waiting for pairing. When switching channels, the PC loses the keyboard (the collections disappear in ~0.6 s), and when going back to channel 1 it reconnects (~15 s in the tests, including the time to press). **No event** reaches the PC. Fn + 4 did nothing on Bluetooth. Capture: `captures/misc/fn1a4_bt.txt`.
  - For the app: on Bluetooth, "disconnected" can be deep sleep or a channel switch; the commands cannot tell them apart. **The BLE advertisements can** (below).
- **BLE advertisements per channel (active scan, `scripts/ble_scan.py`, capture `captures/misc/ble_scan_canais.txt`):** each channel has **its own address** (the first 3 bytes appear as `XX:XX:XX` in this repository, so as not to expose the device): channel 1 = `XX:XX:XX:EE:95:95` (this PC, at the time; **after the Fn + Esc reset it became `…EE:96:95`**, see §10), channel 2 = `XX:XX:XX:EF:94:95`, channel 3 = `XX:XX:XX:F0:94:95` (4th byte = EE + channel − 1). In pairing mode the keyboard advertises ~1×/s with the name `K86BT 5.0_N`, the HID service `1812` and manufacturer data `0x0006 = 03 00 80` (Microsoft Swift Pair). When going back to channel 1 (already paired), **an advertisement with no name** from channel 1's address appeared right before reconnecting: the channel can be identified by address even without a name. Windows also stores an `XXXXXXEE9495` (probably channel 1's old address).
  - **Channel paired with another device (laptop on channel 2, capture `captures/misc/ble_scan_pareado.txt`): no visible advertisement**, neither with the laptop on (it connected to it) nor with the laptop's Bluetooth off (keyboard searching for ~35 s). The keyboard uses advertisements directed at the paired device, and Windows only passes on the ones directed at itself. That is why the PC sees channel 1's advertisement (this PC) when reconnecting, but not those of the other channels.
- **Channel switch as a key function (tested ✅):** the factory Fn layer has Fn+1 = `0E 00 00 00`, Fn+2 = `0E 00 01 00`, Fn+3 = `0E 00 02 00`, Fn+4 = `0E 00 05 00` (**hex `0E` = decimal 14**; not to be confused with hex `14`, which is mouse DPI). Type `0E` = switch connection; 3rd byte = channel (5 = probably 2.4G, no effect on Bluetooth). Written to a regular key with cmd 19 (Pause = `0E 00 01 00`, Scroll Lock = `0E 00 00 00`), the key alone switches channels: it went to the laptop and came back. **There is no command for the PC to switch the channel**; only the key.
  - **Conclusion:** the scan only identifies the channel when it is **in pairing mode** (no device). When the keyboard goes to an already paired channel, the PC cannot know where it went. In the app: manual labels per channel + this PC's channel by address/name; the scan only serves to warn "keyboard in pairing mode on channel N".
- The new official app lists the Bluetooth K86 (`ch`: pid 16403, `usage_page` 65365, `usage` 514, `ble: true`) and marks the connection as "bt".

### Full family table (new app's base class, `dist/js/438d24dc.js`)
Official names (decimal / hex): 2 SET_RESERT · 5 SET_PROFILE · 6 SET_KBOPTION · 7 SET_LEDPARAM · 8 SET_SLEDPARAM · 9 SET_KEYMATRIX · 11 SET_MACRO (old) · 12 SET_USERPIC · 16 SET_FN · 17 SET_DEBOUNCE · 18 SET_SLEEPTIME · 19 SET_KEYMATRIX_SIMPLE · 21 SET_FN_SIMPLE · 22 SET_MACRO · 23 SET_CMD_AUTOOSEN · 24 SET_USERGIFSTART · 25 SET_USERGIF · 27–30 magnetism (hall-effect keyboards; the K86 has none) · 34 SET_OLEDOPTION · 37 SETTFTLCDDATA · 39 SET_OLEDLUANGAGE · 40 SET_OLEDCLOCK · 41 SET_SCREEN_24BITDATA · **48 SET_OLEDBOOTLOADER** · **49 SET_OLEDBOOTSTART** · **50 SETTFTFLASHDATA** · **64 SET_MLEDBOOTLOADER** · **65 SET_MLEDBOOTSTART** · 101 SET_MULTI_MAGNETISM · 128 GET_REV · 133–137, 139, 140, 144–146, 151 (reads already mapped) · 156–158 magnetism · 165 GETTFTLCDDATA (screen announcement) · 169 GET_SCREEN_24BITDATA · **172 SET_FLASHCHIPERASSE** · 173 GETOLED_VERSION · 174 GETMLED_VERSION · **176 GET_OLEDBOOTLOADER** (the `b0 01` from the scan) · 177 GET_OLEDBOOTCHECKSUM · 178 GETTFTFLASHDATA · 192/193 MLED boot · 229 GET_MULTI_MAGNETISM.

**⚠️ Update commands (NEVER send):**
- **`[127, 55, AA, 55, AA, 0, 0, ck]` = enters the main microcontroller's bootloader** (`boot_usb`): the keyboard reappears as a "YZWBoot" device and waits for firmware (`[186, 192, ...]` start, 64-byte blocks, `[186, 194, ...]` end with checksum).
- `[48, 55, AA, 55, AA]` = screen bootloader; `49` start; 64-byte blocks; `177` checksum.
- `[64, 55, AA, 55, AA]` / `65` / `193` = "MLED" bootloader; `50` / `178` = TFT screen flash; `172` = erases the screen flash.
- The firmware comes from the manufacturer's server (`/get_fw_version` with `dev_id` 1168 and download of the file `firmwareFile.bin`, skipping the first 64 KiB). The app only offers updates over the cable and only if the server version is higher. There is a list of devices in recovery mode (`isBoot`, names "help…"), but **it is unclear whether it covers the K86**: a keyboard stuck in the bootloader may have no recovery.
- `iot_driver` also has **firmware update over Bluetooth** (`upgradeOTAGATT`, service "RY KB OTA"). The app's UI does not use it for the K86. **Do not use.**

### Scan of unknown reads (11/13, over the cable, `scripts/varredura.py`)
- All still-unknown commands 128–255 were tested (91), except `A5`, `AC` and `F0–FF` (other than `FD`). Snapshot before and after: **nothing changed**; no events. Result: `captures/misc/varredura_leituras.txt`.
- **Only 3 replied:**
  - `0x82` and `0x8D`: return the request itself (echo with byte 1 and the checksum), no data; probably just acknowledgements (0x02 = reset, 0x0D = music).
  - `0xB0` (176) = **GET_OLEDBOOTLOADER** (official name): always `b0 01`; the app only uses it during a screen update, to know whether the screen's bootloader is ready.
- The other 88 do not reply. **There is no hidden channel/pairing read.**
- **Real order of the main light speed** (5 > 0 > 4 in speed?): pending, see §4.
- Unknown write commands (0–127) were **not** scanned: an unknown write command could change the flash or enter firmware update mode.

### Windows and Mac Fn layers (read `[144, layer, page]`)
- Layers 0 and 1 are identical (Windows); 2 and 3 are identical (Mac). Differences in the Mac layer: Fn+Win = nothing (no Win lock), Fn+F3 = Ctrl+↑, Fn+F4 = consumer `0x2A0`, Fn+F5 = Ctrl+Cmd+Space, Fn+F6 = Cmd+Shift+3 (on Windows: Win+D, Win+Tab, …, Print Screen).
- The normal map is the same in profiles 0–3 (92 non-empty keys).

### Official command table (found in `iot_driver_v215.exe`)
Manufacturer's internal names: `SET_REV 0x00`, `GET_REV 0x80`, `GET_INFOR 0x8F`, `SET_RESERT 0x02` (reset), `GET_BATTERY 0x83`, `SET/GET_REPORT 0x04/0x84`, `SET/GET_PROFILE 0x05/0x85`, `SET/GET_KBOPTION 0x06/0x86`, `SET/GET_LEDPARAM 0x07/0x87`, `SET/GET_SLEDPARAM 0x08/0x88`, `SET/GET_KEYMATRIX 0x09/0x89`, **`SET/GET_KEYENABLE 0x0A/0x8A`**, `SET/GET_MACRO 0x0B/0x8B`, `SET/GET_USERPIC 0x0C/0x8C`, `SET_AUDIO 0x0D`, `SET_WINDOS 0x0E`.
- **There is no Bluetooth channel/pairing command.** Neither the app nor `iot_driver` has anything like it; the PC cannot know what is paired on channels 2 and 3.

## 17. Things that do not work or do not exist over the cable
- **Battery:** over the cable (switch on USB) cmd 131 replies, but the keyboard is always charging, so the value stays frozen (§16).
- **Sleep** and **wireless channels** (Fn + 1–4): wireless only (see §16).
- **Polling rate.**
- **Fn layer key by key** (cmd 21): use cmd 16.
- **Reading the screen image.**
- Option bits "Mac", 2, 5, 6 and 7.
- Clock, CPU, system and weather screen effects (cmds 34, 42, 43, 171).

## 18. Open questions
- The effect of options byte 3 bit 1 (`0A 0D`) and of `0A 08` (Fn + Backspace): tested on Windows, with no visible effect at all. They may be features of other models.
- On two occasions, the screen's main page switched to the GIF by itself. On 11/14 it happened again after writing a still image, without the app open, but it did not repeat in the next test (>3 min idle, with a light rewrite and with a wipe). Cause unknown; no impact on the app (just resend the desired image).
- The official app sends `FD` on connect (seen in captures from another K86). We do not use it and have not missed it.
- Music mode with real audio.
- Unknown write commands (0–127): deliberately not scanned (risk of erasing the flash or entering the bootloader).
- The original per-key color drawing 3 was lost in the reset (it was probably empty).

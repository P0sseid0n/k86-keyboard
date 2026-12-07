# Features for our own app

Everything the K86 allows over the cable, compared with the official app (Attack Shark Driver V2.1.48 and V3.1.12). The technical details of each item are in `PROTOCOL.md`.

## 1. What the official app does not do on the K86

| Feature | Official app | Our app |
|---|---|---|
| Customize the **Fn layer** (126 Fn + key combinations) | Has the option, but writes with cmd 21, which the K86 ignores | Cmd 16 (tested ✅) |
| **Per-key animated light** (each key with its own color, frame by frame) | Not offered for the K86 | Mode 66 + cmds 24/25 ✅ |
| **Side light** (mode, color, speed, brightness) | Not shown for the K86 | Cmd 8 ✅ |
| **Music with the PC's real audio** | In the test, it did not react to sound | Audio capture + cmd 13 |
| **Follow the Fn shortcuts** | Goes out of date (hence the "lights that did not change") | Real-time events (col05) ✅ |
| **Show and undo the ledOff/power-saving state** | Not shown | Options byte 2 bit 4 + byte 4 |
| **Sending a GIF to the screen** | ~12.5 s per frame (duck: ~20 min) | ~0.9 s per frame (duck: ~1.5 min) |
| **Full backup and restore** | No | Snapshot of the whole keyboard (`estado.py`) |
| **Apply a whole key profile** | Key by key | Cmd 9, 1.3 s |

## 2. The keyboard controlling the PC (the biggest differentiator)

- Any key, any Fn + key or the rotary knob can be given the code `06 80 00 n`. When pressed, the keyboard sends the event `05 80 00 n` to the PC, and the app runs whatever action it wants.
- F13–F24 (`00 00 68..73 00`) can also be used; Windows receives them as regular keys and the app can capture them.
- Ideas:
  - **MultiLink** (the author's multi-link network load balancer): pick the link (Fn + 1/2/3), turn balancing on or off, turn the knob to switch links;
  - switch the audio output, mute the microphone, open projects, run scripts;
  - rotary knob: per-app volume, zoom, scrolling, window switching.

## 3. The keyboard showing the PC's state

| Channel | What it shows | Update rate | Writes to flash? |
|---|---|---|---|
| **Music bars** (mode 20/22 + cmd 13) | 32 columns from 0 to 6, like a chart: traffic per MultiLink link, CPU/GPU, volume | every 40 ms | No ✅ |
| **Screen color** (mode 21 + cmd 14) | whole keyboard in one color: green = all good, yellow = one link down, red = no internet | every 40 ms | No ✅ |
| **Screen** (image) | status page: links, ping, time | every minute, or when something changes | Yes (sparingly) |
| **Per-key drawing** (cmd 12) | keys lit by category | at most every ~5 s | Yes (do not use live) |

## 4. Faster and more reliable
- Talks to USB directly: no Electron, no `iot_driver`, no cloud and no "update driver" cycle.
- Waits for the `0F 00` event (write finished) before the next command, avoiding the 2–3 s lockups.
- Sets the screen clock automatically (cmd 40).
- Gallery of GIFs and images for the screen, with quick switching.
- Macros: 50 slots, 3 modes, visual editor.

## 5. Automation
- **Per-app profiles:** change light, screen and shortcuts when a game or program gets focus. I did not see this in the official app's code.
- Restore the state after a reset or an accidental Fn + ].

## 6. What not to promise
- **Live** per-key light: each change writes to flash and blinks the keyboard.
- **Video** on the screen: each image writes to flash; at most about 1 image per second, and with wear.
- **Polling rate, battery, sleep and wireless channels:** they do not work over the cable.

## 7. Suggested development order
1. **Foundation:** direct USB connection (MI_02), event listener (col05), a command queue that respects `0F`, backup and restore.
2. **Fn layer, rotary knob and PC actions**, with MultiLink integration.
3. **Live status:** bars and screen color with data from MultiLink and the PC.
4. **Screen:** GIF gallery, status page and clock.
5. **Light:** main light, side light, per-key drawings, per-key animated light and music with real audio.
6. **Macros** and **per-app profiles**.

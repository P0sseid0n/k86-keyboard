# Using K86 Studio

K86 Studio is a Windows app for the Attack Shark K86 keyboard. It talks to the keyboard directly over USB HID: no driver, no account, no cloud.

- [Getting connected](#getting-connected)
- [Sections](#sections): Home, Lighting, Screen, Knob, Backup
- [Tray and settings](#tray-and-settings)
- [What is stored where](#what-is-stored-where)
- [Troubleshooting](#troubleshooting)

## Getting connected

Plug the keyboard in with the cable, or use the 2.4G receiver or Bluetooth. The footer of the sidebar shows the connection (Wired, 2.4G, Bluetooth or Disconnected) with the firmware version or the battery level. The small dot next to it blinks whenever data goes to or from the keyboard.

| | Cable | 2.4G receiver | Bluetooth |
|---|---|---|---|
| Lighting, drawings, animation | Yes | Yes | Yes |
| Profiles and options | Yes | Yes | Yes |
| Knob | Yes | Yes | Yes |
| Backup and restore | Yes | Yes | Yes |
| Screen (GIF and images) | Yes | No | No |
| Battery level | Frozen while charging | Yes | Yes |

While the keyboard is disconnected the panels are locked and the drawing is dimmed. The app keeps looking for it in the background.

The official Attack Shark app can stay installed. K86 Studio does not need it, but avoid changing settings in both at the same time: each app only learns about the other's changes from the keyboard's events.

## Sections

### Home

A drawing of your K86 with the current lights, the screen, the knob and the keys you press, live.

- **Profile 1–4** (sidebar): switches the keyboard's profile. Each profile has its own key map; lights and options are shared. The keyboard blinks when the profile changes.
- **Win key lock**, **WASD as arrows**, **All lights off**: the keyboard's own options, the same as the Fn shortcuts. Every options change blinks the lights once; that is the firmware, not the app.
- **Lock keys**: blocks every key on this PC (on any keyboard) until you hold the unlock button with the mouse. Useful for cleaning the keyboard or with a cat around. It does not block Ctrl + Alt + Del, Fn shortcuts the keyboard handles itself, or keys sent to administrator windows.

If the lights were turned off with **Fn + ]** (which also turns on power saving), the sidebar shows *Power saving* and the switch turns both back on.

### Lighting

Two tabs: **Keys** (main light) and **Side strip**.

- **Effect**: the 24 effects of the keyboard, each with a live thumbnail. *Off* sets the brightness to 0.
- **Color**: the 7 factory colors, multicolor, or any color from the picker. Colors you pick can be saved for later (stored on this PC).
- **Speed**, **brightness**, **direction**: shown only when the effect has them.
- **Music**: the keys follow the sound playing on your PC. Pick the output under *Sound*. The keyboard cannot hear sound by itself, so this only works while the app is running. Music and screen color modes turn the side strip off; that is the firmware.
- **Custom lighting**: three per-key color drawings and one per-key animation.
  - The editor has a brush (B), fill (F), color picker (I) and eraser (E), plus arrow keys and Space to paint from the keyboard.
  - Nothing is written until you press **Save to keyboard**: each write blinks the keyboard and wears its flash.
  - The animation can have up to 16 frames with an adjustable time per frame. The keyboard freezes for a moment while frames are sent.
- **Sync side strip** (header): *Off*, *Color*, *Color and effect*, or *Color, effect and speed*. The keys lead and the side strip follows. If a change would break the sync, the app asks first.

### Screen

The 240×135 screen on the keyboard holds one GIF and five still images. **Cable only.**

- **On the keyboard**: what the app last sent to each slot. The keyboard cannot send images back, so slots filled by another app show "?".
- **Gallery**: import GIF, PNG, JPEG, WebP or BMP files. They stay on this PC.
- **Editor**: drag to move, scroll to zoom, *Center* to reset. For GIFs, pick the range of frames to keep and the speed. The speed shown is what the keyboard really plays: the delay plus the time it needs to draw each frame (a smaller area draws faster).
- **Send to**: the GIF slot or a still image slot. A 104-frame full-screen GIF takes about 1.5 minutes; the official app takes about 20. Don't unplug the cable while sending.
- **Clear the keyboard screen**: the keyboard can only erase everything at once. Check what should be sent back afterwards, and the app will wipe and resend those for you.

### Knob

Pick what turning and pressing the knob do, per profile.

- **Works without the app**: Windows volume and mute, play/pause, next track, scroll, zoom, change light effect. These are written into the keyboard's key map.
- **Works only while the app is open**: focused app volume, a chosen app's volume, the volume of several linked outputs at once, mute the focused app, mute the microphone, switch the Windows output between linked outputs.
- **Step**: how much each click of the knob changes the volume (app actions only; for Windows volume, Windows decides the step).
- The mouse wheel over the knob drawing does the same as turning it.

### Backup

- **Back up now** saves lighting, the three color drawings, keys and Fn layer, macros and options (Win lock, WASD, debounce, sleep) to a file on this PC.
- **Restore** lets you pick the parts to bring back. Before restoring, the app saves the current state as *Before restore*, so the restore can be undone.
- **Export** and **Import** move a backup to another PC or keep a copy elsewhere. Backups are JSON files; the app checks their sizes before sending anything to the keyboard.
- Screen images are not included: the keyboard cannot send them back.
- If you reset the keyboard (Fn + Esc held for 3–5 seconds), the app notices and offers to restore your last backup.

## Tray and settings

The app lives in the Windows tray. Click the icon for a small panel with the connection, the profile switch, *Open K86* and *Close app*. The gear button in the window opens **Settings**:

- **Background opacity**: how much of the desktop shows through the window.
- **Close to tray**: closing the window keeps the app running, so the knob's app actions and music mode keep working.
- **Start with Windows**: opens in the tray when you sign in. Windows' *Settings › Apps › Startup* shows the same switch.
- **Check for updates**: once per launch the app asks GitHub for the latest release and shows a link in the sidebar when there is a new one. Nothing else is sent. Turn it off and the app never connects to the internet.

## What is stored where

| Where | What |
|---|---|
| The keyboard | Lights, options, profiles, key map and Fn layer (including the knob's codes), macros, color drawings, screen images, animation frames |
| `%APPDATA%\io.github.p0sseid0n.k86studio\` | `app.json` (tray setting), `knob.json` (knob app actions), `musica.json` (music output), `animacao.json` (your animation), `backups\`, `tela\` (screen gallery) |
| `%LOCALAPPDATA%\io.github.p0sseid0n.k86studio\` | The window's settings: background opacity, saved colors, sync level, drawing thumbnails |

Uninstalling the app keeps these folders; delete them by hand to remove everything. Versions before 1.0 used the folder name `br.local.k86`; 1.0 copies it on the first launch.

## Troubleshooting

**Windows says it "protected your PC".** The installer is not code-signed, so SmartScreen does not know it yet. Click *More info → Run anyway*. To make sure the file is the one built on GitHub, compare its hash with `SHA256SUMS.txt` from the same release:

```powershell
Get-FileHash .\K86.Studio_1.0.0_x64-setup.exe
```

**"K86 not found" / Disconnected.** Try another USB port or cable, and check that the keyboard is in wired mode (or that the receiver is plugged in). The app looks for VID `3151` and PIDs `4015` (cable), `4011` (2.4G receiver) or `4013` (Bluetooth). Other keyboards from the same maker may share the protocol but are not supported yet; see [CONTRIBUTING.md](../CONTRIBUTING.md) if you want to help.

**"The receiver is plugged in, but the keyboard isn't responding."** The keyboard is asleep or off. Press a key, or check the switch on the back.

**The lights went off and don't come back.** Usually Fn + ] (lights off + power saving). Use *All lights off* on Home, or press Fn + ] again.

**The keyboard went dark for 2–3 seconds.** Too many writes in a row. The flash needs time; wait a moment. See [SAFETY.md](SAFETY.md).

**The screen is stuck at "loading 100%".** Something was sent over 2.4G or Bluetooth, or a send was interrupted. Plug in the cable, open Screen, clear the keyboard screen and send again.

**Music mode doesn't react.** Check that sound is playing on the output chosen under *Sound*, and that the app is running (closing the window with *Close to tray* off quits it).

**A knob action stopped working.** App actions only work while the app is running. Factory actions work without it. If the official app or a reset changed the key map, pick the action again in Knob.

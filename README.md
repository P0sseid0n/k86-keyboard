# K86 Studio

An unofficial Windows app for the **Attack Shark K86** keyboard, and the full map of its USB protocol that made it possible.

![K86 Studio, Home section](docs/images/home.png)

**[Download the latest release](https://github.com/P0sseid0n/k86-keyboard/releases/latest)** · [User guide](docs/APP.md) · [Protocol](docs/PROTOCOL.md) · [Changelog](CHANGELOG.md)

> Not affiliated with or endorsed by Attack Shark or ROYUAN. Some keyboard commands write to its flash or can erase it; the app only uses tested ones. If you experiment with the scripts, read [SAFETY.md](docs/SAFETY.md) first.

## What it does

- **Lighting**: all 24 effects and the side strip, any color, music mode driven by your PC's real sound, three per-key color drawings and a **per-key animation** editor (the official app doesn't offer either of the last two on the K86). The side strip can follow the keys.
- **Screen**: send GIFs and images to the 240×135 screen about **14× faster** than the official app (a 104-frame GIF in ~1.5 min instead of ~20), with framing, zoom, frame range and speed.
- **Knob**: pick what turning and pressing do, per profile: Windows volume, the focused app's volume, a chosen app's volume, several outputs at once, mute the microphone, switch the audio output, scroll, zoom, media keys.
- **Backup**: save the whole keyboard (lights, drawings, keys and Fn layer, macros, options) and restore any part of it. Notices a factory reset and offers to undo it.
- **Home**: a live drawing of your keyboard, profiles, Win key lock, WASD as arrows, lights off, and a key lock for cleaning the keyboard.
- Works over the **cable, the 2.4G receiver and Bluetooth** (the screen is cable only). Lives in the tray, starts with Windows if you want, and has no account, telemetry or cloud.

Everything is explained section by section in the [user guide](docs/APP.md).

## Install

1. Download `K86.Studio_<version>_x64-setup.exe` from the [latest release](https://github.com/P0sseid0n/k86-keyboard/releases/latest). Windows 10 or 11, 64-bit.
2. Run it. It installs for your user only, with no administrator prompt, and downloads the WebView2 Runtime if it is missing.

**About the SmartScreen warning.** The installer is not code-signed, so Windows may show *"Windows protected your PC"*. Click **More info → Run anyway**. If you want to check that the file is exactly the one built by GitHub Actions from this repository, compare its hash with `SHA256SUMS.txt` from the same release:

```powershell
Get-FileHash .\K86.Studio_1.0.0_x64-setup.exe   # must match the line in SHA256SUMS.txt
```

**Updates.** The app checks the latest release once per launch and shows a link in the sidebar when there is a new one. It never downloads or installs anything by itself. You can turn the check off in Settings.

You can also [build it yourself](docs/BUILDING.md).

## Supported hardware

| | |
|---|---|
| Keyboard | Attack Shark K86 (K86RGB), VID `3151`, PID `4015` (cable), `4011` (2.4G receiver), `4013` (Bluetooth) |
| Tested firmware | V114, screen OLEDV106 |
| System | Windows 10 and 11, 64-bit |

Other keyboards from the same maker (ROYUAN/RongYuan, sold under several brands) likely share most of the protocol but are not supported yet. If you have one, the [*Other keyboard model* issue](https://github.com/P0sseid0n/k86-keyboard/issues/new?template=other_keyboard.yml) is the place to start.

The **Keys & Fn** and **Macros** sections are not in the app yet. The keyboard supports both and their commands are fully mapped, so they are good places to [contribute](CONTRIBUTING.md).

## The protocol

The app sits on top of a map of the K86's USB protocol, built by testing every command on the real keyboard over the cable, the 2.4G receiver and Bluetooth:

| Document | Contents |
|---|---|
| [PROTOCOL.md](docs/PROTOCOL.md) | Every command: lights, screen, keys, Fn layer, knob, macros, options, settings, keyboard events, wireless. Marked as tested, only seen in code, or not working |
| [FEATURES.md](docs/FEATURES.md) | What is in the app, what is only mapped, and what the keyboard can't do |
| [SAFETY.md](docs/SAFETY.md) | Commands that must never be sent, flash limits, safe pacing, incidents |
| [SCRIPTS.md](docs/SCRIPTS.md) | The Python research tools and how to run them |
| [REFERENCES.md](docs/REFERENCES.md) | Other open work on these keyboards (sharkfin, OpenRGB) |

Some findings: the official app writes the Fn layer with a command the K86 ignores (cmd 21; cmd 16 works); there is a per-key animated light mode (66) the official app doesn't expose; the screen takes a frame every ~0.9 s instead of the official app's ~12.5 s; and **Fn + Esc held for 3–5 s is a factory reset that also erases the Bluetooth pairings**.

## Repository layout

```
app/          K86 Studio (Tauri 2 + Svelte 5)
docs/         user guide, build guide, protocol, safety, features, scripts, references
scripts/      Python research tools (direct USB via ctypes); dependencies in requirements.txt
backups/      factory key map and Fn layer, per-key color drawings, keyboard state snapshots
captures/     raw keyboard events, polling rate measurements and other test logs
```

Code identifiers are in Portuguese, the language the project started in; comments, docs and the interface are in English. [BUILDING.md](docs/BUILDING.md) and [SCRIPTS.md](docs/SCRIPTS.md) have short glossaries.

## Contributing

Issues and pull requests are welcome, and questions go to [Discussions](https://github.com/P0sseid0n/k86-keyboard/discussions). See [CONTRIBUTING.md](CONTRIBUTING.md), and please report security problems privately as described in [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Bundled third-party software is listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). "Attack Shark" and "K86" are trademarks of their owners; this project only documents how to talk to hardware you own.

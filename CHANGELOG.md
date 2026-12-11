# Changelog

All notable changes to K86 Studio. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.1.1] - 2026-12-11

### Fixed
- The keyboard's screen flashed black during every section change: the flying copy of the drawing started with an empty screen until the next repaint.

## [1.1.0] - 2026-12-11

### Changed
- The keyboard drawing on every section (Home, Lighting and the section-change animation) now shows what is on the keyboard's screen: the GIF plays with the range, framing and speed it was sent with, a still image shows the image, and slots sent outside the app show "?". Before, it always showed a placeholder animation.

## [1.0.1] - 2026-12-10

### Changed
- The repository is now `P0sseid0n/k86-studio` (it was `k86-keyboard`). The update notice checks the new name and still opens release pages under the old one, so 1.0.0 links keep working.
- Dependency updates: serde_json 1.0.157, windows-sys 0.101, svelte 5.60.2, Inter 5.3.1. Smaller icons and images (lossless).

## [1.0.0] - 2026-12-10

First public release.

### Added
- **Home**: live drawing of the keyboard (lights, screen, knob, pressed keys), profiles 1–4, Win key lock, WASD as arrows, all lights off, and a key lock that blocks every key on the PC until unlocked with the mouse.
- **Lighting**: the 24 main light effects and 6 side strip modes with color, speed, brightness and direction; music mode with the PC's real sound; three per-key color drawings and a per-key animation (up to 16 frames) with a paint editor; side strip sync with the keys.
- **Screen**: gallery for GIFs and images, framing, zoom, frame range and speed; sends to the GIF slot or 5 still image slots about 14× faster than the official app; wipe and resend.
- **Knob**: per-profile turn and press actions, both the keyboard's own (volume, mute, media, scroll, zoom, light effect) and app actions (per-app volume, linked outputs, microphone mute, output switching).
- **Backup**: full backup and partial restore, automatic backup before each restore, export and import, factory reset detection.
- Cable, 2.4G receiver and Bluetooth support, with battery level and firmware version.
- Tray icon with a quick panel, close to tray, start with Windows, single instance.
- Update notice: checks the latest GitHub release once per launch (can be turned off).
- Per-user NSIS installer that downloads WebView2 when needed.

[Unreleased]: https://github.com/P0sseid0n/k86-studio/compare/v1.1.1...HEAD
[1.1.1]: https://github.com/P0sseid0n/k86-studio/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/P0sseid0n/k86-studio/compare/v1.0.1...v1.1.0
[1.0.1]: https://github.com/P0sseid0n/k86-studio/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/P0sseid0n/k86-studio/releases/tag/v1.0.0

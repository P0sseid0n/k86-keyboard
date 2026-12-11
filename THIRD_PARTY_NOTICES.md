# Third-party notices

K86 Studio is MIT licensed (see [LICENSE](LICENSE)). The installer also contains the following software and fonts, under their own licenses.

| Component | License | Source |
|---|---|---|
| Tauri, its plugins (dialog, single-instance) and `@tauri-apps/api` | MIT or Apache-2.0 | https://github.com/tauri-apps/tauri |
| Svelte | MIT | https://github.com/sveltejs/svelte |
| Inter typeface (via Fontsource) | SIL Open Font License 1.1 | https://github.com/rsms/inter |
| `windows` and `windows-sys` crates | MIT or Apache-2.0 | https://github.com/microsoft/windows-rs |
| `serde`, `serde_json` | MIT or Apache-2.0 | https://github.com/serde-rs |
| Other Rust crates pulled in by the above | MIT, Apache-2.0 or compatible | see `app/src-tauri/Cargo.lock` |

The full license texts ship with each package (`node_modules/*/LICENSE`, `~/.cargo/registry/src/*/*/LICENSE*`). To list every Rust dependency with its license, run `cargo install cargo-about` or `cargo license` in `app/src-tauri`.

## Hardware and trademarks

"Attack Shark" and "K86" are trademarks of their owners. This project is not affiliated with or endorsed by Attack Shark or ROYUAN. It documents how to talk to hardware you own, for interoperability, and does not contain code or assets from the official app.

## Protocol references

The protocol work builds on and was checked against [sharkfin](https://github.com/dniminenn/sharkfin) and the K86 support in [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB). See [docs/REFERENCES.md](docs/REFERENCES.md).

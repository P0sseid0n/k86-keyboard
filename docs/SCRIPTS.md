# Scripts

These are the research tools used to map the protocol, not part of the app. Most of them write to the keyboard: read [SAFETY.md](SAFETY.md) first and save a snapshot (`estado.py`) before experimenting.

Python 3 on Windows (`ctypes`, no extra driver). Dependencies in `scripts/requirements.txt` (`pip install -r scripts/requirements.txt`): Pillow for images, bleak for the BLE scan; capstone and pefile only for reverse engineering.

The script and function names are in Portuguese (the project started that way). A short glossary: `gravar` = write, `ler` = read, `luz` = light, `lateral` = side light, `tela` = screen, `teclas` = keys, `estado` = state, `retrato` = snapshot, `restaurar` = restore, `sem_fio` = wireless, `avisos`/`eventos` = events, `sono` = sleep, `bateria` = battery, `quadros` = frames, `desenho` = drawing.

The scripts in `scripts/` import each other from their own folder. Run them from there, for example:

```
cd scripts
python estado.py backup1
python eventos.py 60 events.txt
```

Most of them talk to the keyboard directly over USB (`hid.py`) and use `kb.pick()` only to find the device path. `kb.pick()` asks the official app's `iot_driver` for the list, so it has to be running. Without the app, use `hidlist.caminhos()` and filter by `pid_4015&mi_02`.

## Foundation
| Script | Purpose |
|---|---|
| `hid.py` | Class `Hid(path)`: `set(msg64)` sends, `get()` reads (65-byte Feature reports) |
| `hidlist.py` | Lists the keyboard's HID collections (usage page, sizes); `caminhos()` (paths) |
| `kb.py` | gRPC-web client for `iot_driver` (127.0.0.1:3814): `pick()`, `send()`, `read()` |
| `tela_direta.py` | `ck()` (BIT7 checksum), image announcement and sending over USB |
| `estado.py` | Full snapshot of the keyboard → `backups/state/estado_<name>.json` |
| `eventos.py` | Listens to the keyboard events (col05) and records them with a timestamp |
| `usbdesc.py` | Reads the USB descriptors through the hub: `python usbdesc.py "USB\ROOT_HUB30\..." <port>` |

## Wireless
| Script | Purpose |
|---|---|
| `sem_fio.py` | `modo()` → "cabo" (cable), "2.4G", "bluetooth", "receptor sem teclado" (receiver without keyboard) or "nenhum" (none); `caminhos()`; `receptor_cmd()`; `status()` (F7: battery, online); `repassar(d, cmd...)` sends a command to the keyboard through the receiver (BIT8 checksum on cmds 7/8, BIT7 on the rest, via `ck_cmd`); `Receptor()` = adapter with the same `set`/`get` as `hid.Hid` (`set` raises `TimeoutError` if the receiver does not become ready) |
| `monitor_conexao.py` | Checks every 0.5 s and records each connection change: `monitor_conexao.py seconds file` |
| `teste24_lateral.py` | Writes the side light through the 2.4G receiver and reads it back: `teste24_lateral.py r,g,b` |
| `retrato_sem_fio.py` / `restaurar_sem_fio.py` | Full snapshot (lights, options, sleep, key map, Fn, macros and the 3 drawings) and restore, over any connection (`sem_fio.conectar()`). **The snapshot blinks the lights** while showing each drawing |
| `varredura.py` | Scans unknown read commands (128–255) over the cable |
| `ble_scan.py` | Listens to the keyboard's BLE advertisements (listen only): `ble_scan.py seconds file [address prefix]` |
| `bateria_monitor.py` / `bateria_24g.py` | Records the battery over time (Bluetooth / 2.4G) |
| `sono_monitor.py`, `sono_passivo.py`, `sono_consulta.py`, `acordar.py`, `acordar_24g.py` | Sleep tests |
| `bt.py` | **Bluetooth**: class `BT()` with `set(m64)` (sends `[06 55]` + message) and `pedir(m64)` (returns the reply); `cb` receives everything that arrives |
| `bt_avisos.py` | Listens to the events over Bluetooth: `bt_avisos.py seconds file` |
| `bt_oraculo.py` | Uses `iot_driver` as an oracle (that is how the format was found) |
| `bt_teste.py` | First test of the Bluetooth channel (col06, report 6), with separate handles for reading and writing |

## Light
| Script | Purpose |
|---|---|
| `reativa.py` | `luz()` (cmd 7, BIT8), `ler_luz()`, `cor_tela()` (cmd 14), `musica()` (cmd 13) |
| `onda.py` | Command line: `onda.py mode option_hex r,g,b duration`, generates synthetic music bars |
| `lateral.py` | `gravar()` / `ler()` for the side light (cmd 8 / 136) |
| `portecla.py` | Paints keys in the drawing (cmd 20); `indice()` translates HID → index. Reads a table from the official app's bundle, so the app must be installed |
| `barra.py` | Full drawing (cmd 12) in several steps (pacing test) |
| `luzgif.py` | Per-key animated light (mode 66 + cmds 24/25) |

## Keys, Fn and macros
| Script | Purpose |
|---|---|
| `teclas.py` | `gravar()` one key (cmd 19, waits 0.5 s after each one), `ler_mapa()` (cmd 137), `tecla()`, `PADRAO` (default) for the rotary knob |
| `fnlayer.py` | `ler()` / `gravar()` for the Fn layer (cmd 144 / 16) and `gravar_mapa()` for the full map (cmd 9) |
| `macro.py` | `codificar()` (encode), `decodificar()` (decode), `gravar()` (cmd 22) and `ler()` (cmd 139) |
| `opcoes.py` | `ler()`, `mostrar()` (show) and `gravar()` for the options (cmd 6 / 134) |

## Screen
| Script | Purpose |
|---|---|
| `gif_pausa.py` | `enviar_gif(frames, atraso, pausa, intervalo)` (frames, delay, pause, interval): **validated method**. The defaults are already the safe ones: `intervalo=0.00032` and `pausa=0.3` |
| `imgfixa.py` | Writes a still image to a slot (0, 2, 3 or 4) |
| `tela.py` | Sending through `iot_driver`, plus `quadros_gif()`, `bbox()` and `rgb565_colunas()` |
| `restaurar_tela.py` | `restaurar_tela.py <gif> [delay_ms]`: wipes the screen (172) and resends a GIF over the cable at the safe pace (~2 min for 104 frames). Quick screen recovery |
| `luz_teste.py` | `luz_teste.py mode speed brightness option R G B` writes the main light and reads it back; with no arguments it goes back to the user's white |
| `tela_como_app.py` | `tela_como_app.py <gif>`: sends a GIF through `iot_driver`, slowly (~23 min for 104 frames). This is the recovery method from the incident |
| `diag.py` | Diagnostic GIF with 10 numbered frames |

## Measurements and tests
| Script | Purpose |
|---|---|
| `captura.py` | Records the keys received by Windows (low-level hook) |
| `taxa_cap.py` / `taxa_an.py` | Measures the real polling rate (timestamp of each key + histogram) |
| `macro_ler.py`, `macro_ler2.py`, `macro_t1.py`, `ler_fn_auto.py` | One-off tests of macros, the Fn layer and Auto-OS |

## Reverse engineering (`scripts/reverse_engineering/`)
- `re_*.py`, `ext.py`, `find.py`, `mfind.py`: search and disassembly in the app bundle and in `iot_driver`.
- `ext.py name` extracts a class from the old official app's bundle into `name.js` (the K86 ones: `kO`, `kS`, `uS`, `S_`, `U_`, `JS`, `BS`, `yte`, `dxt`).
- The extracted code (`*.js`) and the disassemblies (`*.asm`) belong to the official app and **are not in the repository** (`.gitignore`): generate them locally with the app installed.

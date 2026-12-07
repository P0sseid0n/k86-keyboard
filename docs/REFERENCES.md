# External references

- **sharkfin**: open documentation of the ROYUAN protocol (yc500 family = K86). It matched everything we tested, except options bit 5, which has no effect on the K86.
  - Protocol: https://github.com/dniminenn/sharkfin/blob/master/docs/PROTOCOL.md
  - Web app: https://getsharkfin.com/
- **OpenRGB, EpomakerController**: K86 support over the cable, main light only (MR 2407).
  - https://gitlab.com/CalcProgrammer1/OpenRGB/-/merge_requests/2407
  - Inaccuracies: speed written directly, with a maximum of 5 (the correct form is `4 − speed`, from 0 to 4); it calls mode 0x15 an effect, but it is the screen color.
- **USB captures from another K86** with the official app (OpenRGB issue 4074, April 2024): they match what we measured byte for byte.
  - Another factory K86: debounce 5, options byte 2 = 00, firmware 1.19.
  - The app sends `FD` on connect.

## Official app files
- Old app (V2.1.48): `%LOCALAPPDATA%\Programs\Attack Shark Driver\resources\app\dist\static\js\main_ce30f667.js`
  - K86 class: `Dxt` → `YTe` → `kO` → `JS` → `BS` → `kS` → `uS` → `U_` → `S_`.
  - Configuration `ry` near character 1,854,819.
- New app (V3.1.12): `%LOCALAPPDATA%\Programs\Attack Shark Driver v4\resources\app\dist\js\`
  - K86 class: `b74085e4.js` (`Yc3121_sg8967_3m_soc`), which extends `CommonKbYc500` in `438d24dc.js`.
- iot_driver: `%APPDATA%\Attack Shark Driver v4\iot_driver_v215.exe` (formerly `iot_driver_v162.exe`).
- GIFs saved by the app: `%APPDATA%\Attack Shark Driver\iot_db\screen_image` (raw deflate).

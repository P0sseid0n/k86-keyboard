# Referências externas

- **sharkfin**: documentação aberta do protocolo ROYUAN (família yc500 = K86). Bateu com tudo o que foi testado, exceto o bit 5 das opções, que não tem efeito no K86.
  - Protocolo: https://github.com/dniminenn/sharkfin/blob/master/docs/PROTOCOL.md
  - Web-app: https://getsharkfin.com/
- **OpenRGB, EpomakerController**: suporte ao K86 por cabo, só a luz principal (MR 2407).
  - https://gitlab.com/CalcProgrammer1/OpenRGB/-/merge_requests/2407
  - Imprecisões: velocidade gravada direto, com máximo 5 (o certo é `4 − velocidade`, de 0 a 4); chama o modo 0x15 de efeito, mas ele é a cor da tela.
- **Capturas USB de outro K86** com o app oficial (issue 4074 do OpenRGB, abril de 2024): conferem byte a byte com o que medimos.
  - Outro K86 de fábrica: debounce 5, opções byte 2 = 00, firmware 1.19.
  - O app manda `FD` ao conectar.

## Arquivos do app oficial
- App antigo (V2.1.48): `%LOCALAPPDATA%\Programs\Attack Shark Driver\resources\app\dist\static\js\main_ce30f667.js`
  - Classe do K86: `Dxt` → `YTe` → `kO` → `JS` → `BS` → `kS` → `uS` → `U_` → `S_`.
  - Configuração `ry` perto do caractere 1.854.819.
- App novo (V3.1.12): `%LOCALAPPDATA%\Programs\Attack Shark Driver v4\resources\app\dist\js\`
  - Classe do K86: `b74085e4.js` (`Yc3121_sg8967_3m_soc`), que estende `CommonKbYc500` em `438d24dc.js`.
- iot_driver: `%APPDATA%\Attack Shark Driver v4\iot_driver_v215.exe` (antes `iot_driver_v162.exe`).
- GIFs salvos pelo app: `%APPDATA%\Attack Shark Driver\iot_db\screen_image` (deflate raw).

# K86-Teclado

Mapeamento completo do teclado **Attack Shark K86RGB** pelo cabo USB, pelo receptor 2.4G e pelo Bluetooth (12–14/11/2026): protocolo, scripts, backups e medições. A base para construir um app próprio no lugar do app oficial.

## Por onde começar
| Arquivo | Conteúdo |
|---|---|
| [PROTOCOLO.md](docs/PROTOCOLO.md) | **Todos os comandos**: luzes, tela, teclas, camada Fn, macros, opções, ajustes, avisos do teclado, com o que foi testado ou não |
| [FUNCIONALIDADES.md](docs/FUNCIONALIDADES.md) | O que o app próprio pode oferecer além do oficial, e a ordem sugerida de desenvolvimento |
| [CUIDADOS.md](docs/CUIDADOS.md) | Comandos perigosos, limites da flash, ritmos seguros e incidentes |
| [SCRIPTS.md](docs/SCRIPTS.md) | O que cada script faz e como rodar |
| [REFERENCIAS.md](docs/REFERENCIAS.md) | Documentação externa e localização do código do app oficial |

## Pastas
```
docs/                     protocolo, cuidados, funcionalidades, scripts e referências
app/                      app próprio (Tauri 2 + Svelte)
design/                   protótipos HTML da interface do app
scripts/                  ferramentas em Python (USB direto via ctypes); dependências em requirements.txt
  engenharia_reversa/     buscas no bundle do app oficial e no iot_driver
backups/
  teclas/                 mapa de fábrica (matriz_137.bin), camada Fn de fábrica (fn_144_idx0.bin), perfis
  cor_por_tecla/          desenhos (o 2 tem 1–6, QWER, ASDF em vermelho)
  estado/                 retratos completos: antes, depois do reset, restaurado
  tela/                   GIF "Pato Baila" (104 quadros, 20 ms) e dados do app
  usb/                    descritor de configuração USB
capturas/
  avisos/                 avisos do teclado capturados nos testes (ev1..ev14: cabo, 2.4G, Bluetooth, Fn + 1–4, Fn + Esc/Backspace segurados)
  taxa/                   medições da taxa de envio (cabo e 2.4G, 1000 Hz e 125 Hz)
  outros/                 teclas, bateria, sono, Fn + 1–4, scan BLE, varredura de leituras, imagens de diagnóstico
```

## Resumo do que foi mapeado
- **Luz principal**: modos 1–24, 66, velocidade, brilho, cor e direções ✅
- **Luz lateral**: modos 0–5 ✅
- **Luz reativa ao vivo**: cor da tela e 32 barras de música ✅
- **Cor por tecla**: 3 desenhos ✅
- **Luz animada por tecla** (modo 66, o app oficial não oferece) ✅
- **Tela 240×135**: imagens fixas, GIF, relógio, idioma e limpeza; envio cerca de 14× mais rápido que o app oficial ✅
- **Mapa de teclas**: tecla por tecla e inteiro ✅
- **Camada Fn**: gravável pelo cmd 16; o app oficial usa o 21, que o K86 ignora ✅
- **Botão giratório** ✅
- **Macros**: 50 espaços, 3 modos ✅
- **Opções** (trava do Win, WASD/setas, ledOff/economia), perfil, debounce, Auto-OS ✅
- **Avisos do teclado para o PC**: atalhos Fn, gravação, limpeza da tela, "abrir programa" ✅
- **Reset de fábrica**: o que muda e o que não muda ✅
- **Sem fio**: reconhecimento do modo (cabo / 2.4G / Bluetooth); luzes, macros, mapa, camada Fn e avisos pelo receptor 2.4G e pelo Bluetooth; bateria ✅. Tela: só pelo cabo (Bluetooth aceita imagem fixa às cegas; GIF pelo Bluetooth e qualquer imagem pelo 2.4G travam em 100%)
- **Não funciona pelo cabo**: taxa de envio (nem sem fio), sono, canais sem fio (Fn + 1–4); a bateria pelo cabo fica congelada ❌
- **Auditoria estática** (14/11, subagente Fable 5.2): formatos conferidos com o código do app novo; correções aplicadas nos documentos e scripts

## Estado do teclado ao fechar o mapeamento (13/11/2026)
| Item | Valor |
|---|---|
| Luz principal | branco fixo `87 01 04 04 07 B4 B4 B4` |
| Luz lateral | **branca fixa** `88 01 00 04 07 FF FF FF` |
| Opções | `86 00 02 00 00` |
| Perfil | 0 |
| Debounce | 1 |
| Taxa | 1000 Hz (sem efeito real) |
| Sono | 180/180/1620/1620 s |
| Auto-OS | desligado |
| Mapa e camada Fn | de fábrica |
| Macros | vazias |
| Desenhos de cor | 1 = todo verde, 2 = 1–6/QWER/ASDF vermelhos, 3 = vazio |
| Tela | só o GIF "Pato Baila" |
| Firmware | V114, tela OLEDV106 |

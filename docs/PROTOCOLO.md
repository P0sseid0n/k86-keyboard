# Protocolo USB do Attack Shark K86RGB

Tudo o que foi descoberto, medido e testado no teclado real entre 12 e 13/11/2026.

Legenda:
- ✅ = testado no teclado.
- 📄 = só visto no código do app oficial ou na documentação (sharkfin).
- ❌ = testado e não funciona no K86.

---

## 1. Identificação

| Item | Valor |
|---|---|
| Modelo | Attack Shark K86RGB |
| VID | `0x3151` |
| PID pelo cabo | `0x4015` |
| PID do receptor 2.4G | `0x4011` |
| PID no Bluetooth | `0x4013` (`vid&023151_pid&4013`) |
| ID do modelo (cmd 143 → `8F 90 04`) | 1168 (`0x0490`) |
| Configuração no app novo | `layer: 3` (3 perfis), `fnSysLayer: {win: 1}` (só a camada Fn do Windows é editada), `deBounce: 10` (máximo), tela `layer: ["1"…"5"]` |
| Firmware (cmd 128 → `80 14 01`, u16 LE = 0x0114) | V114; a versão mais recente, segundo o app oficial |
| Tela (cmd 173 → `AD 06 01 00 00`) | OLEDV106 |
| Família no app oficial | `yc500_sg8967_soc` (app antigo) / `yc3121_sg8967_3m_soc` (app novo, `dist/js/b74085e4.js`, classe base `CommonKbYc500` em `438d24dc.js`), grupo `rongyuan_k_rgb` (fabricante ROYUAN) |
| USB | 2.0, bcdDevice `0x0114` |

### Interfaces USB (lidas dos descritores, `scripts/usbdesc.py`)

| Interface | Endpoint | Tamanho | bInterval | Uso |
|---|---|---|---|---|
| MI_00 | `0x81` IN interrupt | 8 bytes | 1 ms | teclado padrão (boot) |
| MI_01 | `0x82` IN interrupt | 16 bytes | 1 ms | 5 coleções: col01 consumidor/mídia (page 0C), col02 sistema (01/80), col03 teclado completo (NKRO), col04 mouse, **col05 avisos do teclado (page FFFF, usage 1)** |
| MI_02 | `0x83` IN interrupt | 8 bytes | 1 ms | **canal de comandos**: Feature Report de 65 bytes (ID 0 + 64), page FFFF usage 2 |

---

## 2. Como falar com o teclado

### Caminho direto (recomendado)
- Abrir a interface `\\?\hid#vid_3151&pid_4015&mi_02#...` com `CreateFileW`.
- Enviar: `HidD_SetFeature(handle, buffer, 65)`, com o buffer = `[0x00] + 64 bytes do comando`.
- Ler a resposta: `HidD_GetFeature(handle, buffer, 65)`. Os 64 bytes depois do ID 0 são a resposta.
- Dá para usar ao mesmo tempo que o app oficial está aberto.
- Scripts: `scripts/hid.py` (classe `Hid`) e `scripts/hidlist.py` (lista os caminhos).

### Caminho pelo iot_driver do app oficial (alternativo)
- O `iot_driver.exe` expõe gRPC-web em `127.0.0.1:3814`:
  - `/driver.DriverGrpc/sendMsg` envia (devicepath, msg de 64 bytes, checksumtype: BIT7=0, BIT8=1, NONE=2);
  - `readMsg` lê a resposta;
  - `watchDevList` dá os caminhos exatos dos aparelhos;
  - `getItemFromDb` lê o banco do app.
- App novo: `%APPDATA%\Attack Shark Driver v4\iot_driver_v215.exe`, mesma porta.
- Script: `scripts/kb.py`. Usar uma conexão HTTP reaproveitada; uma conexão nova por pacote esgota as portas do Windows (WinError 10048).

### Checksums (um pacote com checksum errado é ignorado sem aviso)
- **BIT7**: `byte[7] = 255 − (soma dos bytes 0..6) & 0xFF`. A maioria dos comandos usa este.
- **BIT8**: `byte[8] = 255 − (soma dos bytes 0..7) & 0xFF`. Usado pela luz principal (7) e pela luz lateral (8).
- Em comandos com dados (12, 16, 9, 22, 25, 37), o cabeçalho tem 8 bytes (com o checksum BIT7 no byte 7) e os dados vão nos bytes 8..63 (56 bytes por pacote).

### Leituras
Comandos de leitura (128 e acima) usam BIT7. Depois de enviar, espere ~80–100 ms e chame `GetFeature`. Se o teclado não reconhecer o comando, `GetFeature` devolve a resposta anterior. Por isso, confira sempre o byte 0 da resposta.

---

## 3. Tabela de comandos

| Gravar | Ler | Função | Estado |
|---|---|---|---|
| 2 | — | reset de fábrica | ✅ |
| 4 | 132 | taxa de envio | ❌ grava e devolve o valor, mas não muda nada (seção 13) |
| 5 | 133 | perfil | ✅ |
| 6 | 134 | opções | ✅ |
| 7 | 135 | luz principal | ✅ |
| 8 | 136 | luz lateral | ✅ |
| 9 | 137 | mapa de teclas inteiro / leitura do mapa | ✅ |
| 12 | 140 | desenho de cor por tecla inteiro | ✅ |
| 13 | — | música (32 barras ao vivo) | ✅ |
| 14 | — | cor da tela (cor ao vivo) | ✅ |
| 16 | 144 | camada Fn inteira | ✅ |
| 17 | 145 | debounce | ✅ |
| 18 | 146 | tempo de sono (gravação nos bytes 8..15; **leitura nos bytes 1..8**) | ✅ grava (só tem efeito sem fio) |
| 19 | — | uma tecla do mapa | ✅ |
| 20 | — | uma tecla do desenho de cor | ✅ |
| 21 | — | uma tecla da camada Fn | ❌ ignorado no K86 |
| 22 | 139 | macro | ✅ |
| 23 | 151 | Auto-OS | ✅ grava e lê (efeito só num Mac) |
| 24, 25 | — | luz animada por tecla | ✅ |
| 37 | — | dados de imagem da tela | ✅ |
| 39 | — | idioma da tela (alternador) | ✅ |
| 40 | — | relógio da tela | ✅ |
| 165 | — | anúncio de imagem da tela | ✅ |
| 172 | — | limpeza da tela (apaga todas as páginas) | ✅ ⚠️ |
| — | 128 | versão do firmware | ✅ |
| — | 143 | ID do modelo (u32 LE nos bytes 1–4); byte 5 = 1 sem fio (Bluetooth e 2.4G), 0 no cabo | ✅ |
| — | 173 | versão da tela | ✅ |
| — | 131 | **bateria**: `83 %bateria modo_usb` (ver §16) | ✅ |
| 32, 34, 38, 42, 43, 171, 174 | — | índices da tela, sistema, clima, efeitos de tela | ❌ ignorados (o app monta o 34 como `[34, 0, 0, 0, 0, 0, 0, ck, ano_hi, ano_lo, mês, dia, hora, min, seg, …dados do sistema]`, sem efeito no K86) |
| — | 147, 148, 149, 150 | leituras "simples" | ❌ não respondem |
| 10 / 138 | — | ativar/desativar teclas (`SET/GET_KEYENABLE`) | 📄 definido no app, sem uso |
| 0x7F 55 AA 55 AA | — | bootloader | ⛔ NUNCA (apaga o mapa e entra em modo de atualização) |
| 48/49/176/177, 64/65/192/193, 50/178, 186 | — | atualizações de firmware (tela, MLED, flash, transferência) | ⛔ não usar |

---

## 4. Luz principal ✅

**Gravar:** `[7, modo, velocidade_bruta, brilho, opção, R, G, B, ck BIT8]`
**Ler:** `[135]` → `87 modo velocidade_bruta brilho opção R G B`

- **Velocidade:** o app novo usa `velocidade_bruta = 5 − velocidade` (`MAXSPEED = 5`), com a velocidade da tela de 0 a 4 → valor bruto de **1 (mais rápido) a 5 (mais lento)**. ⚠️ 14/11 (onda, repetido 2×): o valor 5 é aceito, mas deixa a onda **mais rápida** que o 4. A escala útil do K86 é **0 (mais rápido) a 4 (mais lento)**; o 5 fica fora dela. No app novo, a velocidade mínima vira 5 e o K86 anda rápido (erro do app). Comparado com o 0, o 5 também ficou **bem mais rápido**: a ordem real dos valores ainda não está clara. **Pendente (o usuário vai fazer depois):** `scripts/vel_rampa.py 4,3,2,1,0,5,6,8 10` e anotar se cada troca acelera ou desacelera. **No app próprio: usar `4 − velocidade` (0–4).**
- `brilho` vai de 0 a 4.
- `opção` = `direção << 4 | tipo_de_cor`. Tipo de cor: `07` = cor escolhida (RGB); multicolorida ("dazzle") = `08`. ⚠️ O app novo manda `06` (`DAZZLE = 6` na classe base), mas no K86 o `06` é **roxo fixo** (testado 14/11): erro do app oficial.
- **Paleta do nibble baixo (testada 14/11, modo fixo):** 0 vermelho, 1 amarelo, 2 verde, 3 verde-água, 4 azul claro, 5 azul escuro, 6 roxo, 7 = cor RGB dos bytes 5–7, 8 = multicolorida. (O `COMMONCOLOR` do app novo diz outra ordem; vale o teste.)
- **Direções** (nibble alto da opção), segundo o app novo para o K86 (✅ onda testada em 14/11: 0 direita, 1 esquerda, 2 baixo, 3 cima):
  - Onda (4): 0 = para a direita, 1 = para a esquerda, 2 = para baixo, 3 = para cima;
  - Snake (7): 0 = zigue-zague, 1 = em volta ("回形");
  - Kaleidoscope (11): 0 = para fora, 1 = para dentro;
  - LineWave (12): 0 = para a direita, 1 = para a esquerda;
  - CircleWave (15): 0 = anti-horário, 1 = horário;
  - Cor por tecla (13): 0/1/2 = desenho 1/2/3; Música (20/22): 0/1/2 = estilo (seção 6).
- O app oficial troca o branco puro por `FA FF FA`.
- **O firmware rebaixa o cinza/branco** (testado em 03/12/2026, luz principal, pelo cabo): com R = G = B acima de `B4`, a cor é gravada como `B4 B4 B4` (`FF FF FF` e `C8 C8 C8` voltam `B4 B4 B4`). Cores com canais diferentes ficam como foram mandadas (`FF FF 00`, `FF FF 80`, `00 FF FF`, `FF 00 00`). Portanto `B4 B4 B4` é o branco mais forte da luz principal; o app aceita essa diferença na conferência e mostra `B4 B4 B4` como White. Lateral e desenhos: não testado, o app usa a mesma regra.
- **RGB vai cru para o LED, sem gama** (conferido em 03/12/2026): o vermelho de tela `EF 44 44` acendeu rosado na música e no desenho, e `FF 00 00` ficou igual ao vermelho de fábrica (nibble 0). O app próprio converte a cor da tela com gama 2,2 antes de mandar (`paraLed` em `app/src/lib/luz.js`). O RGB exato das outras cores de fábrica ainda não foi medido.
- O K86 não tem modo "desligado"; para apagar, use brilho 0 ou o `ledOff` (seção 7).

| Modo | Nome (app antigo / novo) |
|---|---|
| 1 | Fixo |
| 2 | Respiração |
| 3 | Neon |
| 4 | Onda |
| 5 | Ripple: reativo, cada tecla apertada solta uma onda ✅ |
| 6 | Raindrop / Starlight |
| 7 | Snake / Stream |
| 8 | PressAction / Shadow |
| 9 | Converage |
| 10 | SineWave: ondas que se mexem sozinhas, não reage às teclas ✅ |
| 11 | Kaleidoscope |
| 12 | LineWave |
| 13 | **Cor por tecla** (desenho 1/2/3, ver seção 8) |
| 14 | Laser |
| 15 | CircleWave |
| 16 | Dazzing |
| 17 | RainDown |
| 18 | Meteor |
| 19 | PressActionOff |
| 20 / 22 | **Música** (ver seção 6) |
| 21 | **Cor da tela** (ver seção 6) |
| 23 | Train 📄 (não habilitado para o K86) |
| 24 | FireWorks 📄 (não habilitado para o K86) |
| 66 | **Luz animada por tecla** (ver seção 9) |

O estado do usuário é `87 01 04 04 07 B4 B4 B4` (branco fixo, brilho 4). O de fábrica, depois de um reset, é `87 04 02 04 08 FF FF FF` (onda multicolorida).

---

## 5. Luz lateral ✅

**Gravar:** `[8, modo, velocidade, brilho, opção, R, G, B, ck BIT8]`
**Ler:** `[136]`

- **A velocidade é direta**, ao contrário da luz principal: 4 é a mais rápida.
- Brilho: 0 apaga a lateral; de 1 a 4 parecem quase iguais.
- Opção: `07` = cor escolhida, `08` = multicolorida. Pelo Fn + V também aparecem as cores 00, 01, 02... (cores sólidas da paleta).

| Modo | Efeito |
|---|---|
| 0 | apaga só a luz lateral |
| 1 | fixa (opção 07 = uma cor, 08 = várias cores paradas) |
| 2 | respiração (com velocidade 0 fica ~4 s acesa; com 4, ~2 s) |
| 3 | neon (a faixa inteira numa cor, passando pelo arco-íris) |
| 4 | onda (nibble alto da opção: 0 = de trás para a frente, 1/2/3 = da frente para trás) |
| 5 | cobra (opção 07 = de trás para a frente; a opção 17 apaga a lateral) |
| 20 / 22 | música: no K86 a lateral **apaga** e não acompanha as barras (cmd 13) ✅ testado 14/11 |
| 21 | cor da tela: a lateral **apaga** e não acompanha a cor ao vivo (cmd 14) ✅ testado 14/11 |

No app novo, a lateral no modo neon é gravada com opção `08`.

Paleta da opção sólida (`COMMONCOLOR` do app): 0 vermelho, 1 laranja, 2 amarelo, 3 verde, 4 ciano, 5 azul, 6 magenta.

---

## 6. Luz reativa (ao vivo, sem gravar na memória) ✅

Estes dois canais podem ser atualizados sem parar, porque não gravam na flash.

### Cor da tela (teclado inteiro numa cor)
1. Luz principal no modo 21: `[7, 21, 4, 4, 7, ...]`.
2. Mandar `[14, R, G, B, A, ...]` (BIT7) a cada ~40 ms (25 Hz). A troca de cor é suave.
3. Se o envio parar, o teclado mantém a última cor.

### Música (32 barras)
1. Luz principal no modo 20 ou 22. Opção = `estilo << 4 | 4` para a cor escolhida, ou `estilo << 4 | 0` para multicolorido. Estilos:
   - 0 = em pé: 32 colunas da esquerda para a direita, altura = número de linhas acesas;
   - 1 = separado: uma forma geométrica descendo;
   - 2 = cruzado: só funciona no lado esquerdo do teclado.
2. Mandar `[13, 0, 0, 0, 0, 0, 0, 0xF2, 32 barras de 0 a 6]` a cada ~40 ms.
3. Barras todas em 0 apagam o teclado.

**O teclado não ouve o áudio sozinho.** O PC precisa capturar o som e mandar as barras. O app oficial faz assim: captura do som do Windows, FFT de 2048 pontos, faixas 27 a 58, normalizadas para 0 a 6. Isso ainda não foi testado com áudio real; só com barras sintéticas.

O app oficial bloqueia a luz reativa quando o byte 4 das opções (economia de energia) está em 1.

---

## 7. Opções ✅

**Gravar:** `[6, 0, byte2, byte3, byte4, ...]` (ler, alterar e gravar de volta)
**Ler:** `[134]` → `86 00 byte2 byte3 byte4`

| Bit (byte 2) | Função | Resultado no K86 |
|---|---|---|
| 0 | trava da tecla Win (também Fn + Win esquerdo) | ✅ funciona |
| 1 | "Mac" (na leitura do app: `system = bit1 ? mac : win`) | sem efeito visível no Windows. Está ligado no teclado do usuário; de fábrica é 0 |
| 2 | ? (o app **antigo** grava o "system" neste bit, `system << 2`, mas lê do bit 1; no K86 o app novo não grava as opções) | sem efeito |
| 3 | WASD ↔ setas | ✅ (WASD vira setas; as setas continuam setas) |
| 4 | **ledOff** (apaga todas as luzes) | ✅ |
| 5 | luz lateral desligada (segundo o sharkfin) | sem efeito no K86 |
| 6 | modo do teclado | sem efeito |
| 7 | trava do teclado | sem efeito |

- **Byte 3:** bit 0 = matriz Fn (usado pelo app). O código `0A 0D` muda o bit 1. Testado em 13/11 com o bit ligado: **não** muda o botão giratório (continua volume), **não** é Fn travado (F11/F12 continuam F11/F12), **não** ativa a camada Fn do Mac (Fn+F6 continua Print Screen) e a tela continua "WIN". Efeito ainda desconhecido; no app, nomes ligados ao código `[10,13]`: "fn锁屏" e "音量<->键盘亮度2".
- **Byte 4:** economia de energia.
- ⚠️ **Fn + ]** alterna juntos o `ledOff` (bit 4) e a economia (byte 4): (0,0) ↔ (1,1). Foi a causa original das "luzes que não acendiam". Ao religar pelo PC, mude os dois; se mudar só um, o próximo Fn + ] parece não fazer nada.
- ⚠️ **Gravar o ledOff pelo cmd 6 não apaga nem acende na hora** (testado em 03/12/2026, pelo cabo): o teclado pisca, a leitura mostra o bit gravado, mas as luzes continuam como estavam. O firmware só aplica o ledOff quando a luz é regravada: o cmd 7 (mesmos valores) apaga/acende as teclas e o cmd 8 (mesmos valores) as laterais. Para apagar ou religar pelo PC: cmd 6 e depois regravar 7 e 8 com os valores lidos em 135 e 136. Os três podem ir seguidos, com 50 ms entre eles e sem esperar a flash: apaga e religa tudo em ~0,1 s, quase como o Fn + ] (testado nos dois sentidos). Não há comando do PC que dispare o `0A 0C` direto; ele só existe como código de tecla.
- Estado do usuário: `86 00 02 00 00`.

---

## 8. Cor por tecla (desenhos) ✅

- **Mostrar:** luz principal no modo 13, com opção `00`, `10` ou `20` para o desenho 1, 2 ou 3. O app manda a cor `00 C8 C8`.
- **Uma tecla:** `[20, desenho, índice, 0, 0, 0, 0, ck, R, G, B]` (BIT7, ~0,3 s entre gravações).
- **Desenho inteiro:** 7 pacotes `[12, 0, 0x80, 0x01, página 0..6, 0, 0, ck] + 56 bytes`, total de 384 bytes = 128 teclas × RGB. Grava no desenho que está sendo exibido.
- **Ler:** `[140, 0, página 0..7]`, 3 bytes por tecla. Sempre devolve o desenho exibido.
- **Índices:** iguais aos do mapa de teclas, coluna por coluna (6 teclas por coluna, da esquerda para a direita, de cima para baixo).
- ⚠️ **Grava na flash.** Cada atualização pisca o teclado inteiro e o deixa ocupado por ~1,5 s.
  - Uma atualização a cada 2 s funciona, com piscada.
  - A cada 1 s, o teclado fica quase sempre apagado e perde teclas.
  - O sharkfin recomenda no máximo 2 a cada 10 s, com 100 ms entre páginas.
  - **Não serve para animação ao vivo.** Para isso, use a seção 6 ou a seção 9.
- O reset de fábrica apaga os desenhos.

---

## 9. Luz animada por tecla (modo 66) ✅

Cada tecla com sua cor em cada quadro, rodando em loop. Funciona no K86, mas o app oficial não oferece essa opção para ele.

1. Luz principal no modo 66: `[7, 66, 4, 4, 0, 0, 0, 0]`.
2. Comando de início: `[24]` (BIT7). Esperar 0,5 s.
3. Para cada quadro, 7 pacotes: `[25, página 0..6, quadro, total_de_quadros, pausa_em_centésimos, 0, 0, ck BIT7] + 56 bytes`. Os 384 bytes são 128 teclas × RGB.

Testado com 4 quadros (vermelho, verde, azul, branco) a 50 centésimos: rodaram em loop na ordem certa. Script: `scripts/luzgif.py`.

- **Os quadros ficam guardados ao trocar de modo** (testado em 04/12/2026, pelo cabo): com uma animação de 5 quadros enviada pelo app, trocar para o desenho 1 (modo 13) e depois mandar só `[7, 66, 4, 4, 0, 0, 0, 0]`, sem `[24]` nem `[25]`, trouxe a mesma animação de volta. Por isso o app só reenvia os quadros ao salvar no editor. Também continuam ao **tirar o cabo e passar para o sem fio** (testado em 04/12/2026: a animação seguiu tocando). E continuam depois de **desligar o teclado pela chave e ligar de novo** (testado em 04/12/2026): os quadros ficam na flash.
- Durante o envio dos quadros o teclado não responde (alguns segundos para 5 quadros); o app mostra o andamento quadro a quadro.

---

## 10. Mapa de teclas, camada Fn e botão giratório ✅

### Mapa normal
- 128 teclas × 4 bytes = 512 bytes. Na gravação inteira vão só 504 (126 teclas); os últimos 8 bytes são zero.
- **Ler:** `[137, perfil, página 0..7]` → 8 × 64 bytes.
- **Uma tecla:** `[19, perfil, índice, 0, 0, 0, 0, ck, código de 4 bytes nos bytes 8..11]`. **Esperar ~0,5 s entre gravações**; com 50 ms, as primeiras se perdem.
- **Mapa inteiro:** `[9, perfil, 0xF8, 0x01, página 0..8, 0, 0, ck] + 56 bytes` (0x01F8 = 504 bytes). ~30 ms entre páginas e 1 s no fim. Leva cerca de 1,3 s, contra mais de 1 minuto tecla por tecla.
- Backup de fábrica: `backups/teclas/matriz_137.bin`.

### Camada Fn
- **Ler:** `[144, 0, página 0..7]` → 512 bytes. As camadas 0 e 1 são iguais.
- **Gravar:** `[16, 0, 0xF8, 0x01, página 0..8, 0, 0, ck] + 56 bytes`, no mesmo formato do mapa inteiro. ✅ Testado: Fn + Esc virou "x" e o resto continuou igual.
- ❌ O cmd 21 (uma tecla Fn por vez, usado pelo app oficial) é ignorado no K86.
- Backup de fábrica: `backups/teclas/fn_144_idx0.bin`.

### Botão giratório
| Índice | Ação | Código de fábrica |
|---|---|---|
| 96 | girar para a esquerda | `03 00 EA 00` (volume −) |
| 97 | girar para a direita | `03 00 E9 00` (volume +) |
| 78 | apertar | `03 00 E2 00` (mudo) |
| Fn + apertar | menu da tela | `13 03 00 00` |

Não existe Fn + girar.

### Códigos de tecla (4 bytes)
| Código | Função | Estado |
|---|---|---|
| `00 mod k1 k2` | tecla comum ou combinação (mod = bits de Ctrl/Shift/Alt/Win; k = HID). F13/F14 chegam ao PC | ✅ |
| `03 00 lo hi` | mídia/consumidor (E9 vol+, EA vol−, E2 mudo, 70/6F brilho da tela do PC) | ✅ |
| `01 00 F5 01` / `01 00 F5 FF` | rolagem do mouse para cima/baixo | ✅ |
| `01 00 F0/F1/F2/F3/F4 00` | clique esquerdo / direito / do meio / voltar / avançar | ✅ F1 (direito) testado 14/11 |
| `01 00 F6 FB` / `01 00 F6 05` | **mover o cursor** no eixo X (`XUP`/`XDOWN`; não é rolagem horizontal) | ✅ 14/11 |
| `01 00 F7 FB` / `01 00 F7 05` | mover o cursor no eixo Y (`YUP`/`YDOWN`) | ✅ 14/11 |
| `01 00 F5..F8 00` | botões de roda (WheelLeft F5, WheelRight F6, WheelForward F7, WheelBack F8), da tabela de mouses | 📄 |
| `14 00 00/01/02/04 00` (hex `14`) | DPI (mouses); sem sentido no K86 | 📄 |
| `09 modo nº 00` | macro (seção 11) | ✅ |
| `06 80 00 n` | manda o aviso `05 80 00 n` ao PC (n = 0–3; testado). No app: n = 0 é "ligar/desligar microfone", n = 1–3 são "abrir programa 1–3". O PC é que decide o que fazer | ✅ |
| `02 00 81/82/83 00` | sistema: desligar / suspender / acordar o PC (HID System Control) | 📄 81/82 não testados (desligam/suspendem o PC); 83 (acordar) aceito, sem efeito visível com o PC ligado (14/11) |
| `03 00 92 01` ✅ abriu a calculadora (14/11); `03 00 B7 00`, `03 00 83 01`, `03 00 8A 01`, `03 00 94 01`, `03 00 21/23/24/27 02` | parar, player, calculadora, e-mail, meu computador, pesquisar / página inicial / voltar / atualizar | 📄 |
| `12 00 00 00` (hex `12`) | "abrir site": no K86 **nada**, nem aviso ao PC (14/11). O app deve abrir o site por conta própria | ❌ |
| `0A 18 00 00` | "AI" / contagem regressiva: no K86 **nada**, nem aviso (14/11) | ❌ |
| `16 ...` (hex `16`) | "压枪" (anti-recuo de arma, jogos) | 📄 |
| `13 03 00 00` | menu da tela | ✅ |
| `0A 03` | trava do Win | ✅ |
| `0A 0C` | economia de energia + ledOff (Fn + ]) | ✅ |
| `0A 02` | **Fn + Esc segurado ~3–5 s = reset de fábrica** (luzes desligam e voltam em arco-íris; aviso `05 0D`; muda luz, lateral e debounce, como o cmd 2) **e apaga os pareamentos Bluetooth**: o canal 1 voltou ao modo de pareamento com **endereço novo** (`XX:XX:XX:EE:96:95`; antes `…95:95`, e antes ainda `…94:95`: o último-mas-um byte sobe a cada reset). O PC e o notebook precisam remover o teclado e parear de novo. Toque curto: nada | ✅ |
| `0A 08` | Fn + Backspace: nada, nem com toque curto nem segurado ~5 s (sem aviso, nada mudou) | ✅ sem efeito |
| `0A 0D` | faz o teclado piscar e muda o bit 1 do byte 3 das opções. No app: "fn锁屏" e "音量<->键盘亮度2" | sem efeito visível |
| `0A 0E`, `0A 0F` | nada. No app: "音量<->键盘亮度3" / "音量<->键盘亮度" (botão giratório volume ↔ brilho, em outros modelos) | sem efeito |
| `0A 11` | LED do Caps Lock (sharkfin) | 📄 |
| `0A 01 00/01` | tecla Fn | 📄 |
| `0D 01` | troca o efeito da luz principal | ✅ |
| `0D 02 01/02` | brilho + / − | ✅ |
| `0D 03 01/02` | velocidade da luz principal (01 mais lenta, 02 mais rápida) | ✅ |
| `0D 05 01` | cor da luz principal | ✅ |
| `0D 08 00` | modo da luz lateral | ✅ |
| `0D 08 01` | velocidade da luz lateral | ✅ |
| `0D 08 02` | brilho da luz lateral | ✅ |
| `0D 08 03` | cor da luz lateral | ✅ |
| `0E 00 canal 00` (hex `0E` = decimal 14) | troca de canal sem fio (Fn + 1–4): canal 00/01/02 = Bluetooth 1/2/3, 05 = provavelmente 2.4G. No cabo não faz nada; no Bluetooth troca o canal (§16) | ✅ |
| `08 00 00/01/02/03 00`, `08 00 04 n` | perfil: atual / + / − / ciclo / ir para o perfil n. `08 00 01 00` ✅ (14/11): o teclado pisca, vai ao perfil seguinte e manda o aviso `05 01 nn 00`. ⚠️ O mapa muda junto: teclas gravadas só no perfil 0 voltam ao normal no perfil 1 | ✅ |
| `0B 00 00 00` | "fire" (disparo repetido) | 📄 |
| `12 00 E3 2C` | Siri | 📄 |
| `15 ...` (hex `15` = decimal 21) | controle de jogo | 📄 |

### Camada Fn de fábrica
| Fn + | Código | Função |
|---|---|---|
| Esc | `0A 02` | segurado = reset de fábrica |
| F1 / F2 | `03 00 70` / `03 00 6F` | brilho da tela do PC |
| F3 / F4 / F5 | `00 00 E3 07` / `00 00 E3 2B` / `00 00 E3 37` | Win+D / Win+Tab / Win+. (E3 = Win como tecla) |
| F6 | `00 00 46 00` | Print Screen |
| F7–F12 | `03 00 B6/CD/B5/E2/EA/E9` | anterior, play/pausa, próxima, mudo, vol−, vol+ |
| 1 / 2 / 3 / 4 | `0E 00 00/01/02/05` | canal sem fio (no cabo, nada) |
| Z / X / C / V | `0D 08 01/02/00/03` | velocidade / brilho / modo / cor da luz lateral |
| Win esquerdo | `0A 03` | trava do Win |
| ] | `0A 0C` | economia + ledOff |
| \ | `0D 01` | troca o efeito |
| Enter | `0D 05 01` | cor da luz principal |
| ↑ / ↓ | `0D 02 01/02` | brilho |
| ← / → | `0D 03 01/02` | velocidade |
| Backspace | `0A 08` | nada (nem segurado) |
| apertar o botão | `13 03` | menu da tela |

---

## 11. Macros ✅

- **50 espaços** (0 a 49; o 0, o 19 e o 49 foram testados). Cada macro tem até 256 bytes.
- **Gravar:** `[22, nº, página, 56, 1 na última página / 0 nas outras, 0, 0, ck BIT7] + 56 bytes`. Esperar ~0,5 s no fim. (Mandar o tamanho real no byte 3 também funcionou.)
- **Ler:** `[139, nº, página 0..3]` (BIT7) → 4 × 64 = 256 bytes crus.
- **Formato:**
  - `u16 LE` com o número de repetições;
  - depois os eventos `[hid, flag]`, onde `flag = (1 se apertar, 0 se soltar) << 7 | atraso`. Atraso de 1 a 127 ms vai no próprio flag;
  - se o atraso for 0 ou maior que 127, o flag vai sem atraso e o atraso segue em `u16 LE` (o evento ocupa 4 bytes);
  - o fim é marcado por 4 bytes zero.
- Modificadores: HID E0–E7 (Shift = E1, testado).
- **Cliques do mouse dentro da macro** ✅ (14/11, clique direito): o mesmo formato `[código, flag]` das teclas, com código 240 = esquerdo, 241 = direito, 242 = meio, 243 = voltar, 244 = avançar. Códigos 4–239 são teclas HID.
- **Movimento do mouse dentro da macro** ✅ (14/11: 100 px para a direita e 100 para baixo, depois clique direito; macro `01 00 f9 14 64 00 f9 14 00 64 f1 94 f1 14` na F12): `[249, atraso_ou_0, dx, dy]` (dx e dy com sinal, −128 a 127); se o atraso for maior que 127, o byte 1 vai 0 e o atraso segue em `u16 LE` (6 bytes no total). Atenção: o app grava o atraso direto, mas na leitura faz `atraso = byte1 >> 1` (inconsistência do próprio app).
- No app, o limite é 256 bytes por macro, contando 2 bytes por tecla/clique, +1 por movimento e +1 ou +3 por atraso.
- **Apagar:** gravar 2 bytes zero.
- **Ligar a uma tecla:** código `09 modo nº 00`:

| Modo | Comportamento |
|---|---|
| 0 | repete N vezes (N = repetições gravadas na macro) |
| 1 | liga/desliga: um clique começa a repetir, outro clique para |
| 2 | repete enquanto a tecla estiver apertada |

Script: `scripts/macro.py` (`codificar`, `decodificar`, `gravar`, `ler`).

---

## 12. Tela 240×135 ✅

### Envio de imagem
1. **Anúncio** `[165, quadro_ou_espaço, total, atraso_ms, tam0, tam1, 0, ck, esq, topo, dir, base, esq>>8, topo>>8, dir>>8, base>>8, tam2, tam3]`:
   - o tamanho é um u32 LE (bytes 4, 5, 16, 17);
   - o retângulo vai nos bytes 8..15;
   - esperar a resposta `a5 01`. Mande uma vez, espere ~10 ms + 1 ms por quadro, e leia a cada 50 ms. Se vier 0, reenvie a cada 50–100 ms.
2. **Dados:** `[37, quadro, total, atraso, índice_lo, índice_hi, tamanho_do_pedaço, ck] + 56 bytes`.
   - Pixels em RGB565 big-endian, **coluna por coluna**, só do retângulo com conteúdo; o resto da tela fica preto.
3. Não há comando para ler a imagem de volta, e o teclado não avisa se a imagem chegou completa.

### Páginas
- **Imagens fixas:** espaços 0, 2, 3 e 4 (anúncio com byte 1 = espaço e total = 1). O espaço 1 parecia ignorado no teste de 12/11 (dia do incidente de estresse), mas **funciona** ✅ (14/11: imagem "ESPACO 1" exibida). O app novo oferece as camadas "1"–"5" = espaços 0–4 (`layer = valor − 1`).
- Observado em 14/11: depois de gravar a imagem fixa no espaço 1, a tela voltou para o GIF antes da limpeza seguinte, sem causa identificada. **Não reproduzido:** uma segunda imagem no espaço 1 ficou mais de 3 min na tela; regravar a luz principal não a tirou; a limpeza (172) mostra a página do **relógio** (status), e não o GIF, até o reenvio.
- Depois vem a página do **GIF** (um só), com até 122 quadros e atraso de até 255 ms.
- **Tempo real de cada quadro = atraso + ~70 ms** (medido em 03/12/2026 com o Pato, 104 quadros de tela cheia, pelo app próprio): atraso 20 → ~9,5 s por volta (~91 ms por quadro); atraso 100 → ~17,5 s por volta (~168 ms por quadro). O atraso é em ms, mas o teclado gasta ~70 ms para ler e desenhar cada quadro de tela cheia. Na prática, o máximo é ~12 fps em tela cheia. Com área menor (só o retângulo com conteúdo é enviado), o tempo extra deve cair, mas isso **não foi medido**; o app supõe que seja proporcional à área.
- Por último, a página de **status**: data, dia, bateria, Win/Mac e ícone de conexão. Não é personalizável.
- A **página principal** é a última gravada. O menu do teclado (Fn + apertar o botão, girar para navegar) só navega e volta para a principal depois.
- Menu de configurações do teclado: Connect Mode, Lighting Effect, Sidelight Effect, Light intensity, Light speed, Light color.

### Outros comandos da tela
- **Relógio:** `[40, 0, 0, 0, 0, 0, 0, ck, ano_hi, ano_lo, mês, dia, hora, min, seg]`. O teclado mantém a hora sozinho depois.
- **Idioma:** `[39]` alterna o idioma a cada envio; o valor mandado não importa. O menu só atualiza ao reabrir.
- **Apagar um lugar só: não existe** (testado em 03/12/2026 na Image 5, espaço 4). Um anúncio com 0 quadros (`a5 04 00 …`, tamanho 0) e um com 1 quadro de tamanho 0 (`a5 04 01 …`) não são confirmados nem recusados (a leitura devolve o próprio anúncio). A tela fica azul (esperando dados), desiste e volta à imagem anterior; no 2º teste, apertar uma tecla mostrou o logo da Attack Shark antes de voltar. Nada foi apagado. Para esvaziar um lugar, só a limpeza total (172) seguida do reenvio dos outros.
- **Limpeza:** `[172]` apaga todas as páginas. Responde `AC AA AA 55 55` e, ~15 s depois, manda o aviso `05 2C 00 00`.

### Ritmo de envio (medido)
| Método | Tempo |
|---|---|
| App oficial | ~12,5 s por quadro (GIF de 104 quadros ≈ 20–23 min) |
| Direto pelo USB, **0,32 ms por pacote + 0,3 s entre quadros + ≥0,5 s antes de cada anúncio** | GIF de 104 quadros em ~92 s ✅ **padrão seguro** |
| 0,27 ms por pacote | 65–85 s, mas uma vez saiu com uma listra branca num quadro. É o limite |
| 0,21 ms por pacote | perde pacotes; a tela fica parada em "carregando X%" |

- Antes de gravar cada quadro, o teclado **apaga a área de 64 KB** desse quadro (~0,2–0,3 s). Pacotes que chegam nesse meio-tempo são descartados. Por isso a pausa entre quadros é necessária: 0,1 e 0,2 s falham, 0,3 s funciona.
- Se um quadro se perde, os seguintes caem por cima da mesma área (imagem escura ou misturada).
- Anunciar uma imagem nova logo depois do fim da anterior provoca uma **trava de ~34 s** (anúncios recusados). Espere **≥0,5 s** antes de cada anúncio.
- Envios seguidos de tela cheia, em média: 0,06 imagem por segundo. **Não serve para vídeo ou painel a cada segundo**, e desgasta a flash.

---

## 13. Ajustes

| Ajuste | Gravar | Ler | Notas |
|---|---|---|---|
| Perfil | `[5, n]` | `[133]` → byte 1 | ✅ trocar pisca o teclado. Luz, luz lateral e opções são globais |
| Debounce | `[17, 0, valor]` | `[145]` → byte 2 | ✅ máximo provável 10; de fábrica 3 (outro K86: 5); usuário: 1 |
| Sono | `[18, 0, 0, 0, 0, 0, 0, ck, BT_lo, BT_hi, 24_lo, 24_hi, profBT_lo, profBT_hi, prof24_lo, prof24_hi]` (segundos) | `[146]` → os mesmos 4 × u16 LE nos **bytes 1..8** | grava, mas **não tem efeito no cabo**. No Bluetooth: 1º = sono leve (luzes apagam, continua respondendo), 3º = sono profundo (desconecta). Ver §16. Limites do app para o K86: sono leve 60–3600 s, sono profundo 600–3600 s (o teclado aceitou 10 s nos testes). Padrão do app se a leitura falhar: 120/120/1680/1680. Usuário: 180/180/1620/1620 |
| Auto-OS | `[23, 0/1]` | `[151]` → byte 1 | ✅ aceito; efeito só num Mac |
| Taxa de envio | `[4, perfil, 1/2/4/8]` (1000/500/250/125 Hz) | `[132]` → byte 2 | ❌ **não muda nada** |

### Taxa no 2.4G (testado 13/11)
- O valor grava pelo receptor (`84 00 08` lido de volta), mas **também não tem efeito**: com 1000 Hz e com 125 Hz o histograma é igual.
- No 2.4G as teclas chegam em **degraus de ~6,7 ms** (picos em 0, 6–7, 13, 20, 27, 34 ms), ou seja, ~150 envios/s, fixo pelo rádio. No cabo os intervalos são contínuos (sem degraus). Capturas: `capturas/taxa/t24g_1000.txt`, `t24g_125.txt`.
- Para o app: não oferecer taxa de envio no K86; no 2.4G a latência extra é de até ~7 ms.

### Por que a taxa de envio não funciona
- Medição: a 1000 Hz, a 125 Hz e a 125 Hz depois de reconectar, os intervalos entre teclas tiveram a mesma distribuição (~1.400 eventos cada).
- Descritores USB: `bInterval = 1` (1 ms) nos três endpoints, sem mudar com a configuração.
- App novo: `setReportRate = async t => !1` (vazio) na classe do K86.
- App antigo: a tela de taxa só aparece para mouses.
- sharkfin: na família yc500, a taxa é "absent".
- Indício não confirmado: o teclado verifica as teclas a cada ~2 ms (cerca de 500 Hz na prática).

---

## 14. Avisos do teclado para o PC ✅

- **Canal:** coleção HID `vid_3151&pid_4015&mi_01&col05` (usage page FFFF, usage 1). Relatório de entrada de 4 bytes com report ID 5.
- Abrir com `GENERIC_READ` e ler com `ReadFile` bloqueante, numa thread. Convive com o app oficial.
- Script: `scripts/eventos.py`.

| Aviso | Significado |
|---|---|
| `05 03 01 09` / `05 03 00 09` | economia e ledOff ligados / desligados (Fn + ]) |
| `05 03 xx 01` | o byte 2 das opções mudou; xx = valor novo (ex.: Fn + Win: 03 trava, 02 destrava) |
| `05 04 mm 00` | efeito da luz principal mudou; mm = novo modo (Fn + \) |
| `05 05 vv 00` | velocidade da luz principal mudou; vv = velocidade bruta (Fn + ←/→) |
| `05 06 bb 00` | brilho da luz principal mudou; bb = 0–4 (Fn + ↑/↓) |
| `05 07 oo 00` | **cor** mudou, da luz principal (Fn + Enter) ou da lateral (Fn + V). O aviso não diz qual: releia 135 e 136 |
| `05 08 mm 00` | modo da luz lateral (Fn + C) |
| `05 09 vv 00` | velocidade da luz lateral (Fn + X), ciclo 0–3 |
| `05 0A bb 00` | brilho da luz lateral (Fn + Z), ciclo 0–4 |
| `05 0F 01 00` … `05 0F 00 00` | **início e fim de gravação na flash** (~0,2 s; ~1 s quando o PC grava a luz; ~2,6 s no reset). Use para saber quando é seguro mandar o próximo comando |
| `05 2C 00 00` | limpeza da tela concluída |
| `05 80 00 n` | tecla "abrir programa" n apertada |
| `05 01 nn 00` | perfil trocado pelo teclado (nn = novo perfil) ✅ 14/11 com a tecla `08 00 01 00`; a troca pelo PC não manda este aviso |
| `05 0D 00 00` | reset feito **pelo teclado** (Fn + Esc segurado) ✅; o reset pelo PC (cmd 2) não manda este aviso |
| `05 13 00 00` | sono 📄 (não acontece no cabo, nem foi visto no Bluetooth ou no 2.4G) |
| `05 03 xx 08` / `05 03 xx 00` / `05 03 xx 02` / `05 03 xx 04` | no app: troca de camada Fn / Win ↔ Mac / outros avisos de opção 📄 (só o `xx 01` e o `xx 09` foram vistos) |

---

## 15. Reset de fábrica (cmd 2) ✅

- Só manda um par `0F` de ~2,6 s; nenhum aviso próprio.
- **Muda:** a luz principal (`87 04 02 04 08 FF FF FF`), o debounce (3) e **apaga os desenhos de cor por tecla**.
- **Não muda:** mapa, camada Fn, macros, luz lateral, opções, sono, taxa, perfil, Auto-OS e a tela.
- **Pelo 2.4G (testado 13/11):** o reset **passa pelo receptor** (contrariando o sharkfin) e mudou também a **luz lateral** (`88 04 03 04 08 FF FF FF`), além da luz principal, do debounce e dos desenhos. Restaurado com `scripts/retrato_sem_fio.py` (retrato antes) + `scripts/restaurar_sem_fio.py`; a comparação final só diferia na lateral, corrigida em seguida.
- **Relógio (cmd 40) e luz animada por tecla (modo 66 + cmds 24/25) também funcionam pelo 2.4G** (2 quadros enviados em 2,9 s).

---

## 16. Sem fio (2.4G e Bluetooth), testado em 13/11/2026

### Chave atrás do teclado: **2.4G | USB | Bluetooth** (da esquerda para a direita)
- **USB:** só funciona com o cabo ligado. Sem cabo, o teclado fica parado.
- **2.4G e Bluetooth:** o cabo, se ligado, **só carrega**. O teclado não aparece como USB.

### Como reconhecer o modo (`scripts/sem_fio.py` → `modo()`, `scripts/monitor_conexao.py`)
| Modo | Sinal no Windows | Tempo para aparecer |
|---|---|---|
| Cabo | aparelho `3151:4015` presente (coleções mi_00, mi_01 col01–05, mi_02) | imediato |
| 2.4G | receptor `3151:4011` presente **e** `F7` byte 3 = 0 (teclado online) | ~1 s |
| Bluetooth | aparelho BLE `vid&023151_pid&4013` presente (6 coleções HID) | ~1 s |
| Receptor presente, teclado offline, nada mais | teclado dormindo (sono no 2.4G: 180 s), desligado ou chave em USB sem cabo | — |

Os aparelhos aparecem e somem na lista de HIDs do Windows. Releia a lista a cada consulta: `hidlist.caminhos()` foi corrigido para não guardar uma lista velha.

### Receptor 2.4G (`3151:4011`)
- Tem as mesmas coleções do teclado com cabo: comandos em `mi_02` (Feature de 65 bytes), avisos em `mi_01&col05`.
- **Comandos do próprio receptor** (BIT7; as respostas não repetem o comando):
  - `F7` = situação: `[resposta_pronta, bateria %, bateria mouse, teclado_offline (0 = online), mouse_offline, aceita_comando (1), destino, ...]`;
  - `F6 10` = mandar o próximo pacote ao teclado;
  - `FC` = liberar a resposta do teclado para leitura;
  - `FB` = estado do link.
- **Repasse ao teclado (testado ✅):**
  1. esperar o `F7` com byte 5 = 1;
  2. mandar `F6 10`;
  3. mandar o comando normal;
  4. esperar o `F7` com byte 0 = 1;
  5. mandar `FC`;
  6. ler a resposta. Conferir se o byte 0 da resposta é o próprio comando; senão, repetir.

  Cerca de **370 ms por leitura**. Lidos assim: versão, ID, luz, luz lateral, perfil, sono e tela.
- **Sono pelo receptor (testado ✅):** a gravação do sono **passa** pelo receptor, ao contrário do que diz o sharkfin. O 2º valor = sono leve do 2.4G (luzes apagam; continua online no F7 e responde), o 4º = sono profundo do 2.4G (F7 passa a teclado offline; os repasses voltam zerados). Uma tecla acorda. Fn + 1–4 não fazem nada no 2.4G (toque curto).
- Segundo o sharkfin, **não passam pelo receptor**: imagens da tela (confirmado), reset e gravação do sono (o sono e o reset passam; as imagens não). O app oficial desliga o envio de imagens no modo sem fio.
- **Bateria:** byte 1 do `F7`. A primeira leitura depois de reconectar vem 0, e as seguintes oscilam (89–100%). Ignore o 0 e faça uma média.
- Com o teclado offline, o repasse não responde.
- **Gravação pelo receptor (testado ✅):** igual ao repasse, mas sem os passos 4–6. Use o checksum próprio do comando: o cmd 8 (luz lateral) e o cmd 7 (luz principal) usam BIT8. A gravação aparece no teclado na hora, e a releitura confirma. Testado com a lateral vermelha e com a volta das duas luzes para branco.
- **Também testados pelo receptor ✅:** macro (gravar, ler e ligar à F12, que digitou "abc"), mapa de teclas e camada Fn (Fn + Esc virou "x"). Tudo foi restaurado depois. `sem_fio.Receptor()` tem a mesma interface `set`/`get` de `hid.Hid`, então `macro.py`, `teclas.py`, `fnlayer.py` etc. funcionam sem mudança. Logo depois de gravar, a primeira releitura pode vir velha: espere a gravação na flash terminar (aviso `0F 00`, ~1–2 s).
- **Tela pelo receptor ❌:** o anúncio `165` não é confirmado (resposta zerada). Mandando às cegas, cada pacote `37` leva ~108 ms (97 pacotes = 10,5 s), e a tela **trava em "100%"** sem mostrar a imagem (teste com imagem fixa pequena no espaço 2). Só destrava com a limpeza e o reenvio pelo cabo. **Tela só pelo cabo (ou imagem fixa pelo Bluetooth).**
- **Avisos pelo receptor (testado ✅):** chegam em `pid_4011&mi_01&col05`, no mesmo formato do cabo (`05 04 xx` modo, `05 03 xx 09` opções, `05 0F 01/00` gravação na flash), mas **cada aviso chega duplicado**, com cerca de 10 ms de diferença. O app precisa descartar a cópia. As gravações feitas pelo próprio PC também geram `05 0F`. `scripts/eventos.py` escolhe sozinho o cabo ou o receptor. Captura: `capturas/avisos/ev9_24g.txt`.
- ⚠️ **Dois programas no receptor ao mesmo tempo se atrapalham:** com o app oficial aberto, as leituras do `F7` pegaram respostas que eram dele. Feche o app oficial e o `iot_driver`.

### Bluetooth (`3151:4013`, BLE, nome "K86BT 5.0_1")
- 6 coleções HID: teclado, consumidor, sistema, teclado completo, mouse e **col06 do fabricante** (`page FF55`, `usage 0x0202`, **relatório 6**, entrada e saída de 66 bytes, sem Feature).
- **Bateria:** o Windows lê sozinho. Propriedade `{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2` do aparelho `BTHLE\DEV_...` (84% no teste). `{83DA6326-97A6-4088-9453-A1923F573B29} 15` = conectado.
- Serviços GATT: HID `1812`, bateria `180F`, informações `180A` e **`FFF0` do fabricante**.
- **Comandos (decifrados e testados ✅, `scripts/bt.py`):**
  - **Enviar:** relatório de saída na col06 (`HidD_SetOutputReport`, 66 bytes) = `[06, 55]` + **a mesma mensagem de 64 bytes do cabo**, com o checksum do próprio comando. Funciona sem o `iot_driver`.
  - **Resposta:** relatório de entrada `[06, 55]` + resposta igual à do cabo, em **20 a 50 ms**, bem mais rápido que o 2.4G. Ler com `ReadFile` numa thread, com handles separados para leitura e escrita.
  - Testado: leituras 128, 134, 135 e 136; gravação da luz lateral (cmd 8) e da luz principal (cmd 7), confirmadas no teclado.
  - **Durante uma gravação na flash** (entre os avisos `0F 01` e `0F 00`, cerca de 1 s), o teclado não responde às leituras. Espere o `0F 00` antes de ler.
  - Achado usando o `iot_driver` como oráculo (`scripts/bt_oraculo.py`). O `[6] + comando` sem o `55` volta com o primeiro byte trocado por `0x88` (cabeçalho inválido).
  - Ao abrir, o `iot_driver` lê o `8F`, que responde `8f 90 04 00 00 01 00 70` (ID 1168 + `01` = sem fio; o `70` é o checksum), e o `87`.
  - Também testados pelo Bluetooth ✅: macro (gravar, ler e ligar à F12, que digitou "abc"), mapa de teclas (cmd 19 e leitura 137) e camada Fn (cmd 16 e leitura 144; Fn + Esc virou "x"). Tudo foi restaurado depois.
  - **Tela pelo Bluetooth ✅, mas às cegas:** o teclado aceita o anúncio `165` (a tela mostra "carregando 0%"), mas **não devolve a confirmação `a5 01`**, e nenhuma resposta chega. Basta mandar o anúncio, esperar ~0,5 s e enviar os pacotes `37` sem esperar nada. Cada `HidD_SetOutputReport` leva ~23 ms (máx. 50), então 97 pacotes levaram 3,8 s. Uma tela cheia (~1160 pacotes) deve levar ~30–40 s, e um GIF grande não é prático (prefira o cabo). Testado com uma imagem fixa pequena no espaço 2 ("BT OK" em vermelho), que apareceu certinha.
  - **GIF pelo Bluetooth ⚠️ não recomendado:** um GIF de 5 quadros pequenos com 10 ms entre pacotes travou o Bluetooth por ~32 s no quadro 3, e os quadros 3–5 se perderam (a tela mostrou restos do GIF antigo). Com **3 s de pausa entre quadros**, os 5 passaram sem falha (~3,4 s por quadro), mas a tela ficou **presa em "100%"** (provavelmente por causa da tentativa interrompida antes). Só destravou com a limpeza (`172`) e o reenvio pelo cabo. Como não há confirmação, uma falha no meio só aparece olhando a tela. **No app: GIF só pelo cabo; pelo Bluetooth, no máximo uma imagem fixa.**
- **Avisos pelo Bluetooth (testado ✅):** chegam na mesma col06 como relatório `[06, 66]` + o mesmo aviso do cabo (`03` opções, `04` modo, `0F` gravação...). **Cada aviso chega duplicado**, como no 2.4G. Captura: `capturas/avisos/ev10_bt.txt`; escuta: `scripts/bt_avisos.py`.
- **Bateria do próprio teclado: cmd 131 ✅** → `83 %bateria modo_usb`. O byte 2 vale 1 com a chave em USB e 0 no Bluetooth (com ou sem cabo). No Bluetooth, o valor é sempre igual ao que o Windows mostra (60, 99, 82, 28%...). Funciona por qualquer caminho (cabo, receptor, Bluetooth). A interface do app não o usa, mas o `iot_driver` tem o nome oficial `GET_BATTERY 0x83`. Pelo cabo (chave em USB) a carga está sempre ligada, então o valor fica congelado como abaixo: só vale como indicação aproximada.
  - **Carregando, o valor fica congelado:** no 2.4G com o cabo ligado (tela e LED do teclado indicando carga), 131 e F7 ficaram em 20% por 5 min seguidos (`capturas/outros/bateria_24g_carregando.txt`). Nenhum byte de 131, 143 ou F7 indicou "carregando".
  - **Ao tirar o cabo o valor salta para ~100%** e cai ~1% a cada 9 s no começo, cada vez mais devagar (`capturas/outros/bateria_24g_sem_cabo.txt`); de novo nenhum outro byte mudou. A tela do teclado mostra o mesmo valor em 5 barras (cheia ao tirar o cabo, 4 barras logo depois). **O teclado não informa "carregando" ao PC.** No app: salto para ~100% = cabo saiu (mostrar "calculando"); valor parado por minutos = provavelmente carregando.
  - Observado em 13/11: ao tirar o cabo a leitura foi a 99% e caiu sem parar até 27% em ~35 min (1% a cada 10–40 s), com luz branca em brilho máximo e a tela com GIF. Ligar e desligar o cabo não causou salto. Não se sabe se é consumo real, bateria fraca ou estimativa por tensão. Gravações: `capturas/outros/bateria_*.txt`, script `scripts/bateria_monitor.py`.
- **ID e modo: cmd 143** → `8f 90 04 00 00 MM` (1168 = K86); `MM` = 1 sem fio (Bluetooth e 2.4G), 0 no cabo. É o que o app oficial lê ao conectar (`getCommonDeviceId`).
- **Sono no Bluetooth (testado ✅, `scripts/sono_*.py`, `acordar.py`):** `[18 ...] + 4 × u16 LE` em segundos = `[sono leve BT, sono leve 2.4G, sono profundo BT, sono profundo 2.4G]`. Grava pelo Bluetooth e vale na hora, mesmo carregando.
  - **Sono leve:** as luzes apagam; o teclado continua conectado e **responde normalmente** aos comandos, e os comandos **não** acendem as luzes. Não manda aviso ao dormir.
  - **Consultas do PC impedem o sono:** lendo a cada 2 s, as luzes nunca apagaram. O app não deve ficar consultando o teclado sem parar; use os avisos.
  - **Sono profundo:** o teclado **desconecta do Bluetooth** (as coleções HID somem e o Windows marca desconectado). Uma tecla reconecta em menos de 1 s, e ele já responde.
  - Uma vez, dormindo e ainda conectado, ele respondeu `06 88 <cmd>` (recusado) a cada pedido até alguém apertar uma tecla. Trate `88` como "dormindo; aperte uma tecla". Não reproduzido de propósito.
- **Fn + 1–4 no Bluetooth (testado ✅):** Fn + 1, 2 e 3 escolhem o **canal Bluetooth** (aparelho). Cada canal anuncia um nome próprio, `K86BT 5.0_1`, `_2` e `_3`. Um canal ainda não pareado pisca a tecla do número (2 = azul, 3 = verde) enquanto espera pareamento. Ao trocar de canal, o PC perde o teclado (as coleções somem em ~0,6 s), e ao voltar ao canal 1 ele reconecta (~15 s nos testes, contando o tempo de apertar). **Nenhum aviso** chega ao PC. Fn + 4 não fez nada no Bluetooth. Captura: `capturas/outros/fn1a4_bt.txt`.
  - Para o app: no Bluetooth, "desconectou" pode ser sono profundo ou troca de canal; pelos comandos não dá para distinguir. **Pelos anúncios BLE dá** (abaixo).
- **Anúncios BLE por canal (scan ativo, `scripts/ble_scan.py`, captura `capturas/outros/ble_scan_canais.txt`):** cada canal tem **endereço próprio** (os 3 primeiros bytes aparecem como `XX:XX:XX` neste repositório, para não expor o aparelho): canal 1 = `XX:XX:XX:EE:95:95` (este PC, na época; **depois do reset por Fn + Esc passou a `…EE:96:95`**, ver §10), canal 2 = `XX:XX:XX:EF:94:95`, canal 3 = `XX:XX:XX:F0:94:95` (o 4º byte = EE + canal − 1). Em modo de pareamento o teclado anuncia ~1×/s com o nome `K86BT 5.0_N`, o serviço HID `1812` e dados do fabricante `0x0006 = 03 00 80` (Microsoft Swift Pair). Ao voltar ao canal 1 (já pareado), apareceu **um anúncio sem nome** do endereço do canal 1 logo antes de reconectar: dá para identificar o canal pelo endereço mesmo sem nome. O Windows também guarda um `XXXXXXEE9495` (provável endereço antigo do canal 1).
  - **Canal pareado com outro aparelho (notebook no canal 2, captura `capturas/outros/ble_scan_pareado.txt`): nenhum anúncio visível**, nem com o notebook ligado (conectou nele) nem com o Bluetooth do notebook desligado (teclado procurando por ~35 s). O teclado usa anúncio direcionado ao aparelho pareado, e o Windows só repassa os direcionados a ele mesmo. Por isso o PC vê o anúncio do canal 1 (este PC) ao reconectar, mas não vê os dos outros canais.
- **Troca de canal como função de tecla (testado ✅):** a camada Fn de fábrica tem Fn+1 = `0E 00 00 00`, Fn+2 = `0E 00 01 00`, Fn+3 = `0E 00 02 00`, Fn+4 = `0E 00 05 00` (**hex `0E` = decimal 14**; não confundir com o hex `14`, que é DPI de mouse). O tipo `0E` = trocar conexão; o 3º byte = canal (5 = provavelmente 2.4G, sem efeito no Bluetooth). Gravado numa tecla comum pelo cmd 19 (Pause = `0E 00 01 00`, Scroll Lock = `0E 00 00 00`), a tecla sozinha troca de canal: foi para o notebook e voltou. **Não há comando para o PC trocar o canal**; só a tecla.
  - **Conclusão:** o scan só identifica o canal quando ele está **em modo de pareamento** (sem aparelho). Para onde o teclado foi, quando vai para um canal já pareado, o PC não consegue saber. No app: rótulos manuais por canal + canal deste PC pelo endereço/nome; o scan serve só para avisar "teclado em modo de pareamento no canal N".
- O app oficial novo lista o K86 Bluetooth (`ch`: pid 16403, `usage_page` 65365, `usage` 514, `ble: true`) e marca a conexão como "bt".

### Tabela completa da família (classe base do app novo, `dist/js/438d24dc.js`)
Nomes oficiais (decimal / hex): 2 SET_RESERT · 5 SET_PROFILE · 6 SET_KBOPTION · 7 SET_LEDPARAM · 8 SET_SLEDPARAM · 9 SET_KEYMATRIX · 11 SET_MACRO (antigo) · 12 SET_USERPIC · 16 SET_FN · 17 SET_DEBOUNCE · 18 SET_SLEEPTIME · 19 SET_KEYMATRIX_SIMPLE · 21 SET_FN_SIMPLE · 22 SET_MACRO · 23 SET_CMD_AUTOOSEN · 24 SET_USERGIFSTART · 25 SET_USERGIF · 27–30 magnetismo (teclados hall; o K86 não tem) · 34 SET_OLEDOPTION · 37 SETTFTLCDDATA · 39 SET_OLEDLUANGAGE · 40 SET_OLEDCLOCK · 41 SET_SCREEN_24BITDATA · **48 SET_OLEDBOOTLOADER** · **49 SET_OLEDBOOTSTART** · **50 SETTFTFLASHDATA** · **64 SET_MLEDBOOTLOADER** · **65 SET_MLEDBOOTSTART** · 101 SET_MULTI_MAGNETISM · 128 GET_REV · 133–137, 139, 140, 144–146, 151 (leituras já mapeadas) · 156–158 magnetismo · 165 GETTFTLCDDATA (anúncio da tela) · 169 GET_SCREEN_24BITDATA · **172 SET_FLASHCHIPERASSE** · 173 GETOLED_VERSION · 174 GETMLED_VERSION · **176 GET_OLEDBOOTLOADER** (o `b0 01` da varredura) · 177 GET_OLEDBOOTCHECKSUM · 178 GETTFTFLASHDATA · 192/193 MLED boot · 229 GET_MULTI_MAGNETISM.

**⚠️ Comandos de atualização (NUNCA mandar):**
- **`[127, 55, AA, 55, AA, 0, 0, ck]` = entra no bootloader do microcontrolador principal** (`boot_usb`): o teclado reaparece como aparelho "YZWBoot" e espera firmware (`[186, 192, ...]` início, blocos de 64 bytes, `[186, 194, ...]` fim com checksum).
- `[48, 55, AA, 55, AA]` = bootloader da tela; `49` início; blocos de 64; `177` checksum.
- `[64, 55, AA, 55, AA]` / `65` / `193` = bootloader do "MLED"; `50` / `178` = flash da tela TFT; `172` = apaga a flash da tela.
- O firmware vem do servidor do fabricante (`/get_fw_version` com `dev_id` 1168 e download do arquivo `firmwareFile.bin`, pulando os primeiros 64 KiB). O app só oferece atualização pelo cabo e só se a versão do servidor for maior. Há uma lista de aparelhos em modo de recuperação (`isBoot`, nomes "help…"), mas **não está claro se cobre o K86**: um teclado preso no bootloader pode não ter recuperação.
- O `iot_driver` também tem **atualização de firmware pelo Bluetooth** (`upgradeOTAGATT`, serviço "RY KB OTA"). A interface do app não usa isso para o K86. **Não usar.**

### Varredura de leituras desconhecidas (13/11, pelo cabo, `scripts/varredura.py`)
- Testados todos os comandos 128–255 ainda não conhecidos (91), exceto `A5`, `AC` e `F0–FF` (menos o `FD`). Retrato antes e depois: **nada mudou**; nenhum aviso. Resultado: `capturas/outros/varredura_leituras.txt`.
- **Só 3 responderam:**
  - `0x82` e `0x8D`: devolvem o próprio pedido (eco com o byte 1 e o checksum) — sem dados; provavelmente só confirmam (0x02 = reset, 0x0D = música).
  - `0xB0` (176) = **GET_OLEDBOOTLOADER** (nome oficial): sempre `b0 01`; o app só o usa durante a atualização da tela, para saber se o bootloader dela está pronto.
- Os outros 88 não respondem. **Não existe leitura escondida de canais/pareamento.**
- **Ordem real da velocidade da luz principal** (5 > 0 > 4 em rapidez?): pendente, ver §4.
- Comandos de gravação desconhecidos (0–127) **não** foram varridos: um comando de gravação desconhecido pode alterar a flash ou entrar no modo de atualização de firmware.

### Camadas Fn de Windows e de Mac (leitura `[144, camada, página]`)
- Camadas 0 e 1 são iguais (Windows); 2 e 3 são iguais (Mac). Diferenças na camada Mac: Fn+Win = nada (sem trava do Win), Fn+F3 = Ctrl+↑, Fn+F4 = consumer `0x2A0`, Fn+F5 = Ctrl+Cmd+Espaço, Fn+F6 = Cmd+Shift+3 (no Windows: Win+D, Win+Tab, …, Print Screen).
- O mapa normal é igual nos perfis 0–3 (92 teclas não vazias).

### Tabela oficial de comandos (achada no `iot_driver_v215.exe`)
Nomes internos do fabricante: `SET_REV 0x00`, `GET_REV 0x80`, `GET_INFOR 0x8F`, `SET_RESERT 0x02` (reset), `GET_BATTERY 0x83`, `SET/GET_REPORT 0x04/0x84`, `SET/GET_PROFILE 0x05/0x85`, `SET/GET_KBOPTION 0x06/0x86`, `SET/GET_LEDPARAM 0x07/0x87`, `SET/GET_SLEDPARAM 0x08/0x88`, `SET/GET_KEYMATRIX 0x09/0x89`, **`SET/GET_KEYENABLE 0x0A/0x8A`**, `SET/GET_MACRO 0x0B/0x8B`, `SET/GET_USERPIC 0x0C/0x8C`, `SET_AUDIO 0x0D`, `SET_WINDOS 0x0E`.
- **Não existe comando de canais/pareamento Bluetooth.** Nem o app nem o `iot_driver` têm algo assim; o PC não consegue saber o que está pareado nos canais 2 e 3.

## 17. Coisas que não funcionam ou não existem pelo cabo
- **Bateria:** pelo cabo (chave em USB) o cmd 131 responde, mas o teclado está sempre carregando, então o valor fica congelado (§16).
- **Sono** e **canais sem fio** (Fn + 1–4): só sem fio (ver §16).
- **Taxa de envio.**
- **Camada Fn tecla por tecla** (cmd 21): use o cmd 16.
- **Ler a imagem da tela.**
- Os bits de opções "Mac", 2, 5, 6 e 7.
- Efeitos de tela de relógio, CPU, sistema e clima (cmds 34, 42, 43, 171).

## 18. Pontos em aberto
- O efeito do bit 1 do byte 3 das opções (`0A 0D`) e de `0A 08` (Fn + Backspace): testados no Windows, sem nenhum efeito visível. Podem ser recursos de outros modelos.
- Em duas ocasiões, a página principal da tela virou o GIF sozinha. Em 14/11 aconteceu de novo depois de gravar uma imagem fixa, sem o app aberto, mas não se repetiu no teste seguinte (>3 min parada, com regravação da luz e com a limpeza). Causa desconhecida; sem impacto no app (basta reenviar a imagem desejada).
- O app oficial manda `FD` ao conectar (visto em capturas de outro K86). Não usamos e não fez falta.
- O modo música com áudio real.
- Comandos de gravação desconhecidos (0–127): não varridos de propósito (risco de apagar a flash ou entrar no bootloader).
- O desenho 3 original de cor por tecla foi perdido no reset (provavelmente estava vazio).

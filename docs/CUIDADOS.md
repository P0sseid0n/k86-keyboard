# Cuidados, limites e incidentes

## Comandos que nunca devem ser enviados
| Comando | Efeito |
|---|---|
| `7F 55 AA 55 AA` | entra no bootloader e **apaga o mapa de teclas** |
| 48, 49, 64, 65, 50, 186 (C0/C2), 176/177, 192/193, 178 | atualizações de firmware da tela, MLED e flash (o K86 não tem MLED) |
| 172 | apaga **todas** as imagens da tela. Funciona, mas só com intenção e com backup dos GIFs |
| 2 | reset de fábrica: apaga os desenhos de cor por tecla e muda a luz principal e o debounce (pelo 2.4G muda também a luz lateral) |

## Tela sem fio
- **GIF e imagens só pelo cabo.** Pelo 2.4G a tela trava em "100%"; pelo Bluetooth uma imagem fixa pequena funcionou às cegas, mas um GIF travou em "100%". Para destravar: limpeza (cmd 172) + reenvio pelo cabo (`scripts/gif_pausa.py`).

## A flash (memória do teclado) e as travadas
- Quase toda gravação vai para a flash: luz, luz lateral, opções, desenhos, mapa, macros e tela.
- Enquanto grava, o teclado manda `05 0F 01 00`; ao terminar, `05 0F 00 00`. **Espere o fim antes do próximo comando.**
- Várias mudanças de luz seguidas (10 em 75 s) fizeram o teclado **apagar e parar de digitar por 2–3 s**, sem cair o USB.
- Desenho por tecla a cada 1 s deixa o teclado quase sempre apagado e perdendo teclas. Use no máximo 1 a cada ~5 s.
- Ao gravar teclas uma a uma (cmd 19), espere 0,5 s entre gravações; com menos, as primeiras se perdem.
- Os canais ao vivo **não** gravam na flash e podem ser usados sem parar: cor da tela (cmd 14) e barras de música (cmd 13).

## Tela
- Ritmo seguro: **0,32 ms por pacote, 0,3 s entre quadros e ≥0,5 s antes de cada anúncio**.
- 0,27 ms é o limite: funcionou várias vezes, mas uma vez deixou uma listra branca num quadro.
- 0,21 ms perde pacotes, e a tela fica parada em "carregando X%".
- O teclado não avisa se a imagem chegou incompleta. Se um quadro se perder, os seguintes saem errados.
- Anunciar logo depois de outro envio causa uma trava de ~34 s (anúncios recusados).
- Envios de imagem sem parar desgastam a flash. A tela não serve para vídeo nem para painel atualizado a cada segundo.

### Incidente de 12/11/2026
- Depois de 30 imagens seguidas num teste de estresse, os GIFs passaram a vir com quadros quebrados.
- Depois de uma limpeza (cmd 172), o GIF de 104 quadros ficava branco.
- **Resolveu:** reconectar o teclado e reenviar devagar, no ritmo do app.
- A causa foi mapeada depois: a área de 64 KB de cada quadro é apagada antes da gravação, e a pausa entre quadros e antes do anúncio é obrigatória.

## Luz apagada que não volta
- Quase sempre é o **Fn + ]**, que liga juntos o `ledOff` e a economia de energia. Confira o cmd 134: bit 4 do byte 2 e o byte 4.
- O app oficial bloqueia os efeitos quando a economia está ligada e não mostra o motivo.

## Fn + Esc / Fn + Backspace
- ⚠️ **Fn + Esc segurado ~3–5 s = reset de fábrica pelo teclado** (testado em 13/11). As luzes apagam e voltam em arco-íris, e chega o aviso `05 0D`.
  - Muda a luz principal, a luz lateral e o debounce, e apaga os desenhos de cor por tecla (como o cmd 2).
  - **Apaga os pareamentos Bluetooth.** O canal 1 volta ao modo de pareamento com um **endereço novo**, e todos os aparelhos (PC, notebook) precisam remover o teclado e parear de novo.
  - Toque curto: nada.
  - Antes de qualquer teste perto do Esc, salve o retrato (`scripts/estado.py`). Para restaurar: `scripts/restaurar_sem_fio.py` ou os scripts de luz pelo cabo.
- **Fn + Backspace** (`0A 08`): nada, nem toque curto nem segurado ~5 s.

## Atualização de firmware
- O `iot_driver` tem atualização pelo cabo (bootloader `7F 55 AA 55 AA`) e **pelo Bluetooth** (`upgradeOTAGATT`, "RY KB OTA"). Não use nenhuma das duas: o firmware vem do servidor do fabricante, e não está claro se existe recuperação para o K86 se a atualização falhar.
- Não varrer comandos de gravação desconhecidos (0–127).
- Códigos de tecla `02 00 81/82/83 00` desligam, suspendem e acordam o PC. Só grave numa tecla com intenção.

## Antes de mexer em algo grande
Rode `scripts/estado.py <nome>` para salvar um retrato completo do teclado em `estado_<nome>.json`. Ele não inclui os desenhos 2 e 3 de cor por tecla nem as imagens da tela, que não podem ser lidos de volta.

# Scripts

Python 3 no Windows (`ctypes`, sem driver extra). Dependências em `scripts/requirements.txt` (`pip install -r scripts/requirements.txt`): Pillow para imagens, bleak para o scan BLE; capstone e pefile só para a engenharia reversa.

Os scripts de `scripts/` importam uns aos outros pela própria pasta. Rode-os a partir dela, por exemplo:

```
cd scripts
python estado.py backup1
python eventos.py 60 avisos.txt
```

A maioria fala com o teclado direto pelo USB (`hid.py`) e usa o `kb.pick()` só para descobrir o caminho do aparelho. O `kb.pick()` pede a lista ao `iot_driver` do app oficial, que precisa estar rodando. Sem o app, use `hidlist.caminhos()` e filtre por `pid_4015&mi_02`.

## Base
| Script | Função |
|---|---|
| `hid.py` | Classe `Hid(caminho)`: `set(msg64)` envia, `get()` lê (Feature reports de 65 bytes) |
| `hidlist.py` | Lista as coleções HID do teclado (usage page, tamanhos); `caminhos()` |
| `kb.py` | Cliente gRPC-web do `iot_driver` (127.0.0.1:3814): `pick()`, `send()`, `read()` |
| `tela_direta.py` | `ck()` (checksum BIT7), anúncio e envio de imagens pelo USB |
| `estado.py` | Retrato completo do teclado → `estado_<nome>.json` |
| `eventos.py` | Escuta os avisos do teclado (col05) e grava com o horário |
| `usbdesc.py` | Lê os descritores USB pelo hub: `python usbdesc.py "USB\ROOT_HUB30\..." <porta>` |

## Sem fio
| Script | Função |
|---|---|
| `sem_fio.py` | `modo()` → "cabo", "2.4G", "bluetooth", "receptor sem teclado" ou "nenhum"; `caminhos()`; `receptor_cmd()`; `status()` (F7: bateria, online); `repassar(d, cmd...)` manda um comando ao teclado pelo receptor (checksum BIT8 nos cmds 7/8, BIT7 no resto, via `ck_cmd`); `Receptor()` = adaptador com `set`/`get` igual ao `hid.Hid` (`set` levanta `TimeoutError` se o receptor não ficar pronto) |
| `monitor_conexao.py` | Vigia a cada 0,5 s e grava cada mudança de conexão: `monitor_conexao.py segundos arquivo` |
| `teste24_lateral.py` | Grava a luz lateral pelo receptor 2.4G e relê: `teste24_lateral.py r,g,b` |
| `retrato_sem_fio.py` / `restaurar_sem_fio.py` | Retrato completo (luzes, opções, sono, mapa, Fn, macros e os 3 desenhos) e restauração, por qualquer conexão (`sem_fio.conectar()`). **O retrato pisca as luzes** ao exibir cada desenho |
| `varredura.py` | Varre comandos de leitura desconhecidos (128–255) pelo cabo |
| `ble_scan.py` | Escuta anúncios BLE do teclado (só escuta): `ble_scan.py segundos arquivo [prefixo do endereço]` |
| `bateria_monitor.py` / `bateria_24g.py` | Grava a bateria ao longo do tempo (Bluetooth / 2.4G) |
| `sono_monitor.py`, `sono_passivo.py`, `sono_consulta.py`, `acordar.py`, `acordar_24g.py` | Testes de sono |
| `bt.py` | **Bluetooth**: classe `BT()` com `set(m64)` (envia `[06 55]` + mensagem) e `pedir(m64)` (devolve a resposta); `cb` recebe tudo que chega |
| `bt_avisos.py` | Escuta os avisos pelo Bluetooth: `bt_avisos.py segundos arquivo` |
| `bt_oraculo.py` | Usa o `iot_driver` como oráculo (foi assim que o formato foi achado) |
| `bt_teste.py` | Primeiro teste do canal Bluetooth (col06, relatório 6), com handles separados para leitura e escrita |

## Luz
| Script | Função |
|---|---|
| `reativa.py` | `luz()` (cmd 7, BIT8), `ler_luz()`, `cor_tela()` (cmd 14), `musica()` (cmd 13) |
| `onda.py` | Linha de comando: `onda.py modo opção_hex r,g,b duração`, gera barras de música sintéticas |
| `lateral.py` | `gravar()` / `ler()` da luz lateral (cmd 8 / 136) |
| `portecla.py` | Pinta teclas no desenho (cmd 20); `indice()` traduz HID → índice |
| `barra.py` | Desenho inteiro (cmd 12) em vários passos (teste de cadência) |
| `luzgif.py` | Luz animada por tecla (modo 66 + cmds 24/25) |

## Teclas, Fn e macros
| Script | Função |
|---|---|
| `teclas.py` | `gravar()` uma tecla (cmd 19, espera 0,5 s depois de cada uma), `ler_mapa()` (cmd 137), `tecla()`, `PADRAO` do botão giratório |
| `fnlayer.py` | `ler()` / `gravar()` da camada Fn (cmd 144 / 16) e `gravar_mapa()` do mapa inteiro (cmd 9) |
| `macro.py` | `codificar()`, `decodificar()`, `gravar()` (cmd 22) e `ler()` (cmd 139) |
| `opcoes.py` | `ler()`, `mostrar()` e `gravar()` das opções (cmd 6 / 134) |

## Tela
| Script | Função |
|---|---|
| `gif_pausa.py` | `enviar_gif(quadros, atraso, pausa, intervalo)`: **método validado**. O padrão já é o seguro: `intervalo=0.00032` e `pausa=0.3` |
| `imgfixa.py` | Grava uma imagem fixa num espaço (0, 2, 3 ou 4) |
| `tela.py` | Envio pelo `iot_driver`, mais `quadros_gif()`, `bbox()` e `rgb565_colunas()` |
| `restaurar_tela.py` | Limpa a tela (172) e reenvia o pato pelo cabo no ritmo seguro (~2 min no total). Recuperação rápida da tela |
| `luz_teste.py` | `luz_teste.py modo vel brilho opção R G B` grava a luz principal e relê; sem argumentos volta ao branco do usuário |
| `pato_como_app.py` | Reenvia o pato pelo `iot_driver`, devagar (~23 min). É o método de recuperação do incidente |
| `diag.py` | GIF de diagnóstico com 10 quadros numerados |

## Medições e testes
| Script | Função |
|---|---|
| `captura.py` | Registra as teclas recebidas pelo Windows (gancho de baixo nível) |
| `taxa_cap.py` / `taxa_an.py` | Medição da taxa de envio real (horário de cada tecla + histograma) |
| `macro_ler.py`, `macro_ler2.py`, `macro_t1.py`, `ler_fn_auto.py` | Testes pontuais de macro, camada Fn e Auto-OS |

## Engenharia reversa (`scripts/engenharia_reversa/`)
- `re_*.py`, `ext.py`, `find.py`, `mfind.py`: busca e desmontagem no bundle do app e no `iot_driver`.
- `ext.py nome` extrai uma classe do bundle do app oficial antigo para `nome.js` (as do K86: `kO`, `kS`, `uS`, `S_`, `U_`, `JS`, `BS`, `yte`, `dxt`).
- O código extraído (`*.js`) e as desmontagens (`*.asm`) são do app oficial e **não vão para o repositório** (`.gitignore`): gere-os localmente com o app instalado.

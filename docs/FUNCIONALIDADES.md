# Funcionalidades para o app próprio

Tudo o que o K86 permite pelo cabo, comparado com o app oficial (Attack Shark Driver V2.1.48 e V3.1.12). Os detalhes técnicos de cada item estão em `PROTOCOLO.md`.

## 1. O que o app oficial não faz no K86

| Funcionalidade | App oficial | App próprio |
|---|---|---|
| Personalizar a **camada Fn** (126 combinações Fn + tecla) | Tem a opção, mas grava pelo cmd 21, que o K86 ignora | Cmd 16 (testado ✅) |
| **Luz animada por tecla** (cada tecla com sua cor, quadro a quadro) | Não oferece para o K86 | Modo 66 + cmds 24/25 ✅ |
| **Luz lateral** (modo, cor, velocidade, brilho) | Não mostra para o K86 | Cmd 8 ✅ |
| **Música com o áudio real do PC** | No teste, não reagiu ao som | Captura do áudio + cmd 13 |
| **Acompanhar os atalhos Fn** | Fica desatualizado (por isso as "luzes que não mudavam") | Avisos em tempo real (col05) ✅ |
| **Mostrar e desfazer o estado ledOff/economia** | Não mostra | Opções byte 2 bit 4 + byte 4 |
| **Envio de GIF para a tela** | ~12,5 s por quadro (pato: ~20 min) | ~0,9 s por quadro (pato: ~1,5 min) |
| **Backup e restauração completos** | Não | Retrato do teclado inteiro (`estado.py`) |
| **Aplicar um perfil inteiro de teclas** | Tecla por tecla | Cmd 9, 1,3 s |

## 2. O teclado comandando o PC (o maior diferencial)

- Qualquer tecla, qualquer Fn + tecla ou o botão giratório pode receber o código `06 80 00 n`. Ao apertar, o teclado manda o aviso `05 80 00 n` ao PC, e o app executa a ação que quiser.
- Também dá para usar F13–F24 (`00 00 68..73 00`), que o Windows recebe como teclas comuns e o app pode capturar.
- Ideias:
  - **MultiLink:** escolher o link (Fn + 1/2/3), ligar ou desligar o balanceamento, girar o botão para trocar de link;
  - trocar a saída de áudio, mutar o microfone, abrir projetos, rodar scripts;
  - botão giratório: volume por programa, zoom, rolagem, troca de janela.

## 3. O teclado mostrando o estado do PC

| Canal | O que mostra | Atualização | Grava na flash? |
|---|---|---|---|
| **Barras de música** (modo 20/22 + cmd 13) | 32 colunas de 0 a 6, como um gráfico: tráfego por link do MultiLink, CPU/GPU, volume | a cada 40 ms | Não ✅ |
| **Cor da tela** (modo 21 + cmd 14) | teclado inteiro numa cor: verde = tudo bem, amarelo = um link caído, vermelho = sem internet | a cada 40 ms | Não ✅ |
| **Tela** (imagem) | página de status: links, ping, hora | de minuto em minuto, ou quando algo mudar | Sim (com moderação) |
| **Desenho por tecla** (cmd 12) | teclas acesas por categoria | no máximo a cada ~5 s | Sim (não usar ao vivo) |

## 4. Mais rápido e mais confiável
- Fala direto com o USB: sem Electron, sem `iot_driver`, sem nuvem e sem o ciclo de "atualizar driver".
- Espera o aviso `0F 00` (gravação concluída) antes do próximo comando, evitando as travadas de 2 a 3 s.
- Acerta o relógio da tela automaticamente (cmd 40).
- Galeria de GIFs e imagens para a tela, com troca rápida.
- Macros: 50 espaços, 3 modos, editor visual.

## 5. Automação
- **Perfis por programa:** trocar luz, tela e atalhos quando um jogo ou programa entra em foco. Não vi isso no código do app oficial.
- Restaurar o estado depois de um reset ou de um Fn + ] acidental.

## 6. O que não prometer
- Luz por tecla **ao vivo**: cada mudança grava na flash e pisca o teclado.
- **Vídeo** na tela: cada imagem grava na flash; no máximo cerca de 1 imagem por segundo, e com desgaste.
- **Taxa de envio, bateria, sono e canais sem fio:** não funcionam no cabo.

## 7. Ordem sugerida de desenvolvimento
1. **Base:** conexão USB direta (MI_02), escuta dos avisos (col05), fila de comandos que respeita o `0F`, backup e restauração.
2. **Camada Fn, botão giratório e ações no PC**, com integração ao MultiLink.
3. **Status ao vivo:** barras e cor da tela com dados do MultiLink e do PC.
4. **Tela:** galeria de GIFs, página de status e relógio.
5. **Luz:** luz principal, luz lateral, desenhos por tecla, luz animada por tecla e música com áudio real.
6. **Macros** e **perfis por programa**.

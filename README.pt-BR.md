# numapilot

[![CI](https://github.com/lucasfracaro/numapilot/actions/workflows/ci.yml/badge.svg)](https://github.com/lucasfracaro/numapilot/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/lucasfracaro/numapilot?label=vers%C3%A3o)](https://github.com/lucasfracaro/numapilot/releases/latest)
[![Licença MIT](https://img.shields.io/badge/licen%C3%A7a-MIT-blue)](LICENSE)
![Linux](https://img.shields.io/badge/Linux-CachyOS%20%2F%20Arch-1793d1?logo=archlinux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)

[English](README.md) · **Português**

[Instalar](#instalar) · [Capturas](#capturas) · [Interface](#a-interface-aba-por-aba) ·
[Linha de comando](#linha-de-comando) · [Notebook](#notebook) · [BC-250](#bc-250-e-bc-160) ·
[Novidades](CHANGELOG.md)

Gerenciador de hardware e programas para Linux (feito no CachyOS): **um app só para controlar
processador, memória, placas de vídeo, programas, serviços e o que abre com o sistema**, em
qualquer PC: de um servidor com 2 processadores e placas de IA a um notebook gamer ou uma BC-250.

Ele descobre o hardware e mostra só o que faz sentido para ele. Começou escolhendo **qual
processador (socket NUMA), qual memória e qual GPU** cada programa usa num servidor com
2× Xeon e 2× MI50, e cresceu para o resto do PC: ventoinhas, potência, undervolt, modos de
energia, saúde do hardware, inicialização e serviços (como o gerenciador de tarefas do Windows ou
o Mission Center), IA local, jogos e vários PCs num painel só.

![Aba Programas](docs/interface.png)

## Capturas

| | |
|---|---|
| [![Placas de vídeo](docs/gpus.png)](#placas-de-vídeo) **Placas de vídeo**: histórico, curva da ventoinha, clock e voltagem | [![Mapa e medições](docs/mapa.png)](#mapa-e-medições) **Mapa e medições**: cada thread, temperatura, disco e rede |
| [![Máquina](docs/maquina.png)](#máquina) **Máquina**: modos, energia em kWh, saúde, processadores | [![Notebook](docs/nvidia.png)](#notebook) **Notebook**: bateria, NVIDIA só quando precisar, telas |
| [![Inicialização](docs/inicializacao.png)](#inicialização) **Inicialização**: o que abre com o sistema | [![Serviços](docs/servicos.png)](#serviços) **Serviços**: systemd com estado, memória e log |
| [![Ajustar programa](docs/editor.png)](#programas) **Ajustar…**: processador, memória e placa por programa | [![BC-250](docs/bc250.png)](#bc-250-e-bc-160) **BC-250**: programas da comunidade, CUs, memória da GPU |

## O que ele faz

| Área | Destaques |
|---|---|
| **Programas** | tabela no estilo de um gerenciador de tarefas (CPU, memória, disco, GPU e memória da GPU por programa, ordenar, buscar), Encerrar/Forçar parada protegidos, e por programa: processador, núcleos, memória, prioridade e placa de vídeo |
| **Apps instalados** | tudo o que está instalado, de todas as fontes (pacotes, AUR, Flatpak, Snap, AppImage, Steam, npm, pipx, cargo), pelo nome do menu, uma linha por app mesmo com duas fontes, busca, remoção do jeito certo para cada fonte e manutenção do sistema |
| **Inicialização** | tudo que abre no login e no boot (programas, serviços, restauração de sessão do KDE): ligar, desligar, remover e adicionar (programa, AppImage, script ou comando) |
| **Serviços** | todos os serviços do systemd com estado e memória: iniciar, parar, reiniciar e ver o log |
| **Placas de vídeo** | temperaturas, ventoinha (curva ou fixa), limite de potência, clock/voltagem (OverDrive da AMD, curva da NVIDIA), **undervolt automático** com teste de carga, histórico, Resizable BAR, driver NVIDIA |
| **Máquina** | modos de um clique (Jogo, IA, Silencioso), governor/frequências/uncore/potência por socket, latência baixa em jogos, memória (NUMA, THP, hugepages), sched_ext, ventoinhas da placa-mãe, mitigações e parâmetros do kernel, notebook (bateria, NVIDIA híbrida, ryzenadj, Acer), energia em kWh e R$, saúde (SMART, ECC, bateria) |
| **Mapa e medições** | uso de cada thread no último minuto, temperatura, memória por socket, **discos e rede**, latência e banda entre sockets |
| **IA e laboratório** | servidor llama.cpp com API da OpenAI e otimizador de tokens/s; Jupyter, VS Code e PyTorch em container; ROCm da comunidade para MI50 com atualização validada e volta automática |
| **Jogos** | Steam com um clique, GPU certa por jogo, gamescope, **upscaling** (FSR 4, OptiScaler), otimizador de FPS, Lossless Scaling, VM Windows com placa própria |
| **Vários PCs** | painel no celular, todos os PCs num painel, Wake-on-LAN, perfis compartilhados, backup diário, avisos no celular (ntfy), Sunshine/Moonlight |
| **Diagnóstico** | `numapilot doctor`, `numapilot selftest`, aba Testes com roteiro por máquina, registros |

## PCs testados

| PC | Processador | Placas de vídeo | Situação |
|---|---|---|---|
| Servidor | 2× Xeon E5-2696 v4 (2 sockets, 88 threads) | 2× MI50 (gfx906) + RX 470 | onde tudo começou |
| Notebook Acer Nitro 5 AN515-46 | Ryzen 7 6800H | Radeon 680M + RTX 3070 Ti Laptop | autoteste e roteiro à mão |
| BC-250 | APU AMD (Cyan Skillfish), 6 ou 8 núcleos | GPU integrada (24 ou 40 CUs) | autoteste |
| PC CC150 | Intel CC150 | RX 9060 XT (RDNA 4) | autoteste e doctor sem avisos |
| PC | i7-5775C | BC-160 | a testar |

Funciona em qualquer Arch/CachyOS; outras distros devem funcionar compilando, mas o instalador
usa o pacman.

## Instalar

**Binários prontos** (recomendado): baixe o `.tar.gz` da
[última release](https://github.com/lucasfracaro/numapilot/releases/latest).

```bash
tar xzf numapilot-*-x86_64-linux.tar.gz && cd numapilot-*-x86_64-linux
./install.sh
```

**Do código** (para atualizar com `git pull` depois):

```bash
sudo pacman -S --needed rust git
mkdir -p ~/Projetos && cd ~/Projetos
git clone https://github.com/lucasfracaro/numapilot && cd numapilot
./install.sh
```

O instalador confere tudo antes (pacotes, cgroups v2, NUMA, driver, `/dev/kfd`, grupos `render` e
`video`, módulo do uncore), instala o que falta pelo pacman (os opcionais ele pergunta, explicando
para que serve cada um, e oferece os do AUR pelo paru/yay), compila (ou usa os binários prontos),
instala em `/usr/local/bin`, ativa o serviço e termina com o `numapilot doctor`. Abra
**numapilot** no menu.

| Comando | O que faz |
|---|---|
| `./install.sh --check` | só mostra o que falta, sem mudar nada |
| `./install.sh --yes` | instala tudo sem perguntar |
| `./install.sh --minimal` | só o obrigatório |
| `./install.sh --restore ARQUIVO` | instala e restaura um backup |
| `./uninstall.sh` | remove |

Rode o instalador num **terminal normal** (Konsole). Terminais dentro de outros programas podem
bloquear o `sudo` ("sem novos privilégios").

**Pelo pacman:** `packaging/arch/PKGBUILD` gera o `numapilot-git` (`cd packaging/arch && makepkg -si`
e `sudo systemctl enable --now numapilot`); a versão estável fica em `packaging/arch/release/`.

**Na BIOS** (servidor com 2 processadores): NUMA ligado / "Node Interleaving" desligado. Se o
`numapilot topo` mostrar só 1 nó com 2 sockets, ele avisa.

**Antes de formatar:** `numapilot backup` (ou Configurações → Fazer backup) guarda num `.tar.gz` os
perfis, os ajustes da máquina, das ventoinhas e das GPUs (inclusive undervolt), o OverDrive, os
parâmetros do kernel, o laboratório, o servidor de IA e o otimizador de FPS. Depois:
`./install.sh --restore numapilot-backup-DATA.tar.gz`. Modelos `.gguf` e `~/lab` são seus dados:
copie à parte.

## Atualizar (e vários PCs no mesmo código)

```bash
numapilot self-update        # commit instalado, o que falta da pasta e do GitHub
numapilot self-update run    # git pull + ./install.sh --yes (pede a senha)
numapilot selftest          # confirma que nada quebrou nesta máquina
```

Também por Configurações → **Atualizar o numapilot**. Instalado pelo pacote, ele atualiza pelo
pacman/paru.

Quem mexe no código em vários PCs: a `main` do GitHub é a referência. Antes de mexer,
`git pull --ff-only`; depois, rode o mesmo que a CI, commit e push na hora (não deixe commit só
local). Cada recurso depende do hardware detectado, então uma correção num PC não quebra os outros;
rode o `selftest` neles depois de atualizar.

```bash
cargo fmt --check && cargo test --release \
  && cargo clippy --release --all-targets -- -D clippy::correctness -D clippy::suspicious \
  && cargo build --release --no-default-features
shellcheck -S warning install.sh uninstall.sh packaging/gfx906-rocm container/lab-start packaging/arch/numapilot.install
git pull --rebase && git push
```

Para dar push de um PC novo: `sudo pacman -S github-cli` e `gh auth login`. Cada tag `vX.Y.Z` gera
uma release com os binários prontos (`.github/workflows/release.yml`).

## A interface, aba por aba

O serviço `numapilot` (root) aplica tudo; a interface (`numapilot-gui`) e a linha de comando falam
com ele. Se o serviço parar, o que ele mudou volta ao que era. Comandos demorados rodam numa janela
com a saída ao vivo, sem travar a interface. Temas claro e escuro; ícone na bandeja com
temperaturas e atalhos (`numapilot-gui --tray`, ou Configurações).

As capturas de Programas, Inicialização, Serviços e Mapa são do PC CC150. As de Placas de vídeo,
Máquina, Ajustar…, notebook e BC-250 usam hardware simulado com valores de exemplo
(`tools/capturas`), para mostrar cada tipo de máquina.

### Programas

**Buscar app instalado…** lista tudo o que está instalado (menu do KDE, Flatpak, Snap, jogos da
Steam, AppImages) para ajustar processador, memória e placa sem precisar abrir o programa antes:

![Buscar app instalado](docs/buscar-app.png)

Se um programa estiver numa placa diferente da escolhida, a coluna Placa avisa (≠). Para conferir
a escolha: botão "Testar a escolha desta placa" em Placas de vídeo, ou `numapilot gpu-test`.


Tabela no estilo de um gerenciador de tarefas, com os programas agrupados (jogos da Steam pelo
AppId) em **Aplicativos** e **Sessão e sistema**:

- colunas **Nome, PID, CPU, Memória, Disco, GPU, Memória da GPU e Placa**, com o total no cabeçalho.
  Clique no título para ordenar. CPU = % da máquina; memória = PSS (o que é dividido entre
  processos conta uma vez); disco = leitura + escrita agora; GPU e memória da GPU pelo `fdinfo` do
  DRM (amdgpu, Intel, NVIDIA com driver novo);
- a seta (ou dois cliques) abre os processos do programa e os controles: **Processador**
  (automático, socket da GPU, um socket ou os dois; vale na hora), **Placa de vídeo** (vale ao abrir:
  **Reabrir**, **Usar no menu** ou a opção da Steam; salvar a escolha da placa também faz os atalhos
  do próprio programa no menu e na área de trabalho abrirem pelo numapilot, com **Desfazer**, e
  `numapilot profile shortcuts CHAVE` lista eles), **Lossless Scaling**, **Ajustar…** e
  **Abrir ao iniciar**;
- **Encerrar** (SIGTERM) e **Forçar parada** (SIGKILL, com confirmação) só para programas seus da
  sessão; nunca o kernel, o sistema, outros usuários, a sessão gráfica ou o próprio numapilot;
- **Buscar** por nome ou PID, **Só os meus**, menu **Steam** (aplicar em todos os jogos).

**Ajustar…** (também em Escolhas salvas) é o controle fino de um programa:

| Opção | O que faz | Quando vale |
|---|---|---|
| Processadores | socket 0, 1, os dois ou o da GPU | na hora |
| Núcleos | N CPUs, com ou sem hyper-threading, ou escolhidos no mapa | na hora |
| O programa enxerga | só os núcleos liberados (`WINE_CPU_TOPOLOGY` no Proton, `OMP/MKL/…_NUM_THREADS`, `GOMAXPROCS`, .NET, Java); com a memória presa a um socket, um limite de memória do tamanho dele (programas que leem o cgroup contam só essa RAM; o `/proc/meminfo` continua mostrando a máquina toda) | ao abrir |
| Memória | só do socket, preferir a local, intercalar ou livre; limite em GB | na hora |
| Prioridade, núcleos exclusivos, baixa latência | CPU/disco, núcleos só dele, sem estados de economia profundos e com o clock cheio | na hora |
| Placa de vídeo, perfil de energia da GPU, modo da máquina | GPU e uso (jogo/IA), 3D/computação/VR, Jogo/IA/Silencioso enquanto ele roda | ao abrir |
| gamescope, upscaling, otimizar FPS | veja [Jogos](#jogos) | ao abrir |

Perfis prontos: **Jogo**, **IA**, **Renderização**, **Silencioso**. Uma prévia mostra o que vai
acontecer. Por baixo, um cgroup por programa em `numapilot.slice` (criado pelo systemd). As escolhas
ficam em `/var/lib/numapilot/profiles.json` (`numapilot profile list|set|rm`).

![Editor de programa](docs/editor.png)

### Apps instalados

Tudo o que está instalado no PC, pelo nome que aparece no menu ("Visual Studio Code", não `code`
nem `visual-studio-code-bin`): atalhos do menu de pacotes, AUR, Flatpak, Snap e AppImages (também
os soltos em qualquer lugar da pasta pessoal ou em /opt), programas exportados de containers
distrobox, jogos da Steam, do Heroic (Epic, GOG, Amazon), do Lutris, do Hydra e do Quiver Launcher, Bottles e, dobradas, as
ferramentas sem atalho no menu (pacotes instalados de propósito, npm, pipx, uv, pip --user, cargo,
containers, programas da comunidade). O mesmo app por duas fontes (pacman e Flatpak) é uma linha só com
as duas. A busca cobre os nomes nos dois idiomas, descrições, palavras-chave, nomes de pacote e ids;
filtro por fonte e ordem por tamanho. A lista da última leitura aparece na hora
(`~/.cache/numapilot/installed.json`) e é atualizada em segundo plano. A aba Programas também mostra
os programas abertos pelo nome do menu.

- **Remover…**: do jeito certo para a fonte escolhida (como em Inicialização → Desinstalar, mais
  `snap remove` e a desinstalação da própria Steam), num terminal. Não deixa para pacotes do
  sistema, o próprio numapilot e "provedores" ainda em uso: `flatpak` com apps Flatpak instalados,
  `snapd` com snaps, e o único ajudante do AUR (paru/yay) enquanto houver pacotes do AUR.
- **Manutenção**: trava do pacman esquecida depois de uma queda (**Tirar a trava**, conferindo de
  novo antes), reinício pendente depois de atualizar o kernel (os módulos do kernel em uso sumiram),
  pacotes que nada usa mais (`pacman -Rns` no terminal: o pacman lista e pergunta), runtimes do
Flatpak que nenhum app usa (`flatpak uninstall --unused`, o Flatpak pergunta), atualização do
  Flatpak por instalação (um remoto quebrado não para o resto), atalhos do menu de programas
  removidos (conservador: Flatpak/Snap desinstalado ou arquivo que sumiu; AppImage renomeado por uma
  atualização fica) e dados de apps Flatpak desinstalados em `~/.var/app` (pergunta duas vezes). O
  `numapilot doctor` mostra os mesmos achados. Ideias tiradas do
  [Linux Toys](https://github.com/psygreg/linuxtoys) (nenhum código copiado); nunca roda
  `--noconfirm` nem `--overwrite`.

```bash
numapilot apps                       # apps e jogos (--all: também as ferramentas; --json)
numapilot apps list navegador        # busca
numapilot apps show firefox
numapilot apps remove firefox --source Flatpak
numapilot apps upkeep                # trava, reinício, pacotes órfãos, atalhos, dados do Flatpak
numapilot apps upkeep orphans|runtimes|flatpak|unlock
numapilot apps orphans --clean       # atalhos do menu de programas removidos
numapilot apps leftovers --clean     # dados de apps Flatpak desinstalados
```

### Inicialização

Tudo que abre quando o sistema liga, como no Windows, com o que está rodando e a memória:
**programas no login** (autostart do usuário e do sistema, "reabrir o que estava aberto" do KDE),
**serviços do usuário**, **serviços do sistema (boot)** e **componentes da sessão**.

- Ligar/desligar vale para o próximo login ou boot e é reversível: no autostart do sistema o
  numapilot cria uma cópia em `~/.config/autostart` que só esconde (ligar apaga a cópia); serviços
  do usuário usam `disable` (ou `mask`, quando o pacote liga para todos); serviços do sistema pedem
  a senha. O essencial (Plasma, polkit, rede, login, numapilot) não desliga.
- **+ Adicionar**: programa instalado (busca no menu), programa aberto agora, arquivo (AppImage,
  `.sh`, binário) ou comando, com espera opcional antes de abrir. **Remover** apaga o que você criou.
- **Detalhes**: de onde o item vem — o arquivo que faz abrir (e o pacote dono dele), o programa de
  verdade (o script, quando é `node script.js` ou `python x.py`), a **origem** (pacote do repositório
  ou do AUR, Flatpak, npm, pipx, cargo, programa da comunidade, AppImage ou arquivo instalado à mão),
  descrição, tamanho, pasta do programa e pastas de configuração, com **Abrir pasta**, **Ver na aba
  Programas** e o log (serviços).
- **Desinstalar…**: do jeito certo para cada origem (`pacman -Rns`, `flatpak uninstall`,
  `npm uninstall -g`, `pipx uninstall`, `cargo uninstall` ou apagar os arquivos), parando o serviço e
  apagando o arquivo de inicialização que ficaria para trás; opcionalmente também as configurações e
  a pasta do programa. Mostra antes o que vai fazer e roda num terminal (o pacman ainda pede
  confirmação). Não deixa para pacotes do sistema nem para o próprio numapilot.

```bash
numapilot startup                                        # lista
numapilot startup off xdg:steam.desktop                 # on / off / remove
numapilot startup app zapzap                             # programa instalado
numapilot startup file ~/Apps/Programa.AppImage --delay 10
numapilot startup source user:openclaw-gateway.service     # de onde vem
numapilot startup uninstall user:openclaw-gateway.service --config
numapilot startup command "IA local" "numapilot run --gpu compute -- llama-server -m modelo.gguf"
```

![Inicialização](docs/inicializacao.png)

### Serviços

Todos os serviços do systemd, **do sistema** ou **do usuário**, com estado (rodando, parado, com
falha), se abrem no boot e memória; filtros Rodando, Parados, Com falha e Todos; **Iniciar**,
**Parar**, **Reiniciar** (os do sistema pedem a senha) e **Log** (journal). Os essenciais não param.

```bash
numapilot services --running            # ou --falhas, --usuario
numapilot services restart docker
numapilot services log docker -n 100
```

![Serviços](docs/servicos.png)

### Mapa e medições

Uso de cada thread no último minuto (ou o mapa de núcleos por socket, com quem está preso a cada
um), temperatura do processador, **discos** (leitura, escrita, % ativo) e **rede** (download,
upload) com o último minuto, memória e governador por socket, alocações no outro socket, e a
**latência e banda** medidas entre os sockets (`numapilot bench` ou **Medir agora**).

![Mapa e medições](docs/mapa.png)

### Placas de vídeo

Para cada placa: temperaturas (borda, hotspot, memória), uso, VRAM, histórico de 1 h/6 h/24 h,
link PCIe e Resizable BAR.

- **Ventoinha**: automático da placa, **curva** (temperatura → %) ou **fixa**; nas RDNA 3/4 usa a
  curva gravada no firmware. A 95 °C vai a 100% em qualquer modo.
- **Potência**: limite em W dentro do mínimo e máximo da placa; **economia quando parada**.
- **Clock e voltagem**: curva de 3 pontos (MI50/Vega 20, RDNA 1), **deslocamento de voltagem**
  (RDNA 2, 3 e 4) ou, na NVIDIA, clock travado + deslocamento da curva pela NVML.
- **OverDrive** (AMD, necessário para clock/voltagem e para a ventoinha das RDNA 3/4): botão na
  aba ou `sudo numapilot boot overdrive on`. Grava `ppfeaturemask` em `/etc/modprobe.d` (sobrevive
  a atualizações do kernel) e refaz a imagem de boot; reinicie.
- **Undervolt automático** (**Achar o undervolt sozinho** ou `numapilot undervolt GPU`): desce a
  voltagem (AMD, passos de 10 mV) ou sobe a curva com o clock travado (NVIDIA), com 1 min de carga
  (`vkmark`/`glmark2`) por passo; falha se o teste cair ou o kernel registrar reset da GPU. Volta um
  passo de margem, confirma por 2 min e grava. Se o PC travar, volta com o último valor bom.
- **Driver NVIDIA**: qual série serve, o que está instalado e os botões **Instalar driver oficial**
  e **Atualizar** (`chwd` do CachyOS; `numapilot driver status|install|update`).
- **Placas da comunidade** (BC-250, BC-160): veja [BC-250 e BC-160](#bc-250-e-bc-160).
- Alerta na bandeja (e no celular) quando uma GPU passa de 90 °C.

![Placas de vídeo](docs/gpus.png)

### Máquina

- **Modos de um clique** (`numapilot machine mode game|ai|quiet|normal`): *Jogo* (socket da
  placa em `performance`, uncore no máximo, sem balanceamento NUMA, LAVD em modo jogo), *IA* (os dois
  sockets em `performance`, THP `always`), *Silencioso* (sem turbo, economia, potência limitada).
  Automáticos **por programa** (enquanto ele roda) e **por horário**; no notebook, por tomada/bateria.
- **Por socket**: governor, viés de energia (EPB/EPP), frequência mínima e máxima, **uncore** e
  **limite de potência** (RAPL, PL2), com consumo e temperatura ao vivo.
- **Memória**: balanceamento NUMA, `zone_reclaim`, THP, hugepages por socket. **sched_ext** pelo
  `scxctl`.
- **Ventoinhas da placa-mãe** (nct67xx, it87...) em automático, curva ou fixa; IPMI em servidores.
- **Mitigações do processador** uma a uma (só as que afetam o seu), com risco e ganho; e
  **parâmetros do kernel** sem editar o bootloader à mão (Limine, systemd-boot, GRUB, rEFInd; com
  backup; `sudo numapilot boot cmdline apply +pci=realloc`). Valem depois de reiniciar.
- **Energia**: potência agora, kWh e custo do dia e do mês.
- **Saúde do hardware**: SMART dos discos, ECC (EDAC), erros das placas com ECC, desgaste da bateria.
- **Ligar pela rede** (Wake-on-LAN).
- **Notebook**: veja [Notebook](#notebook).

![Máquina](docs/maquina.png)

### Laboratório, Servidor de IA e Streaming

- **Laboratório**: container com JupyterLab, VS Code (navegador ou o do PC por SSH), PyCharm e
  terminal, com PyTorch na GPU e as bibliotecas de dados e ML; lista os containers e os apps de cada
  um. Detalhes em [IA e laboratório](#ia-e-laboratório).
- **Automação: n8n + Nod**: um botão liga o [n8n](https://n8n.io) (fluxos de automação) e o
  [Nod](https://github.com/n8n-io/nod) (o agente de IA de código aberto do n8n, que monta e testa
  fluxos do n8n) em containers, e depois aparecem botões "Abrir" para a página de cada um (o do Nod
  copia o token de acesso). Nada inicia com o PC (`--restart no`, e um override do Compose com
  `restart: "no"` no Nod). O n8n roda no Docker ou no Podman; o Nod precisa do Docker Engine 25+
  com Compose v2 e é montado a partir do repositório dele na primeira vez. Com os dois no Docker, o
  Nod acha o n8n em `http://n8n:5678`. Sem Docker, o botão **Instalar o Docker** abre um terminal que instala `docker`,
  `docker-compose` e `docker-buildx`, liga o `docker.socket` (o Docker só inicia quando for usado)
  e põe você no grupo `docker`. Linha de comando: `numapilot automation up|down|update|status|token|install-docker`.
- **Ciência de dados (Jupyter + conda)**: substituto leve do Anaconda em qualquer PC com Podman ou
  Docker: a imagem `quay.io/jupyter/datascience-notebook` (JupyterLab, conda e mamba, pandas,
  scikit-learn, matplotlib, statsmodels..., R e Julia). Sua pasta (padrão `~/datasci`) é a `work`
  no Jupyter; ambientes conda e kernels ficam no volume `numapilot-datasci-home` e sobrevivem às
  atualizações. JupyterLab em `127.0.0.1:8890` com token; botões para abrir, copiar o endereço do
  servidor (VS Code, PyCharm) e abrir um terminal para os comandos `conda` do curso. Só roda quando
  ligado (`--restart no`). Sem GPU: deep learning fica no laboratório acima. CLI:
  `numapilot datasci up [--dir PASTA]|down|update|status|url|spyder|pycharm`.
  **Spyder no container**: o botão Spyder (e `numapilot datasci spyder`) abre o Spyder do container
  na sua tela (X11/Xwayland), lado a lado com o JupyterLab, mesma pasta e bibliotecas; é instalado
  quando o container é criado (opção "instalar o Spyder ao criar") ou no primeiro uso. O atalho
  "Spyder (apelido)" no menu vem com "Criar atalhos no menu".
- **Atalhos no menu**: "Criar atalhos no menu" (abas Laboratório e Servidor de IA, `numapilot
  shortcuts create`) cria um submenu "numapilot IA" com um atalho por ferramenta criada neste PC:
  chat de IA, JupyterLab, VS Code (navegador e app do PC), PyCharm, terminais, Spyder, n8n, Nod e os
  modelos de CPU. O atalho liga o container se estiver desligado, abre a ferramenta numa janela
  própria (navegador da família Chromium com `--app`, ou Firefox com perfil separado) e desliga o
  container quando a janela fecha, só se foi o atalho que ligou e nenhum outro atalho ainda usa.
  Cada atalho mostra o apelido do container entre parênteses: "Apelidos dos containers" (ou `numapilot
  shortcuts name datasci MBA`) troca e renomeia os atalhos já criados; o container continua com o
  nome dele. "atualizar" acrescenta ferramentas novas e tira as que sumiram.
- **Novo container** (aba Laboratório, "Meus containers" → "Novo container…", ou `numapilot box`):
  um assistente com um guia curto que cria um container a partir de um modelo pronto: JupyterLab
  (Python, R ou PyTorch na CPU), VS Code no navegador, Open WebUI (chat para o servidor de IA),
  PostgreSQL e caixas Ubuntu ou Fedora (distrobox). Escolha o modelo, um apelido (aparece entre
  parênteses no menu e pode mudar depois), o nome real e a pasta do PC; o comando aparece antes de
  rodar. As páginas só escutam em 127.0.0.1, as senhas são geradas e guardadas em
  `~/.config/numapilot/box-secrets.env` ("copiar senha"), e o container novo ganha um atalho próprio
  no menu (liga, abre, desliga). CLI: `numapilot box templates|list|new --template T [NOME]
  [--nick APELIDO] [--dir PASTA]|remove NOME [--data]`.
- **Programas e terminal dos containers**: cada container em "Meus containers" (e os do
  laboratório e de ciência de dados) tem **Terminal** (liga, abre um shell dentro e desliga de novo)
  e **ferramentas…**, uma janela com todos os programas que têm entrada de menu dentro do container
  (GParted numa caixa Ubuntu, PyCharm...). Marque **menu** para um atalho em "numapilot IA" ou
  **aba** para um botão nas abas Laboratório e Servidor de IA; os dois abrem o programa nesta tela
  (X11/Xwayland, ou `distrobox enter`) e desligam o container quando ele fecha. CLI: `numapilot box
  tools|pin|unpin|pinned`.
- **PyCharm Community no container**: o botão PyCharm do bloco de ciência de dados (`numapilot
  datasci pycharm`, ou "Instalar o PyCharm Community" na janela de ferramentas de qualquer container,
  `numapilot box pycharm NOME`) baixa o PyCharm da JetBrains uma vez (SHA-256 conferido, guardado em
  `~/.cache/numapilot/pycharm`), instala na pasta pessoal do container (fica quando o container é
  recriado) e cria o atalho "PyCharm Community (apelido)".
- **Aba Atalhos**: todos os atalhos que o numapilot criou num lugar só (escolhas salvas,
  ferramentas de IA e laboratório, meus containers, programas dos containers), com Abrir, remover e
  busca. Eles continuam aparecendo nas abas deles.
- **Servidor de IA**: escolhe o modelo `.gguf`, as GPUs e o contexto; inicia/para; chat e endereço
  da API (compatível com a da OpenAI); **Otimizar (tokens/s)**. **Modelos salvos**: um botão por
  modelo com placas, contexto, argumentos e imagem de container próprios (outra build do
  llama.cpp); "Depois de reiniciar" escolhe se o servidor volta sozinho ou só roda quando iniciado.
  **Modelos de CPU**: Indra OCR, Parakeet Redux (fala para texto), EmbeddingGemma 2 e Pocket TTS,
  cada um no seu ambiente Python e iniciado por um botão como página + API locais (nunca no
  login), com socket, núcleos, hyper-threading e prioridade próprios.
- **Servidores locais** (no topo da aba Servidor de IA): um botão liga/desliga para cada programa de
  IA instalado neste PC fora do container do llama.cpp (Strata, ComfyUI...). O botão mostra
  desligado, carregando ou ligado; nada inicia com o PC. "Enche a placa" desliga antes os outros
  iguais. CLI: `numapilot local-server list|on NOME|off NOME|remove NOME|add NOME --port PORTA
  --command COMANDO [--about TEXTO] [--exclusive]`.
- **Agente de IA** (aba Servidor de IA, abaixo dos servidores locais): [Hermes Agent](https://github.com/NousResearch/hermes-agent)
  (Nous Research, MIT) usando um LLM deste PC, o servidor de IA llama.cpp ou um servidor local. O
  botão liga antes o modelo escolhido se estiver desligado, aponta o Hermes para ele (`hermes config
  set`, endpoint compatível com OpenAI) e roda o gateway dele como unidade temporária do usuário
  (página em :9120, e um botão "terminal"); nunca inicia com o PC, e desligar deixa o modelo ligado.
  "Instalar" roda o instalador oficial num terminal. Use um modelo com chamada de ferramentas (Qwen
  4, Gemma 4...). CLI: `numapilot agent status|install|on [FONTE]|off|log|sources`.
- **Streaming**: liga o Sunshine e escolhe a GPU e o codificador (VA-API, NVENC, Quick Sync ou
  software).

![Laboratório](docs/laboratorio.png)

### Configurações e Testes

- **Painel no celular** (QR code), **Meus outros PCs**, **avisos no celular**, bandeja, atualização
  semanal do ROCm, opções de boot, **Máquina virtual Windows**, backup e **Atualizar o numapilot**.
- **Testes**: roteiro à mão com só os itens desta máquina; **Gerar relatório** junta as respostas, o
  autoteste e os registros.

## Linha de comando

| Comando | O que faz |
|---|---|
| `numapilot status` / `topo` | programas gerenciados agora / nós, núcleos, RAM e GPUs |
| `numapilot run [--cpu …] [--gpu …] -- programa` | abre um programa com processador, memória e GPU escolhidos (veja abaixo) |
| `numapilot pin PID --cpu 1` | move um programa que já está rodando |
| `numapilot profile list\|set\|rm` | escolhas salvas por programa |
| `numapilot startup …` / `numapilot services …` | inicialização / serviços |
| `numapilot apps …` | apps instalados, remoção e manutenção |
| `numapilot machine mode game\|ai\|quiet\|normal` | modos da máquina |
| `numapilot undervolt GPU` | undervolt automático |
| `numapilot boot status\|overdrive on\|gpu-memory N\|cmdline …` | opções de boot |
| `numapilot steam enable\|disable\|list` | numapilot nas opções de todos os jogos da Steam |
| `numapilot steam command JOGO [--gpu PLACA]` | mostra as opções de inicialização para colar na Steam para um jogo (funciona com a Steam aberta), forçando uma placa se quiser |
| `numapilot clock [PROGRAMA] [--watch]` | o clock que um programa está recebendo de verdade: MHz das CPUs em que as threads rodaram, e clock, nível, uso e potência da placa em que ele desenha |
| `numapilot upscale fetch\|status\|install\|remove APPID` | OptiScaler por jogo |
| `numapilot upscale check` · `upscale install APPID\|PASTA --fsr4 [--gpu GPU] [--watermark]` | FSR 4 INT8 na placa do jogo |
| `numapilot tune start\|status\|apply JOGO` | otimizador de FPS |
| `numapilot peers add\|list\|remove\|wake\|pull\|backup` | outros PCs |
| `numapilot web` | painel no celular |
| `numapilot driver status\|install\|update` | driver NVIDIA |
| `numapilot hybrid …` / `numapilot autostart igpu\|normal` | NVIDIA do notebook |
| `numapilot vm check\|prepare\|unprepare\|create` | VM Windows com placa própria |
| `numapilot board status` / `recipes show\|update` | placas especiais e receitas da comunidade |
| `numapilot doctor [--report]` / `selftest` / `log` | diagnóstico, autoteste, registros |
| `numapilot backup` / `self-update [run]` | backup / atualizar |
| `gfx906-rocm …` | ROCm, laboratório e servidor de IA (veja [IA e laboratório](#ia-e-laboratório)) |

`numapilot --help` e `numapilot COMANDO --help` mostram todas as opções.

## Servidor com 2 processadores

### Modo automático

O serviço observa os programas do usuário e, para cada um:

| Situação | O que faz |
|---|---|
| Casa com uma regra do config | aplica na hora, antes de alocar muita memória |
| Filho de um programa com regra (jogo aberto pela Steam) | herda a decisão |
| Abre uma GPU | vai para o **socket ligado àquela GPU** |
| Usa CPU (≥ 0,5 núcleo por 3 s) sem GPU | vai para o **socket menos ocupado** com RAM livre |
| Usa ≥ 85% dos CPUs do socket por 10 s | **expande para os 2 sockets** e grava isso |
| Expandido, mas usando < 30% por 2 min | volta para 1 socket |
| Já foi visto antes | começa no lugar aprendido |

Como root, ele recebe do kernel um aviso a cada programa aberto (proc connector), então a memória já
nasce no socket certo. Não mexe em processos do sistema, em quem já definiu a própria afinidade
(`taskset`) nem em programas fixados. `numapilot learned` mostra o que aprendeu;
`journalctl -u numapilot -f` mostra as decisões.

### Escolher ao abrir (`numapilot run`)

A GPU só pode ser escolhida quando o programa abre (por variáveis de ambiente):

```bash
numapilot run -- blender                                 # automático
numapilot run -n -- llama-server -m x.gguf               # só mostra o que faria, e por quê
numapilot run --gpu display --cpu gpu -- ./jogo          # placa de vídeo + o socket dela
numapilot run --gpu gfx906-1 --use graphics -- %command% # jogo renderizado numa MI50
numapilot run --gpu compute:all --cpu all -- python treino.py
numapilot run --cpu all --mem interleave -- ./banco-de-dados
```

| Opção | Valores |
|---|---|
| `--cpu` | `auto`, `all`, `gpu`, `0`, `1`, `0,1`, `cpus:0-21` |
| `--gpu` | `auto`, `display`, `compute`, `compute:2`, `compute:all`, `none`, apelido ou PCI |
| `--mem` | `local` (padrão), `interleave`, `bind` |
| `--use` | `auto`, `graphics`, `compute` |
| `--out-gpu` | placa que roda o gamescope (upscaling, geração de quadros na placa de saída, monitor) |

No automático, a placa com monitor vai para programas gráficos e as de computação (MI50) para IA
(`llama-*`, `ollama`, `comfyui`, `vllm`, `whisper*`...), sempre a menos ocupada. Ele configura
`DRI_PRIME`, `MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE`, `ROCR_VISIBLE_DEVICES`,
`CUDA_VISIBLE_DEVICES` e PRIME da NVIDIA, e exporta `NUMAPILOT_CPUS`,
`NUMAPILOT_MEMS` e `NUMAPILOT_RENDER` para scripts e containers.

### Regras permanentes

`/etc/numapilot.toml` (exemplo comentado incluído), depois `sudo systemctl restart numapilot`:

```toml
[aliases]
"0000:03:00.0" = "rx470"

[[rule]]
name = "jogos"
match = ["steam", "*.exe", "gamescope"]
cpu = "gpu"        # socket da placa de vídeo
gpu = "display"
reserve = true     # o automático evita outras cargas pesadas nesse socket
```

Interrupções das GPUs, placas de rede e NVMe vão para o socket de cada placa (`device_irq`).

### Jogos num servidor de 2 processadores

| Problema | Causa | O que o perfil **Jogo** faz |
|---|---|---|
| Jogo não abre ou o anti-cheat bloqueia | o jogo enxerga 88 threads | `WINE_CPU_TOPOLOGY` faz o Proton enxergar só os núcleos liberados |
| FPS muito baixo | threads e memória espalhados pelos 2 sockets | 1 socket (o da GPU), núcleos físicos, memória local, prioridade alta, núcleos reservados |
| Recusa renderizar numa placa e exibir em outra | placa sem monitor ou no outro socket | só a GPU escolhida fica visível e um aviso pede para ligar o monitor nela |

DirectX roda pelo Proton (DXVK/VKD3D → Vulkan), então tudo que vale para Vulkan vale para os dois.
Para jogar **numa MI50**: escolha "gfx906-N — jogo/gráfico" (com o monitor na MI50, ou PRIME para a
RX 470). **Lossless Scaling** (lsfg-vk), no bloco Apresentação do perfil: "na placa do jogo" (lsfg-vk no
jogo, com as suas configurações do lsfg-vk) ou "na placa de saída" (lsfg-vk só dentro do gamescope,
com o backend SDL e uma configuração própria do numapilot em
`~/.local/state/numapilot/lsfg-vk-output.toml`; o seu `conf.toml` só é lido).
**Instale antes o Lossless Scaling pela Steam**: o lsfg-vk precisa dele comprado e instalado, no ramo `lsfg-vk`
(Propriedades → Betas); `numapilot lsfg` (e o painel em Ajustar → Apresentação e no topo de Configurações)
mostra o que falta e instala pelo AUR (`lsfg-vk`) num terminal. Configurações: `lsfg-vk-ui` ou
`~/.config/lsfg-vk/conf.toml`.
Mais dois geradores de quadros que não precisam do Lossless Scaling, os que o GOverlay instala (aba
Frame Generation), também no bloco Apresentação, os dois dentro do jogo, na placa dele: **MAKO FG**
(MAKO Renderer, modelo aberto, 2–5×, aberto pelo `mako-launch` dele com um perfil só de variáveis)
e **afmf-linux** (2× no estilo do AMD Fluid Motion Frames, pela imagem; desliga abaixo do FPS mínimo
de base). O numapilot só acha as camadas Vulkan deles e põe as variáveis; não distribui nenhum.
`numapilot upscale check` mostra quais estão instalados.

## IA e laboratório

O `gfx906-rocm` (nome mantido por compatibilidade) descobre a pilha de computação do PC e usa as
imagens certas, sempre com validação antes de atualizar e volta automática:

| Pilha | Placas | Laboratório (PyTorch) | Servidor de IA (llama.cpp) |
|---|---|---|---|
| `gfx906` | MI50, Radeon VII | imagens da comunidade (mixa3607/ML-gfx906) | build gfx906 da comunidade |
| `rocm` | RX 6000/7000/9000, APUs RDNA 3.5 | `rocm/pytorch` | `llama.cpp:full-rocm` |
| `cuda` | NVIDIA | `pytorch/pytorch` | `llama.cpp:full-cuda` |
| `vulkan` | BC-250, BC-160, Intel, outras | PyTorch na CPU | `llama.cpp:full-vulkan` |

```bash
sudo pacman -S podman
gfx906-rocm lab up            # laboratório: JupyterLab :8888, VS Code :8443, SSH :2222
gfx906-rocm lab test          # PyTorch enxerga as GPUs? faz conta em cada uma?
gfx906-rocm llm up modelo.gguf   # servidor de IA (modelos em ~/models)
gfx906-rocm llm tune modelo.gguf # acha a combinação mais rápida (tokens/s)
gfx906-rocm check             # há versão nova? (sem mudar nada)
gfx906-rocm lab update        # constrói ao lado, valida nas GPUs e só troca se passar
gfx906-rocm history           # cada atualização com o resultado e o desempenho
```

- **Laboratório**: numpy, pandas, polars, duckdb, scikit-learn, xgboost, lightgbm, transformers,
  datasets, accelerate, peft, lightning, timm, JupyterLab, code-server, ruff, pytest; projetos em
  `~/lab`, modelos no cache do Hugging Face do host. O PyTorch da imagem fica travado.
- **Atualizações sem quebrar**: cada versão nova é validada num container à parte (contas na GPU
  iguais às da CPU, VRAM, desempenho; mais de 10% mais lenta é recusada) antes de trocar.
  `gfx906-rocm hold` trava um componente; a verificação semanal pode só avisar ou já instalar.
- **ROCm nativo para MI50** (lado a lado em `/opt/rocm-gfx906`, sem mexer no ROCm do sistema):
  `sudo gfx906-rocm update|rollback|list|prune`, `eval "$(gfx906-rocm env)"`.
- Com o numapilot, o container recebe só as GPUs escolhidas e os núcleos e a memória do socket
  delas: `numapilot run --gpu gfx906-1 --use compute -- gfx906-rocm lab up`.
- Para subir no boot, use a aba **Inicialização** → + Adicionar → Comando.

![Atualizações](docs/atualizacoes.png)

## Notebook

- Jogos vão para a placa dedicada no automático; a integrada mostra a imagem.
- **Bateria**: carga, consumo, saúde, parar de carregar em 80%, perfil de energia, modo automático
  na tomada e na bateria.
- **NVIDIA só quando precisar** (`numapilot hybrid auto|hybrid|integrated|leave`): sempre
  disponível (dorme quando ninguém usa), desligada (o serviço tira a placa do sistema) ou automático
  (tomada/bateria). Mostra quem mantém a placa acordada (o serviço também vê o KWin e os serviços do
  sistema) e em qual placa está cada tela.
- **Desktop só na integrada** (KDE; Máquina → Notebook, ou
  `numapilot hybrid desktop integrated|all`): o KWin abre a NVIDIA e a mantém acordada o tempo todo,
  e a placa não pode sair do sistema enquanto isso. Ligado, a cada login sem tela numa saída da
  NVIDIA (o HDMI no Nitro 5) o KWin usa só a integrada: a NVIDIA dorme, jogos escolhidos para ela
  continuam rodando nela e o modo "desligada" consegue tirá-la. Com tela no HDMI no login o desktop
  usa as duas placas como sempre; para usar o HDMI, ligue o cabo e saia e entre na sessão. Arquivo do
  usuário, sem senha (`~/.config/plasma-workspace/env`).
- **Tudo que abre com o sistema na integrada** (`numapilot autostart igpu`), Xwayland só na
  integrada, e programas na integrada que não carregam o driver da NVIDIA.
- **Ryzen**: limites de potência pelo `ryzenadj` (reaplicados quando o firmware muda). **Acer
  Predator/Nitro** com [Linuwu-Sense](https://github.com/0x7375646F/Linuwu-Sense): ventoinhas,
  limite de carga, luz do teclado, RGB.

![NVIDIA e notebook](docs/nvidia.png)

## BC-250 e BC-160

As receitas da comunidade (`recipes/default.toml`, atualizáveis com `sudo numapilot recipes update`)
ensinam o numapilot sobre placas especiais.

**BC-250** (Placas de vídeo → ajustes da comunidade):

- **★ BC250 Control Center** em destaque: o
  [programa da comunidade](https://github.com/movacx/bc250-control-center) que gerencia **núcleos,
  CUs, frequências e voltagens** (governor e laboratório de voltagem da GPU, overclock da CPU,
  ventoinha, 40 CUs ao vivo, 8 núcleos, TTM). Um botão instala pelo pacote `-git` do autor e depois
  vira **Gerenciar núcleos, CUs, frequências e voltagens**.
- **Outros programas** (umr, bc250-cu-live-manager, bc250-core-unlock, bc250-core-cu-unlock,
  bc250_smu_oc, BC250-Telemetry), sempre na versão mais nova: pelo AUR `-git` ou por git em
  `~/.local/share/numapilot/comunidade` (comandos em `~/.local/bin`); **Atualizar** recompila ou faz
  `git pull`. O EFI de desbloqueio e a temperatura da memória só têm link (mexem no boot ou na SMU).
- **Agora**: núcleos (6 ou 8) e clock da CPU, CUs (24 ou 40) e clock da GPU. Os CUs vêm da leitura
  ao vivo do BC250 Control Center, do kernel que já libera os 40 (`bc250_cc_write_mode=3`) ou do
  boot; diz se os 8 núcleos ficam ao desligar da tomada (biosmod/EFI) ou não.
- **Diagnóstico**: kernel (versões que quebram a GPU), Mesa mínimo, governor de clock,
  `amd_iommu=off`; telemetria embaralhada com 8 núcleos (com a correção certa para o kernel em uso);
  clock confiável pelo hwmon.
- **Governor**: instalar, ligar e editar a configuração (com backup e volta automática).
- **Memória para a GPU (IA)**: `sudo numapilot boot gpu-memory 14` libera até ~14 GB para a GPU
  (modelos de até ~14B); o servidor de IA liga o `GGML_VK_PREFER_HOST_MEMORY`.
- Sunshine com codificação por software (sem codificador de vídeo).

**BC-160**: sem saída de vídeo; renderiza nela e mostra pela outra placa.

![BC-250](docs/bc250.png)

## Jogos

- **Steam em todos os jogos** (`numapilot steam enable` ou menu Steam na aba Programas): coloca
  `numapilot run --` antes do `%command%` mantendo o que já existia; a Steam precisa estar fechada.
- **gamescope por jogo**: resolução do jogo e de saída, limite de FPS, FSR, na mesma GPU escolhida ou
  em outra ("Placa do gamescope"; `numapilot run --out-gpu gfx906-1`): o jogo renderiza na placa
  dele e o gamescope amplia e mostra a imagem na outra. Duas placas do mesmo modelo (as MI50) são
  separadas pelo endereço PCI.
- **Upscaler e geração de quadros próprios na segunda placa** (em andamento, plano em
  [docs/PRESENT-CHAIN.md](docs/PRESENT-CHAIN.md)): `numapilot present-bench --gpu gfx906-1
  --game-gpu gfx906-0` mede o SRVGGNetCompact e o RIFE (ncnn no Vulkan) por quadro na placa de
  saída, soma a cópia entre as placas e diz se a cadeia cabe em um quadro real; `--compute` mede os
  modelos de upscaling como compute Vulkan na placa (tempo da GPU, sem arquivos).
  Anime4K CNN S/M/L, ArtCNN C4F16/C4F32 e FSRCNNX (baixado no primeiro uso, LGPL) são modelos de
  upscaling do bloco de apresentação: o gamescope desenha o jogo com escala inteira e vizinho mais
  próximo, e uma camada Vulkan no gamescope (`layer/`) recupera dali o quadro do jogo e o amplia 2×
  na hora de mostrar. Uma passada temporal opcional (movimento estimado da imagem, mistura no
  estilo do FSR 2) deixa a imagem mais estável com qualquer um deles, e o mesmo movimento faz a
  geração de quadros própria do numapilot (motor "block matching", 2×): o quadro do meio entre
  cada dois, feito e mostrado na placa de saída.
- **Upscaling por jogo** (no Ajustar…), conforme a placa:

| Modo | Para quem | Como |
|---|---|---|
| FSR 4 | RDNA 4 (RX 9000) | `PROTON_FSR4_UPGRADE=1` |
| FSR 4 para RDNA 3 | RX 7000 | `PROTON_FSR4_RDNA3_UPGRADE=1` |
| FSR 3.1 / DLSS / XeSS mais novos | quem o jogo já suporta | `PROTON_*_UPGRADE` |
| OptiScaler | qualquer placa | `dxgi.dll` na pasta do jogo (devolve a original ao remover); FSR 4 INT8 experimental |
| FSR 4 INT8 na placa do jogo | MI50/Vega 20, BC-250, RDNA 2/3 | OptiScaler 10 + uma DLL do FSR 4.1 feita para a placa (BC250 FSR4 para wave32, a versão wave64 dela do fsr4-gfx803 para Vega 20), baixadas no PC e conferidas pelo SHA-256; `numapilot upscale check` diz o que cada placa recebe |

  Não use o OptiScaler em jogos online (anti-cheat). O FSR 4 roda dentro do jogo, então só em jogos
  com DLSS, FSR 2+ ou XeSS. Com duas placas, junte com o bloco de apresentação: o jogo amplia na
  placa dele e o lsfg-vk ("Lossless Scaling na placa de saída") gera os quadros na outra. Nenhuma
  DLL fica neste repositório: o numapilot baixa dos projetos delas.
- **ANR FG** (Apex Neural Rendering, beta fechado): geração de quadros neural que entra no lugar do
  DLSS Frame Generation em jogos do Proton que oferecem ele, na placa do jogo. A aba **ANR** lista
  os jogos em que ele está; o **+** pede o `.exe` do jogo, baixa o pacote do ANR da release da
  Apex no GitHub (SHA-256 conferido, com o OptiScaler deles) e copia para lá (o FSR 4 do numapilot nesse jogo
  sai antes); **Remover** devolve a pasta como era. A Apex suporta RDNA 1–4, Steam Deck, RTX 20+/GTX 16 e Arc; a MI50 (Vega 20) e a
  BC-250 não estão na lista deles, mas devem rodar (não testado). Linha de comando:
  `numapilot anr check | list | install|remove APPID|PASTA|EXE [--steam]`.
- **Otimizador de FPS**: testa configurações (núcleos, sockets, placas) a cada vez que o jogo abre,
  mede 60 s com o MangoHud e escolhe a melhor (valorizando o 1% low).
- **Pelo celular**: lista os jogos da Steam com **Abrir** e **Ligar Sunshine**; com o Wake-on-LAN dá
  para ligar o PC, abrir o jogo e conectar pelo Moonlight do sofá.
- **VM Windows com placa própria** (jogos com anti-cheat que não rodam no Proton):
  `numapilot vm check`, `sudo numapilot vm prepare GPU`, `numapilot vm create NOME --gpu GPU --iso Win11.iso`.

![Otimizador de FPS](docs/otimizar.png)

## Vários PCs e celular

- **Painel no celular** (Configurações → Painel no celular, QR code): temperaturas, uso, programas
  com perfis de um toque, laboratório e IA. Protegido por token; fora de casa, use uma VPN
  (Tailscale) em vez de abrir a porta 8577.
- **Meus PCs** (`numapilot peers add "http://IP:8577/?t=..." NOME`): todos os PCs num painel, gráfico
  de 24 h, versão de cada um, **Ligar** (Wake-on-LAN), copiar perfis, backup diário em
  `~/numapilot-backups/NOME/`; `/metrics` no formato do Prometheus.
- **Avisos no celular** pelo [ntfy](https://ntfy.sh): GPU quente, disco/memória com problema,
  servidor de IA que parou, PC que saiu da rede, undervolt pronto.

## Diagnóstico e testes

- `numapilot doctor` testa no hardware real (NUMA, cgroups, serviço, cada GPU, Vulkan/OpenGL, grupos,
  ferramentas, Steam, placas especiais) e diz o comando que resolve cada problema.
  `numapilot doctor --report` salva um relatório para enviar.
- `numapilot selftest` confere tudo sem mudar nada e grava `~/numapilot-autoteste-MAQUINA-DATA.txt`.
- Aba **Testes** e [docs/TESTES.md](docs/TESTES.md): roteiro à mão por máquina.
- `numapilot log`: o que o serviço, a interface e os comandos fizeram.

## Limitações

- O serviço troca processador e memória de programas rodando, mas a GPU só ao abrir.
- Programas Vulkan de computação escolhem a GPU pelo índice próprio (`GGML_VK_VISIBLE_DEVICES`);
  o numapilot ainda não configura isso.
- sched_ext e ananicy-cpp convivem com o numapilot (respeitam a afinidade); vale medir com e sem.
- Frequência e timings da RAM só mudam na BIOS.
- Rede por programa não aparece (o kernel não informa sem eBPF).

## Para desenvolver

Rust (edição 2024). A interface usa egui; a bandeja, ksni.

```
src/main.rs        linha de comando
src/daemon.rs      serviço: modo automático, regras, aplicação dos ajustes
src/ctl.rs         socket de controle (interface e CLI falam com o serviço)
src/topo.rs        nós NUMA, núcleos, RAM, GPUs
src/decide.rs      decisão de GPU + socket (numapilot run)
src/procfs.rs      /proc, afinidade, política de memória, migração
src/procevents.rs  aviso instantâneo de programas novos (proc connector)
src/procctl.rs     encerrar com proteção; GPU por processo (fdinfo)
src/iostat.rs      disco e rede (diskstats, /sys/class/net, /proc/PID/io)
src/startup.rs     inicialização (autostart, sessão do KDE, systemd)
src/services.rs    serviços do systemd
src/profiles.rs    escolhas por programa;  src/cgroup.rs  cgroups por programa
src/gpuctl.rs      sensores, ventoinha, potência, OverDrive, ReBAR;  src/nvctl.rs, nvml.rs  NVIDIA
src/undervolt.rs   undervolt automático
src/cpuctl.rs      C-states, turbo, frequência, EPB/EPP, uncore, RAPL
src/machine.rs     modos e ajustes da máquina;  src/fans.rs  ventoinhas da placa-mãe
src/cmdline.rs     parâmetros do kernel e mitigações;  src/bootcfg.rs  modprobe.d
src/notebook.rs, hybrid.rs, ryzen.rs, acer.rs, autostart.rs   notebook
src/boards.rs, recipes.rs   placas especiais e receitas (recipes/default.toml)
src/health.rs, energy.rs, history.rs, notify.rs   saúde, energia, histórico, avisos
src/web.rs, peers.rs        painel no celular e outros PCs
src/steam.rs, tuner.rs, upscale.rs   jogos
src/containers.rs, labcfg.rs        laboratório e servidor de IA (packaging/gfx906-rocm)
src/vm.rs          VM com VFIO
src/doctor.rs, selftest.rs, log.rs   diagnóstico, autoteste, registros
src/bin/numapilot-gui/   interface (uma aba por arquivo) e bandeja
container/         imagem do laboratório
```

`cargo test` roda os testes, com várias máquinas simuladas por um sysfs falso
(`NUMAPILOT_SYSFS`). As capturas de tela do README saem de `tools/capturas` (servidor, notebook e
BC-250 de mentira, numa tela virtual); veja o README de lá. A CI (GitHub Actions) roda formatação, testes, clippy, compilação sem
interface e shellcheck a cada push. Mudanças estão no [CHANGELOG](CHANGELOG.md).

## Licença e créditos

[MIT](LICENSE) © 2026 Lucas Fracaro. A fonte [Inter](https://github.com/rsms/inter), que vai dentro
da interface, é da The Inter Project Authors, sob a [SIL Open Font License 1.1](assets/fonts/OFL.txt).

O suporte à BC-250 usa conhecimento da comunidade, em especial do
[BC250 Control Center](https://github.com/movacx/bc250-control-center) (MIT, Herlin Chavarria):
tabela de métricas da SMU, CUs liberados pelo kernel e persistência dos 8 núcleos. O ROCm e as
imagens para gfx906 vêm do [mixa3607/ML-gfx906](https://github.com/mixa3607/ML-gfx906) e do TheRock.

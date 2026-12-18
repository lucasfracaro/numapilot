# numapilot

[![CI](https://github.com/lucasfracaro/numapilot/actions/workflows/ci.yml/badge.svg)](https://github.com/lucasfracaro/numapilot/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/lucasfracaro/numapilot?label=release)](https://github.com/lucasfracaro/numapilot/releases/latest)
[![MIT license](https://img.shields.io/badge/license-MIT-blue)](LICENSE)
![Linux](https://img.shields.io/badge/Linux-CachyOS%20%2F%20Arch-1793d1?logo=archlinux&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-2024-dea584?logo=rust&logoColor=white)

**English** · [Português](README.pt-BR.md)

[Install](#install) · [Screenshots](#screenshots) · [Interface](#the-interface-tab-by-tab) ·
[Command line](#command-line) · [Laptop](#laptop) · [BC-250](#bc-250-and-bc-160) ·
[Changelog](CHANGELOG.md)

Hardware and program manager for Linux (built on CachyOS): **a single app to control processor,
memory, graphics cards, programs, services and what starts with the system**, on any PC: from a
server with 2 processors and AI cards to a gaming laptop or a BC-250.

It detects the hardware and shows only what makes sense for it. It started by choosing **which
processor (NUMA socket), which memory and which GPU** each program uses on a server with
2× Xeon and 2× MI50, and grew to the rest of the PC: fans, power, undervolt, power modes, hardware
health, startup and services (like the Windows task manager or Mission Center), local AI, games
and several PCs in one panel.

English is the project's language (code, commands, messages, docs). The interface, and the
messages it shows, are also available in Portuguese (Settings → Language, or `NUMAPILOT_LANG=pt`).
The screenshots below were taken in Portuguese.

![Programs tab](docs/interface.png)

## Screenshots

| | |
|---|---|
| [![Graphics cards](docs/gpus.png)](#graphics-cards) **Graphics cards**: history, fan curve, clock and voltage | [![Map & measurements](docs/mapa.png)](#map--measurements) **Map & measurements**: each thread, temperature, disk and network |
| [![Machine](docs/maquina.png)](#machine) **Machine**: modes, energy in kWh, health, processors | [![Laptop](docs/nvidia.png)](#laptop) **Laptop**: battery, NVIDIA only when needed, displays |
| [![Startup](docs/inicializacao.png)](#startup) **Startup**: what starts with the system | [![Services](docs/servicos.png)](#services) **Services**: systemd with state, memory and log |
| [![Adjust program](docs/editor.png)](#programs) **Adjust…**: processor, memory and card per program | [![BC-250](docs/bc250.png)](#bc-250-and-bc-160) **BC-250**: community programs, CUs, GPU memory |

## What it does

| Area | Highlights |
|---|---|
| **Programs** | task-manager-style table (CPU, memory, disk, GPU and GPU memory per program, sort, search), protected End/Force stop, and per program: processor, cores, memory, priority and graphics card |
| **Installed apps** | everything installed from every source (packages, AUR, Flatpak, Snap, AppImage, Steam, npm, pipx, cargo) under its menu name, one row per app even with two sources, search, removal the right way for each source, and system upkeep |
| **Startup** | everything that starts at login and at boot (programs, services, KDE session restore): turn on, turn off, remove and add (program, AppImage, script or command) |
| **Services** | every systemd service with state and memory: start, stop, restart and read the log |
| **Graphics cards** | temperatures, fan (curve or fixed), power limit, clock/voltage (AMD OverDrive, NVIDIA curve), **automatic undervolt** with a load test, history, Resizable BAR, NVIDIA driver |
| **Machine** | one-click modes (Game, AI, Quiet), governor/frequencies/uncore/power per socket, low latency in games, memory (NUMA, THP, hugepages), sched_ext, motherboard fans, mitigations and kernel parameters, laptop (battery, hybrid NVIDIA, ryzenadj, Acer), energy in kWh and cost, health (SMART, ECC, battery) |
| **Map & measurements** | usage of each thread over the last minute, temperature, memory per socket, **disks and network**, latency and bandwidth between sockets |
| **AI and lab** | llama.cpp server with an OpenAI-compatible API and a tokens/s optimizer; Jupyter, VS Code and PyTorch in a container; community ROCm for the MI50 with validated updates and automatic rollback |
| **Games** | Steam in one click, the right GPU per game, gamescope, **upscaling** (FSR 4, OptiScaler), FPS optimizer, Lossless Scaling, Windows VM with its own card |
| **Several PCs** | phone panel, all PCs in one panel, Wake-on-LAN, shared profiles, daily backup, phone notifications (ntfy), Sunshine/Moonlight |
| **Diagnosis** | `numapilot doctor`, `numapilot selftest`, Tests tab with a per-machine script, logs |

## Tested PCs

| PC | Processor | Graphics cards | Status |
|---|---|---|---|
| Server | 2× Xeon E5-2696 v4 (2 sockets, 88 threads) | 2× MI50 (gfx906) + RX 470 | where it all started |
| Acer Nitro 5 AN515-46 laptop | Ryzen 7 6800H | Radeon 680M + RTX 3070 Ti Laptop | self-test and manual script |
| BC-250 | AMD APU (Cyan Skillfish), 6 or 8 cores | integrated GPU (24 or 40 CUs) | self-test |
| CC150 PC | Intel CC150 | RX 9060 XT (RDNA 4) | self-test and doctor with no warnings |
| PC | i7-5775C | BC-160 | to be tested |

It works on any Arch/CachyOS; other distros should work when built from source, but the installer
uses pacman.

## Install

**Prebuilt binaries** (recommended): download the `.tar.gz` from the
[latest release](https://github.com/lucasfracaro/numapilot/releases/latest).

```bash
tar xzf numapilot-*-x86_64-linux.tar.gz && cd numapilot-*-x86_64-linux
./install.sh
```

**From source** (to update with `git pull` later):

```bash
sudo pacman -S --needed rust git
mkdir -p ~/Projetos && cd ~/Projetos
git clone https://github.com/lucasfracaro/numapilot && cd numapilot
./install.sh
```

The installer checks everything first (packages, cgroups v2, NUMA, driver, `/dev/kfd`, the `render`
and `video` groups, the uncore module), installs what is missing through pacman (it asks about the
optional ones, explaining what each is for, and offers the AUR ones through paru/yay), builds (or
uses the prebuilt binaries), installs to `/usr/local/bin`, enables the service and finishes with
`numapilot doctor`. Open **numapilot** from the menu.

| Command | What it does |
|---|---|
| `./install.sh --check` | only shows what is missing, changes nothing |
| `./install.sh --yes` | installs everything without asking |
| `./install.sh --minimal` | only what is required |
| `./install.sh --restore FILE` | installs and restores a backup |
| `./uninstall.sh` | removes it |

Run the installer in a **regular terminal** (Konsole). Terminals inside other programs may block
`sudo` ("no new privileges").

**Through pacman:** `packaging/arch/PKGBUILD` builds `numapilot-git` (`cd packaging/arch && makepkg -si`
and `sudo systemctl enable --now numapilot`); the stable version is in `packaging/arch/release/`.

**In the BIOS** (server with 2 processors): NUMA enabled / "Node Interleaving" disabled. If
`numapilot topo` shows only 1 node with 2 sockets, it warns you.

**Before formatting:** `numapilot backup` (or Settings → Back up the settings) stores in a `.tar.gz`
the profiles, the machine, fan and GPU settings (including undervolt), OverDrive, the kernel
parameters, the lab, the AI server and the FPS optimizer. Afterwards:
`./install.sh --restore numapilot-backup-DATE.tar.gz`. `.gguf` models and `~/lab` are your data:
copy them separately.

## Updating (and several PCs on the same code)

```bash
numapilot self-update        # installed commit, what is missing from the folder and from GitHub
numapilot self-update run    # git pull + ./install.sh --yes (asks for the password)
numapilot selftest          # confirms nothing broke on this machine
```

Also through Settings → **Update numapilot**. Installed from the package, it updates through
pacman/paru.

If you work on the code from several PCs: GitHub's `main` is the reference. Before changing
anything, `git pull --ff-only`; afterwards, run the same as the CI, commit and push right away (do
not leave local-only commits). Every feature depends on the detected hardware, so a fix on one PC
does not break the others; run `selftest` on them after updating.

```bash
cargo fmt --check && cargo test --release \
  && cargo clippy --release --all-targets -- -D clippy::correctness -D clippy::suspicious \
  && cargo build --release --no-default-features
shellcheck -S warning install.sh uninstall.sh packaging/gfx906-rocm container/lab-start packaging/arch/numapilot.install
git pull --rebase && git push
```

To push from a new PC: `sudo pacman -S github-cli` and `gh auth login`. Each `vX.Y.Z` tag produces
a release with prebuilt binaries (`.github/workflows/release.yml`).

## The interface, tab by tab

The `numapilot` service (root) applies everything; the interface (`numapilot-gui`) and the command
line talk to it. If the service stops, what it changed goes back to what it was. Long commands run
in a window with live output, without freezing the interface. Light and dark themes; tray icon
with temperatures and shortcuts (`numapilot-gui --tray`, or Settings).

The Programs, Startup, Services and Map screenshots are from the CC150 PC. The Graphics cards,
Machine, Adjust…, laptop and BC-250 ones use simulated hardware with example values
(`tools/capturas`), to show each kind of machine.

### Programs

**Find installed app…** lists everything installed (KDE menu, Flatpak, Snap, Steam games,
AppImages) to set processor, memory and card without having to open the program first:

![Find installed app](docs/buscar-app.png)

If a program is on a different card from the chosen one, the Card column flags it (≠). To check the
choice: the "Test this card's selection" button in Graphics cards, or `numapilot gpu-test`.

A task-manager-style table, with programs grouped (Steam games by AppId) into **Applications** and
**Session and system**:

- columns **Name, PID, CPU, Memory, Disk, GPU, GPU memory and Card**, with the total in the header.
  Click a header to sort. CPU = % of the machine; memory = PSS (what is shared between processes
  counts once); disk = read + write right now; GPU and GPU memory from DRM `fdinfo` (amdgpu, Intel,
  NVIDIA with a recent driver);
- the arrow (or a double-click) opens the program's processes and the controls: **Processor**
  (automatic, the GPU's socket, one socket or both; applies right away), **Graphics card** (applies
  on start: **Reopen**, **Use in the menu** or the Steam option; saving a card choice also makes
  the program's own menu and desktop shortcuts open it through numapilot, with **Undo**, and
  `numapilot profile shortcuts KEY` lists them), **Lossless Scaling**, **Adjust…** and
  **Open at startup**;
- **End** (SIGTERM) and **Force stop** (SIGKILL, with confirmation) only for your own session
  programs; never the kernel, the system, other users, the graphical session or numapilot itself;
- **Search** by name or PID, **Only mine**, **Steam** menu (apply to all games).

**Adjust…** (also in Saved choices) is the fine control of one program:

| Option | What it does | When it applies |
|---|---|---|
| Processors | socket 0, 1, both or the GPU's | right away |
| Cores | N CPUs, with or without hyper-threading, or picked on the map | right away |
| The program sees | only the allowed cores (`WINE_CPU_TOPOLOGY` in Proton, `OMP/MKL/…_NUM_THREADS`, `GOMAXPROCS`, .NET, Java); with strict memory on one socket, a memory limit the size of that socket (programs that read their cgroup count only that RAM; `/proc/meminfo` still shows the whole machine) | on start |
| Memory | socket only, prefer local, interleave or free; limit in GB | right away |
| Priority, exclusive cores, low latency | CPU/disk, cores of its own, no deep idle states and full clock | right away |
| Graphics card, GPU power profile, machine mode | GPU and use (game/AI), 3D/compute/VR, Game/AI/Quiet while it runs | on start |
| gamescope, upscaling, optimize FPS | see [Games](#games) | on start |

Ready-made profiles: **Game**, **AI**, **Rendering**, **Quiet**, among others. A preview shows what
will happen. Underneath, one cgroup per program in `numapilot.slice` (created by systemd). The
choices live in `/var/lib/numapilot/profiles.json` (`numapilot profile list|set|rm`).

![Program editor](docs/editor.png)

### Installed apps

Everything installed on the PC, under the name shown in the menu ("Visual Studio Code", not
`code` or `visual-studio-code-bin`): menu entries of packages, AUR, Flatpak, Snap and AppImages
(also loose ones anywhere in the home folder or /opt), programs exported from distrobox containers,
games of Steam, Heroic (Epic, GOG, Amazon), Lutris, Hydra and Quiver Launcher, Bottles, and, collapsed, the tools with no
menu entry (packages installed on purpose, npm, pipx, uv, pip --user, cargo, containers, community
programs). The same app from two sources (pacman and Flatpak) is one row
with both. The search covers names in both languages, descriptions, keywords, package names and
ids; a filter per source and sorting by size. The list from the last scan shows up at once
(`~/.cache/numapilot/installed.json`) and is refreshed in the background. The Programs tab also
shows running programs by their menu name.

- **Remove…**: the right way for the chosen source (as in Startup → Uninstall, plus `snap remove`
  and Steam's own uninstall), in a terminal. It refuses system packages, numapilot itself and
  "providers" still in use: `flatpak` with Flatpak apps installed, `snapd` with snaps, and the only
  AUR helper (paru/yay) while there are AUR packages.
- **Upkeep**: a pacman lock left behind by a crash (**Remove the lock**, checked again before),
  a pending reboot after a kernel update (the running kernel's modules are gone), packages nothing
  uses anymore (`pacman -Rns` in a terminal: pacman lists them and asks), Flatpak runtimes no app
uses (`flatpak uninstall --unused`, Flatpak asks), Flatpak updates per
  installation (one broken remote does not stop the rest), menu shortcuts of removed programs
  (conservative: Flatpak/Snap uninstalled or a missing file; an AppImage renamed by an update is
  kept) and data of uninstalled Flatpak apps in `~/.var/app` (asks twice). `numapilot doctor` shows
  the same findings. Ideas taken from [Linux Toys](https://github.com/psygreg/linuxtoys) (no code
  copied); it never runs `--noconfirm` or `--overwrite`.

```bash
numapilot apps                       # apps and games (--all: also the tools; --json)
numapilot apps list browser          # search
numapilot apps show firefox
numapilot apps remove firefox --source Flatpak
numapilot apps upkeep                # lock, reboot, orphan packages, shortcuts, Flatpak data
numapilot apps upkeep orphans|runtimes|flatpak|unlock
numapilot apps orphans --clean       # menu shortcuts of removed programs
numapilot apps leftovers --clean     # data of uninstalled Flatpak apps
```

### Startup

Everything that starts when the system boots, like on Windows, with what is running and the
memory: **login programs** (user and system autostart, KDE's "reopen what was open"), **user
services**, **system services (boot)** and **session components**.

- Turning on/off applies to the next login or boot and is reversible: for system autostart,
  numapilot creates a copy in `~/.config/autostart` that only hides it (turning it on deletes the
  copy); user services use `disable` (or `mask`, when the package enables it for everyone); system
  services ask for the password. The essentials (Plasma, polkit, network, login, numapilot) cannot
  be turned off.
- **+ Add**: installed program (searches the menu), program open now, file (AppImage, `.sh`,
  binary) or command, with an optional wait before starting. **Remove** deletes what you created.
- **Details**: where the item comes from — the file that starts it (and the package that owns it),
  the real program (the script, when it is `node script.js` or `python x.py`), the **source**
  (repository or AUR package, Flatpak, npm, pipx, cargo, community program, AppImage or a file
  installed by hand), description, size, program folder and configuration folders, with **Open
  folder**, **View in the Programs tab** and the log (services).
- **Uninstall…**: the right way for each source (`pacman -Rns`, `flatpak uninstall`,
  `npm uninstall -g`, `pipx uninstall`, `cargo uninstall` or deleting the files), stopping the
  service and deleting the startup file that would be left behind; optionally also the settings and
  the program's folder. It shows what it will do first and runs in a terminal (pacman still asks
  for confirmation). It refuses for system packages and for numapilot itself.

```bash
numapilot startup                                        # list
numapilot startup off xdg:steam.desktop                 # on / off / remove
numapilot startup app zapzap                             # installed program
numapilot startup file ~/Apps/Program.AppImage --delay 10
numapilot startup source user:openclaw-gateway.service     # where it comes from
numapilot startup uninstall user:openclaw-gateway.service --config
numapilot startup command "Local AI" "numapilot run --gpu compute -- llama-server -m model.gguf"
```

![Startup](docs/inicializacao.png)

### Services

Every systemd service, **system** or **user**, with state (running, stopped, failed), whether it
starts at boot and memory; Running, Stopped, Failed and All filters; **Start**, **Stop**,
**Restart** (the system ones ask for the password) and **Log** (journal). The essential ones cannot
be stopped.

```bash
numapilot services --running            # or --failed, --user
numapilot services restart docker
numapilot services log docker -n 100
```

![Services](docs/servicos.png)

### Map & measurements

Usage of each thread over the last minute (or the core map per socket, with who is pinned to each
one), processor temperature, **disks** (read, write, % active) and **network** (download, upload)
over the last minute, memory and governor per socket, allocations on the other socket, and the
**latency and bandwidth** measured between the sockets (`numapilot bench` or **Measure now**).
**Measure cores** (`numapilot bench-cores`) measures cache latency per core and, when the difference
is larger than the noise, makes core choices prefer the fastest ones.

![Map & measurements](docs/mapa.png)

### Graphics cards

For each card: temperatures (edge, hotspot, memory), usage, VRAM, 1 h/6 h/24 h history, PCIe link
and Resizable BAR.

- **Fan**: the card's automatic mode, **curve** (temperature → %) or **fixed**; on RDNA 3/4 it uses
  the curve stored in the firmware. At 95 °C it goes to 100% in any mode.
- **Power**: limit in W within the card's minimum and maximum; **power saving when idle**.
- **Clock and voltage**: 3-point curve (MI50/Vega 20, RDNA 1), **voltage offset** (RDNA 2, 3 and 4)
  or, on NVIDIA, locked clock + curve offset through NVML.
- **OverDrive** (AMD, needed for clock/voltage and for the fan on RDNA 3/4): button in the tab or
  `sudo numapilot boot overdrive on`. It writes `ppfeaturemask` to `/etc/modprobe.d` (survives
  kernel updates) and rebuilds the boot image; reboot.
- **Automatic undervolt** (**Find the undervolt automatically** or `numapilot undervolt GPU`):
  lowers the voltage (AMD, 10 mV steps) or raises the curve with the clock locked (NVIDIA), with
  1 min of load (`vkmark`/`glmark2`) per step; it fails if the test crashes or the kernel logs a GPU
  reset. It goes back one step of margin, confirms for 2 min and saves. If the PC freezes, it comes
  back with the last good value.
- **NVIDIA driver**: which series fits, what is installed and the **Install official driver** and
  **Update** buttons (CachyOS's `chwd`; `numapilot driver status|install|update`).
- **Community boards** (BC-250, BC-160): see [BC-250 and BC-160](#bc-250-and-bc-160).
- Tray (and phone) alert when a GPU goes over 90 °C.

![Graphics cards](docs/gpus.png)

### Machine

- **One-click modes** (`numapilot machine mode game|ai|quiet|normal`): *Game* (the card's
  socket in `performance`, uncore at maximum, no NUMA balancing, LAVD in gaming mode), *AI* (both
  sockets in `performance`, THP `always`), *Quiet* (no turbo, power saving, limited power).
  Automatic **per program** (while it runs) and **by schedule**; on a laptop, by AC power/battery.
- **Per socket**: governor, energy bias (EPB/EPP), minimum and maximum frequency, **uncore** and
  **power limit** (RAPL, PL2), with live power draw and temperature.
- **Maximum turbo**: a program alone on a few cores of one processor so the clock reaches the
  highest turbo step (servers with 2 processors); `numapilot turbo` shows the processor's table.
- **Memory**: NUMA balancing, `zone_reclaim`, THP, hugepages per socket. **sched_ext** through
  `scxctl`.
- **Motherboard fans** (nct67xx, it87...) in automatic, curve or fixed; IPMI on servers.
- **Processor mitigations** one by one (only the ones that affect yours), with risk and gain; and
  **kernel parameters** without editing the bootloader by hand (Limine, systemd-boot, GRUB, rEFInd;
  with a backup; `sudo numapilot boot cmdline apply +pci=realloc`). They apply after a reboot.
- **Energy**: power right now, kWh and cost for the day and the month.
- **Hardware health**: disk SMART, ECC (EDAC), errors on cards with ECC, battery wear.
- **Wake over the network** (Wake-on-LAN).
- **Laptop**: see [Laptop](#laptop).

![Machine](docs/maquina.png)

### Lab, AI server and Streaming

- **Lab**: container with JupyterLab, VS Code (browser or the PC's own through SSH), PyCharm and a
  terminal, with PyTorch on the GPU and the data and ML libraries; lists the containers and the
  apps in each. Details in [AI and lab](#ai-and-lab).
- **Automation: n8n + Nod**: one button turns on [n8n](https://n8n.io) (workflows) and
  [Nod](https://github.com/n8n-io/nod) (n8n's open-source AI agent, which builds and tests n8n
  workflows) in containers, then "Open" buttons for each web page (the Nod button copies its access
  token). Nothing starts at boot (`--restart no`, and a Compose override with `restart: "no"` for
  Nod). n8n runs on Docker or Podman; Nod needs Docker Engine 25+ with Compose v2 and is built from
  its repository the first time. When both run on Docker, Nod reaches n8n at `http://n8n:5678`.
  Without Docker, an **Install Docker** button opens a terminal that installs `docker`,
  `docker-compose` and `docker-buildx`, turns on `docker.socket` (Docker starts only when used)
  and adds you to the `docker` group. CLI: `numapilot automation up|down|update|status|token|install-docker`.
- **Data science (Jupyter + conda)**: a light stand-in for Anaconda on any PC with Podman or
  Docker: the `quay.io/jupyter/datascience-notebook` image (JupyterLab, conda and mamba, pandas,
  scikit-learn, matplotlib, statsmodels..., R and Julia). Your folder (default `~/datasci`) is
  `work` in Jupyter; conda environments and kernels live in the `numapilot-datasci-home` volume
  and survive updates. JupyterLab on `127.0.0.1:8890` with a token; buttons to open it, copy the
  server address (VS Code, PyCharm) and open a terminal for the course's `conda` commands. Only
  runs when turned on (`--restart no`). No GPU: deep learning goes to the lab above. CLI:
  `numapilot datasci up [--dir FOLDER]|down|update|status|url|spyder|pycharm`.
  **Spyder in the container**: the Spyder button (and `numapilot datasci spyder`) opens Spyder from
  the container on your screen (X11/Xwayland), side by side with JupyterLab, same folder and
  libraries; it is installed when the container is created (checkbox "install Spyder when
  creating") or on first use. Its menu shortcut "Spyder (nickname)" comes with "Create shortcuts in
  the menu".
- **Menu shortcuts**: "Create shortcuts in the menu" (Lab and AI server tabs, `numapilot shortcuts
  create`) makes a "numapilot AI" submenu with one shortcut per tool created on this PC: AI chat,
  JupyterLab, VS Code (browser and PC app), PyCharm, terminals, Spyder, n8n, Nod and the CPU
  models. A shortcut turns its container on when it is off, opens the tool in its own window (a
  Chromium-family browser with `--app`, or Firefox with a separate profile) and turns the container
  off again when the window closes, only if the shortcut turned it on and no other shortcut still
  uses it. Each shortcut shows its container's nickname between parentheses: "Container nicknames" (or
  `numapilot shortcuts name datasci MBA`) (default: the real name) changes it and renames the shortcuts already made; the
  container itself keeps its name. "update" adds new tools and removes the ones that are gone.
- **New container** (Lab tab, "My containers" → "New container…", or `numapilot box`): a wizard
  with a short guide that creates a container from a ready template: JupyterLab (Python, R or
  PyTorch on the CPU), VS Code in the browser, Open WebUI (chat for the AI server), PostgreSQL, and
  Ubuntu or Fedora boxes (distrobox). Pick the template, a nickname (shown between parentheses in
  the menu, changeable later), the real name and the PC folder; the command is shown before it
  runs. Pages listen only on 127.0.0.1, passwords are generated and kept in
  `~/.config/numapilot/box-secrets.env` ("copy password"), and the new container gets its own menu
  shortcut (turns on, opens, turns off). CLI: `numapilot box templates|list|new --template T [NAME]
  [--nick NICK] [--dir FOLDER]|remove NAME [--data]`.
- **Container programs and terminal**: every container in "My containers" (and the lab and data
  science ones) has **Terminal** (turns it on, opens a shell inside, turns it off again) and
  **tools…**, a window with every program that has a menu entry inside the container (GParted in an
  Ubuntu box, PyCharm...). Mark **menu** for a shortcut in "numapilot AI" or **tab** for a button in
  the Lab and AI server tabs; both open the program on this screen (X11/Xwayland, or `distrobox
  enter`) and turn the container off when it closes. CLI: `numapilot box tools|pin|unpin|pinned`.
- **PyCharm Community in a container**: the PyCharm button of the data science block (`numapilot
  datasci pycharm`, or "Install PyCharm Community" in any container's tools window, `numapilot box
  pycharm NAME`) downloads PyCharm from JetBrains once (SHA-256 checked, cached in
  `~/.cache/numapilot/pycharm`), installs it in the container's home (kept when the container is
  recreated) and adds its shortcut "PyCharm Community (nickname)".
- **Shortcuts tab**: every shortcut numapilot made, in one place (saved choices, AI and lab
  tools, my containers, container programs), with Open, remove and search. They still show in
  their own tabs.
- **AI server**: picks the `.gguf` model, the GPUs and the context; start/stop; chat and API address
  (OpenAI-compatible); **Optimize (tokens/s)**. **Saved models**: one button per model with its
  own cards, context, arguments and container image (another llama.cpp build); "After a reboot"
  chooses whether the server comes back by itself or only runs when started. **CPU models**:
  Indra OCR, Parakeet Redux (speech to text), EmbeddingGemma 2 and Pocket TTS, each installed
  in its own Python environment and started by a button as a local page + API (never at login),
  with its socket, cores, hyper-threading and priority.
- **Local servers** (top of the AI server tab): one on/off button for each AI program installed on
  this PC outside the llama.cpp container (Strata, ComfyUI...). The button shows off, loading or on;
  nothing starts with the PC. "Fills the card" turns the others like it off first. CLI:
  `numapilot local-server list|on NAME|off NAME|remove NAME|add NAME --port PORT --command COMMAND
  [--about TEXT] [--exclusive]`.
- **AI agent** (AI server tab, below the local servers): [Hermes Agent](https://github.com/NousResearch/hermes-agent)
  (Nous Research, MIT) on one of this PC's LLMs, the llama.cpp AI server or a local server. The
  button turns the chosen model on first if it is off, points Hermes at it (`hermes config set`,
  custom OpenAI-compatible endpoint) and runs its gateway as a transient user unit (web page on
  :9120, also a "terminal" button); it never starts with the PC, and turning it off leaves the model
  on. "Install" runs the official installer in a terminal. Use a model with tool calling (Qwen 4,
  Gemma 4...). CLI: `numapilot agent status|install|on [SOURCE]|off|log|sources`.
- **Streaming**: turns on Sunshine and picks the GPU and the encoder (VA-API, NVENC, Quick Sync or
  software).

![Lab](docs/laboratorio.png)

### Settings and Tests

- **Phone panel** (QR code), **My other PCs**, **phone notifications**, tray, **language**, weekly
  ROCm update, boot options, **Windows virtual machine**, backup and **Update numapilot**.
- **Tests**: manual script with only this machine's items; **Generate report** puts together the
  answers, the self-test and the logs.

## Command line

| Command | What it does |
|---|---|
| `numapilot status` / `topo` | programs managed right now / nodes, cores, RAM and GPUs |
| `numapilot run [--cpu …] [--gpu …] -- program` | starts a program with the chosen processor, memory and GPU (see below) |
| `numapilot pin PID --cpu 1` | moves a program that is already running |
| `numapilot profile list\|set\|rm` | saved choices per program |
| `numapilot startup …` / `numapilot services …` | startup / services |
| `numapilot apps …` | installed apps, removal and upkeep |
| `numapilot machine mode game\|ai\|quiet\|normal` | machine modes (game, AI, quiet, normal) |
| `numapilot turbo` / `numapilot bench-cores` | turbo table and awake cores / cache latency per core |
| `numapilot undervolt GPU` | automatic undervolt |
| `numapilot gpu-test` | checks that each card choice lands on the right card |
| `numapilot boot status\|overdrive on\|gpu-memory N\|cmdline …` | boot options |
| `numapilot steam enable\|disable\|list` | numapilot in the launch options of every Steam game |
| `numapilot steam command GAME [--gpu CARD]` | prints the launch options to paste in Steam for one game (works with Steam open), optionally forcing a card |
| `numapilot clock [PROGRAM] [--watch]` | the clock a program is really getting: MHz of the CPUs its threads ran on, and clock, level, load and power of the card it renders on |
| `numapilot upscale fetch\|status\|install\|remove APPID` | OptiScaler per game |
| `numapilot upscale check` · `upscale install APPID\|FOLDER --fsr4 [--gpu GPU] [--watermark]` | FSR 4 INT8 on the game's card |
| `numapilot tune start\|status\|apply GAME` | FPS optimizer |
| `numapilot peers add\|list\|remove\|wake\|pull\|backup` | other PCs |
| `numapilot web` | phone panel |
| `numapilot driver status\|install\|update` | NVIDIA driver |
| `numapilot hybrid …` / `numapilot autostart igpu\|normal` | laptop NVIDIA |
| `numapilot vm check\|prepare\|unprepare\|create` | Windows VM with its own card |
| `numapilot board status` / `recipes show\|update` | special boards and community recipes |
| `numapilot doctor [--report]` / `selftest` / `log` | diagnosis, self-test, logs |
| `numapilot backup` / `self-update [run]` | backup / update |
| `gfx906-rocm …` | ROCm, lab and AI server (see [AI and lab](#ai-and-lab)) |

`numapilot --help` and `numapilot COMMAND --help` show every option. Messages follow the language
chosen in the interface (or `NUMAPILOT_LANG=pt`, or a Portuguese system locale); command names and
`--help` are always in English. The Portuguese command names from older versions (`inicio`,
`servicos`, `autoteste`, `mode jogo`...) are still accepted.

## Server with 2 processors

### Automatic mode

The service watches the user's programs and, for each one:

| Situation | What it does |
|---|---|
| Matches a rule in the config | applies it right away, before much memory is allocated |
| Child of a program with a rule (game started by Steam) | inherits the decision |
| Opens a GPU | goes to the **socket connected to that GPU** |
| Uses CPU (≥ 0.5 core for 3 s) with no GPU | goes to the **least busy socket** with free RAM |
| Uses ≥ 85% of the socket's CPUs for 10 s | **expands to both sockets** and remembers it |
| Expanded, but using < 30% for 2 min | goes back to 1 socket |
| Seen before | starts in the learned place |

As root, it gets a notice from the kernel for every program started (proc connector), so memory is
born on the right socket. It does not touch system processes, anything that set its own affinity
(`taskset`) or pinned programs. `numapilot learned` shows what it learned;
`journalctl -u numapilot -f` shows the decisions.

### Choosing on start (`numapilot run`)

The GPU can only be chosen when the program starts (through environment variables):

```bash
numapilot run -- blender                                 # automatic
numapilot run -n -- llama-server -m x.gguf               # only shows what it would do, and why
numapilot run --gpu display --cpu gpu -- ./game          # graphics card + its socket
numapilot run --gpu gfx906-1 --use graphics -- %command% # game rendered on an MI50
numapilot run --gpu compute:all --cpu all -- python train.py
numapilot run --cpu all --mem interleave -- ./database
```

| Option | Values |
|---|---|
| `--cpu` | `auto`, `all`, `gpu`, `0`, `1`, `0,1`, `cpus:0-21` |
| `--gpu` | `auto`, `display`, `compute`, `compute:2`, `compute:all`, `none`, alias or PCI |
| `--mem` | `local` (default), `interleave`, `bind` |
| `--use` | `auto`, `graphics`, `compute` |
| `--out-gpu` | card that runs gamescope (upscaling, frame generation on the output card, monitor) |

On automatic, the card with the monitor goes to graphical programs and the compute ones (MI50) to
AI (`llama-*`, `ollama`, `comfyui`, `vllm`, `whisper*`...), always the least busy. It sets
`DRI_PRIME`, `MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE`, `ROCR_VISIBLE_DEVICES`,
`CUDA_VISIBLE_DEVICES` and NVIDIA PRIME, and exports `NUMAPILOT_CPUS`,
`NUMAPILOT_MEMS` and `NUMAPILOT_RENDER` for scripts and containers.

### Permanent rules

`/etc/numapilot.toml` (commented example included), then `sudo systemctl restart numapilot`:

```toml
[aliases]
"0000:03:00.0" = "rx470"

[[rule]]
name = "games"
match = ["steam", "*.exe", "gamescope"]
cpu = "gpu"        # the graphics card's socket
gpu = "display"
reserve = true     # automatic mode keeps other heavy loads off this socket
```

Interrupts from GPUs, network cards and NVMe go to each device's socket (`device_irq`).

### Games on a 2-processor server

| Problem | Cause | What the **Game** profile does |
|---|---|---|
| Game does not start or the anti-cheat blocks it | the game sees 88 threads | `WINE_CPU_TOPOLOGY` makes Proton see only the allowed cores |
| Very low FPS | threads and memory spread over both sockets | 1 socket (the GPU's), physical cores, local memory, high priority, reserved cores |
| Refuses to render on one card and display on another | card without a monitor or on the other socket | only the chosen GPU stays visible and a warning asks you to connect the monitor to it |

DirectX runs through Proton (DXVK/VKD3D → Vulkan), so everything that holds for Vulkan holds for
both. To play **on an MI50**: choose "gfx906-N — game/graphics" (with the monitor on the MI50, or
PRIME to the RX 470). **Lossless Scaling** (lsfg-vk), in the profile's Presentation block: "on the game's
card" (lsfg-vk in the game, with your own lsfg-vk settings) or "on the output card" (lsfg-vk only
inside gamescope, with its SDL backend and a config of numapilot's own in
`~/.local/state/numapilot/lsfg-vk-output.toml`; your `conf.toml` is only read). **Install Lossless Scaling through Steam first**: lsfg-vk needs it bought and installed, on the
`lsfg-vk` branch (Properties → Betas); `numapilot lsfg` (and the panel in Adjust → Presentation
and at the top of Settings) shows what is missing and installs it from the AUR (`lsfg-vk`) in a terminal.
Its settings: `lsfg-vk-ui` or `~/.config/lsfg-vk/conf.toml`.
Two more frame generators that need no Lossless Scaling, the ones GOverlay installs (Frame
Generation tab), also in the Presentation block, both inside the game on its card: **MAKO FG**
(MAKO Renderer, open model, 2–5×, started through its `mako-launch` with an environment-only
profile) and **afmf-linux** (AMD Fluid Motion Frames style 2× from the picture, off under the
minimum base FPS). numapilot only finds their Vulkan layers and sets their variables; it ships
none of them. `numapilot upscale check` shows which are installed.

## AI and lab

`gfx906-rocm` (name kept for compatibility; its messages are still in Portuguese) detects the PC's
compute stack and uses the right images, always validating before updating and rolling back
automatically:

| Stack | Cards | Lab (PyTorch) | AI server (llama.cpp) |
|---|---|---|---|
| `gfx906` | MI50, Radeon VII | community images (mixa3607/ML-gfx906) | community gfx906 build |
| `rocm` | RX 6000/7000/9000, RDNA 3.5 APUs | `rocm/pytorch` | `llama.cpp:full-rocm` |
| `cuda` | NVIDIA | `pytorch/pytorch` | `llama.cpp:full-cuda` |
| `vulkan` | BC-250, BC-160, Intel, others | PyTorch on the CPU | `llama.cpp:full-vulkan` |

```bash
sudo pacman -S podman
gfx906-rocm lab up            # lab: JupyterLab :8888, VS Code :8443, SSH :2222
gfx906-rocm lab test          # does PyTorch see the GPUs? does it compute on each one?
gfx906-rocm llm up model.gguf    # AI server (models in ~/models)
gfx906-rocm llm tune model.gguf  # finds the fastest combination (tokens/s)
gfx906-rocm check             # is there a new version? (changes nothing)
gfx906-rocm lab update        # builds alongside, validates on the GPUs and only switches if it passes
gfx906-rocm history           # each update with its result and performance
```

- **Lab**: numpy, pandas, polars, duckdb, scikit-learn, xgboost, lightgbm, transformers, datasets,
  accelerate, peft, lightning, timm, JupyterLab, code-server, ruff, pytest; projects in `~/lab`,
  models in the host's Hugging Face cache. The image's PyTorch stays pinned.
- **Updates that do not break things**: each new version is validated in a separate container (GPU
  results equal to the CPU's, VRAM, performance; more than 10% slower is refused) before switching.
  `gfx906-rocm hold` pins a component; the weekly check can just notify or install right away.
- **Native ROCm for the MI50** (side by side in `/opt/rocm-gfx906`, without touching the system's
  ROCm): `sudo gfx906-rocm update|rollback|list|prune`, `eval "$(gfx906-rocm env)"`.
- With numapilot, the container gets only the chosen GPUs and the cores and memory of their socket:
  `numapilot run --gpu gfx906-1 --use compute -- gfx906-rocm lab up`.
- To start it at boot, use the **Startup** tab → + Add → Command.

![Updates](docs/atualizacoes.png)

## Laptop

- Games go to the dedicated card on automatic; the integrated one shows the image.
- **Battery**: charge, power draw, health, stop charging at 80%, power profile, automatic mode on
  AC power and on battery.
- **NVIDIA only when needed** (`numapilot hybrid auto|hybrid|integrated|leave`): always
  available (sleeps when nobody uses it), off (the service removes the card from the system) or
  automatic (AC power/battery). It shows who keeps the card awake (the service also sees KWin and
  system services) and which card each display is on.
- **Desktop only on the integrated GPU** (KDE; Machine → Laptop, or
  `numapilot hybrid desktop integrated|all`): KWin opens the NVIDIA and keeps it awake all the
  time, and the card cannot leave the system while it does. With this on, at each login with no
  screen on an NVIDIA output (HDMI on the Nitro 5) KWin uses only the integrated GPU: the NVIDIA
  sleeps, games set to it still run on it, and the "off" mode can remove it. With a screen on the
  HDMI at login the desktop uses both cards as usual, so using the HDMI means plugging the cable
  and logging out and in. A user file, no password (`~/.config/plasma-workspace/env`).
- **Everything that starts with the system on the integrated GPU** (`numapilot autostart igpu`),
  Xwayland on the integrated GPU only, and programs on the integrated GPU that do not load the
  NVIDIA driver.
- **Ryzen**: power limits through `ryzenadj` (reapplied when the firmware changes them). **Acer
  Predator/Nitro** with [Linuwu-Sense](https://github.com/0x7375646F/Linuwu-Sense): fans, charge
  limit, keyboard light, RGB.

![NVIDIA and laptop](docs/nvidia.png)

## BC-250 and BC-160

The community recipes (`recipes/default.toml`, updatable with `sudo numapilot recipes update`)
teach numapilot about special boards.

**BC-250** (Graphics cards → community tweaks):

- **★ BC250 Control Center** featured: the
  [community program](https://github.com/movacx/bc250-control-center) that manages **cores, CUs,
  frequencies and voltages** (GPU governor and voltage lab, CPU overclock, fan, 40 CUs live,
  8 cores, TTM). One button installs it from the author's `-git` package and then becomes **Manage
  cores, CUs, frequencies and voltages**.
- **Other programs** (umr, bc250-cu-live-manager, bc250-core-unlock, bc250-core-cu-unlock,
  bc250_smu_oc, BC250-Telemetry), always on the newest version: from the AUR `-git` or by git in
  `~/.local/share/numapilot/comunidade` (commands in `~/.local/bin`); **Update** rebuilds or runs
  `git pull`. The unlock EFI and the memory temperature only have a link (they touch the boot or
  the SMU).
- **Now**: cores (6 or 8) and CPU clock, CUs (24 or 40) and GPU clock. The CUs come from BC250
  Control Center's live reading, from the kernel that already unlocks all 40
  (`bc250_cc_write_mode=3`) or from boot; it says whether the 8 cores survive unplugging
  (biosmod/EFI) or not.
- **Diagnosis**: kernel (versions that break the GPU), minimum Mesa, clock governor,
  `amd_iommu=off`; scrambled telemetry with 8 cores (with the right fix for the running kernel);
  reliable clock from hwmon.
- **Governor**: install, enable and edit the configuration (with a backup and automatic rollback).
- **Memory for the GPU (AI)**: `sudo numapilot boot gpu-memory 14` frees up to ~14 GB for the GPU
  (models up to ~14B); the AI server sets `GGML_VK_PREFER_HOST_MEMORY`.
- Sunshine with software encoding (no video encoder).

**BC-160**: no video output; render on it and display through the other card.

![BC-250](docs/bc250.png)

## Games

- **Steam on every game** (`numapilot steam enable` or the Steam menu in the Programs tab): puts
  `numapilot run --` before `%command%` keeping what was already there; Steam must be closed.
- **gamescope per game**: game and output resolution, FPS limit, FSR, on the same chosen GPU or
  on another one ("gamescope card"; `numapilot run --out-gpu gfx906-1`): the game renders on its
  card and gamescope upscales and shows the image on the other. Two cards of the same model (the
  MI50s) are told apart by the PCI address.
- **Own upscaler and frame generation on the second card** (in progress, plan in
  [docs/PRESENT-CHAIN.md](docs/PRESENT-CHAIN.md)): `numapilot present-bench --gpu gfx906-1
  --game-gpu gfx906-0` measures SRVGGNetCompact and RIFE (ncnn on Vulkan) per frame on the
  output card, adds the copy between the cards and says whether the chain fits in one real frame;
  `--compute` times the upscaling models as Vulkan compute on the card (GPU time, no files).
  Anime4K CNN S/M/L, ArtCNN C4F16/C4F32 and FSRCNNX (downloaded on first use, LGPL) are upscaling
  models of the presentation block: gamescope draws the game with integer nearest scaling and a
  Vulkan layer in gamescope (`layer/`) takes the game's frame back from it and upscales it 2× at
  present. An optional temporal pass (motion estimated from the picture, FSR 2 style blending)
  steadies the picture on top of any of them, and the same motion makes numapilot's own frame
  generation (engine "block matching", 2×): the frame halfway between each two, made and shown
  on the output card.
- **Upscaling per game** (in Adjust…), depending on the card:

| Mode | For | How |
|---|---|---|
| FSR 4 | RDNA 4 (RX 9000) | `PROTON_FSR4_UPGRADE=1` |
| FSR 4 for RDNA 3 | RX 7000 | `PROTON_FSR4_RDNA3_UPGRADE=1` |
| Newest FSR 3.1 / DLSS / XeSS | whatever the game already supports | `PROTON_*_UPGRADE` |
| OptiScaler | any card | `dxgi.dll` in the game's folder (the original is restored on removal); experimental FSR 4 INT8 |
| FSR 4 INT8 on the game's card | MI50/Vega 20, BC-250, RDNA 2/3 | OptiScaler 10 + an FSR 4.1 DLL made for the card (BC250 FSR4 for wave32, its wave64 rebuild from fsr4-gfx803 for Vega 20), downloaded on the PC and checked by SHA-256; `numapilot upscale check` says what each card gets |

  Do not use OptiScaler in online games (anti-cheat). FSR 4 runs inside the game, so only games
  with DLSS, FSR 2+ or XeSS. With two cards, combine it with the presentation block: the game
  upscales on its card and lsfg-vk ("Lossless Scaling on the output card") generates frames on the
  other. No DLL is kept in this repository: numapilot downloads them from their projects.
- **ANR FG** (Apex Neural Rendering, closed beta): neural frame generation that takes the place of
  DLSS Frame Generation in Proton games that offer it, on the game's card. The **ANR** tab lists
  the games it is in; **+** asks for the game's `.exe`, downloads ANR's package from Apex's GitHub
  release (SHA-256 checked, with their OptiScaler build) and copies it there (numapilot's FSR 4 in that game
  is removed first); **Remove** restores the folder. Supported by Apex on RDNA 1–4, Steam Deck, RTX 20+/GTX 16 and Arc; MI50 (Vega 20)
  and BC-250 are not in their list but should run (untested). CLI: `numapilot anr check | list |
  install|remove APPID|FOLDER|EXE [--steam]`.
- **FPS optimizer**: tests settings (cores, sockets, cards) each time the game starts, measures 60 s
  with MangoHud and picks the best (favoring the 1% low).
- **From the phone**: lists the Steam games with **Open** and **Start Sunshine**; with Wake-on-LAN
  you can turn the PC on, start the game and connect with Moonlight from the couch.
- **Windows VM with its own card** (games with anti-cheat that do not run on Proton):
  `numapilot vm check`, `sudo numapilot vm prepare GPU`, `numapilot vm create NAME --gpu GPU --iso Win11.iso`.

![FPS optimizer](docs/otimizar.png)

## Several PCs and phone

- **Phone panel** (Settings → Phone panel, QR code): temperatures, usage, programs with one-tap
  profiles, lab and AI. Protected by a token; away from home, use a VPN (Tailscale) instead of
  opening port 8577. The panel follows the language chosen on the PC.
- **My PCs** (`numapilot peers add "http://IP:8577/?t=..." NAME`): all PCs in one panel, 24 h chart,
  each one's version, **Wake** (Wake-on-LAN), copy profiles, daily backup in
  `~/numapilot-backups/NAME/`; `/metrics` in Prometheus format.
- **Phone notifications** through [ntfy](https://ntfy.sh): hot GPU, disk/memory problem, AI server
  that stopped, PC that left the network, undervolt done.

## Diagnosis and tests

- `numapilot doctor` tests on the real hardware (NUMA, cgroups, service, each GPU, Vulkan/OpenGL,
  groups, tools, Steam, special boards) and gives the command that fixes each problem.
  `numapilot doctor --report` saves a report to send.
- `numapilot selftest` checks everything without changing anything and writes
  `~/numapilot-autoteste-MACHINE-DATE.txt`.
- **Tests** tab and [docs/TESTES.md](docs/TESTES.md) (still in Portuguese): manual script per machine.
- `numapilot log`: what the service, the interface and the commands did.

## Limitations

- The service changes the processor and memory of running programs, but the GPU only on start.
- Vulkan compute programs choose the GPU by their own index (`GGML_VK_VISIBLE_DEVICES`); numapilot
  does not set that yet.
- sched_ext and ananicy-cpp coexist with numapilot (they respect the affinity); it is worth
  measuring with and without.
- RAM frequency and timings can only be changed in the BIOS.
- Network per program is not shown (the kernel does not report it without eBPF).
- Still in Portuguese, being translated: `gfx906-rocm`, the
  comments in the sample config files, the test guide and the older changelog entries.

## Development

Rust (2024 edition). The interface uses egui; the tray, ksni. Contributions are welcome, in
English.

```
src/main.rs        command line
src/daemon.rs      service: automatic mode, rules, applying the settings
src/ctl.rs         control socket (interface and CLI talk to the service)
src/topo.rs        NUMA nodes, cores, RAM, GPUs
src/decide.rs      GPU + socket decision (numapilot run)
src/procfs.rs      /proc, affinity, memory policy, migration
src/procevents.rs  instant notice of new programs (proc connector)
src/procctl.rs     protected end; GPU per process (fdinfo)
src/iostat.rs      disk and network (diskstats, /sys/class/net, /proc/PID/io)
src/startup.rs     startup (autostart, KDE session, systemd)
src/services.rs    systemd services
src/profiles.rs    choices per program;  src/cgroup.rs  cgroups per program
src/gpuctl.rs      sensors, fan, power, OverDrive, ReBAR;  src/nvctl.rs, nvml.rs  NVIDIA
src/undervolt.rs   automatic undervolt
src/cpuctl.rs      C-states, turbo, frequency, EPB/EPP, uncore, RAPL
src/turbo.rs, corebench.rs   turbo table and cache latency per core
src/machine.rs     machine modes and settings;  src/fans.rs  motherboard fans
src/cmdline.rs     kernel parameters and mitigations;  src/bootcfg.rs  modprobe.d
src/notebook.rs, hybrid.rs, ryzen.rs, acer.rs, autostart.rs   laptop
src/boards.rs, recipes.rs   special boards and recipes (recipes/default.toml)
src/health.rs, energy.rs, history.rs, notify.rs   health, energy, history, notifications
src/web.rs, peers.rs        phone panel and other PCs
src/steam.rs, tuner.rs, upscale.rs   games
src/containers.rs, labcfg.rs        lab and AI server (packaging/gfx906-rocm)
src/vm.rs          VM with VFIO
src/doctor.rs, selftest.rs, log.rs   diagnosis, self-test, logs
src/i18n.rs, i18n_pt.rs  language and Portuguese texts (service and CLI)
src/bin/numapilot-gui/   interface (one tab per file), tray and its Portuguese table (i18n_pt.rs)
container/         lab image
```

English is the language of the code. Text shown to the user goes through `tr("text")` with its
pair in the Portuguese table, or `tf!("text {}", "texto {}", value)` when it has values. Tests fail
when a `tr()` text has no Portuguese pair.

`cargo test` runs the tests, with several machines simulated by a fake sysfs (`NUMAPILOT_SYSFS`).
The README screenshots come from `tools/capturas` (fake server, laptop and BC-250, on a virtual
display); see the README there. The CI (GitHub Actions) runs formatting, tests, clippy, a build
without the interface and shellcheck on every push. Changes are in the [CHANGELOG](CHANGELOG.md).

## License and credits

[MIT](LICENSE) © 2026 Lucas Fracaro. The [Inter](https://github.com/rsms/inter) font, bundled in
the interface, is by The Inter Project Authors, under the
[SIL Open Font License 1.1](assets/fonts/OFL.txt).

BC-250 support uses community knowledge, especially from
[BC250 Control Center](https://github.com/movacx/bc250-control-center) (MIT, Herlin Chavarria):
the SMU metrics table, CUs unlocked by the kernel and persistence of the 8 cores. ROCm and the
gfx906 images come from [mixa3607/ML-gfx906](https://github.com/mixa3607/ML-gfx906) and TheRock.

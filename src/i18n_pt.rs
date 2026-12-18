//! English → Portuguese table (texts with values in the middle use `tf!` in the code itself).

pub const PT: &[(&str, &str)] = &[
    ("breathing", "respiração"),
    ("Boot animation and sound", "Animação e som ao ligar"),
    (
        "until the battery reaches 10, 20 or 30% (0 = no)",
        "até a bateria chegar a 10, 20 ou 30% (0 = não)",
    ),
    ("USB charging while off", "Carregar USB desligado"),
    ("after 30 s of no use", "depois de 30 s sem usar"),
    ("Turn off the keyboard light", "Apagar a luz do teclado"),
    (
        "less ghosting in fast motion",
        "menos rastro em movimento rápido",
    ),
    ("Display overdrive", "Overdrive da tela"),
    (
        "extends battery life when it stays plugged in",
        "aumenta a vida da bateria quando fica na tomada",
    ),
    ("Stop charging at 80%", "Parar de carregar em 80%"),
    (
        "0,0 = automatic; 100,100 = maximum",
        "0,0 = automático; 100,100 = máximo",
    ),
    ("Fans (CPU, GPU %)", "Ventoinhas (CPU, GPU %)"),
    (
        "only for laptops with an integrated card + NVIDIA",
        "só para notebook com placa integrada + NVIDIA",
    ),
    (
        "Restore finished. If the backup had OverDrive or kernel parameters, reboot.",
        "Restauração concluída. Se o backup tinha OverDrive ou parâmetros do kernel, reinicie.",
    ),
    (
        "enable with systemctl --user enable --now",
        "ligue com systemctl --user enable --now",
    ),
    (
        "OverDrive option restored: rebuilding the boot image.",
        "Opção do OverDrive restaurada: refazendo a imagem de boot.",
    ),
    (
        "to restore the system settings, run with sudo",
        "para restaurar as configurações do sistema, rode com sudo",
    ),
    (
        "file without a manifest: not a numapilot backup",
        "arquivo sem manifesto: não é um backup do numapilot",
    ),
    (
        "could not open the backup file",
        "não consegui abrir o arquivo de backup",
    ),
    (
        "there is no configuration to save yet",
        "não há nenhuma configuração para guardar ainda",
    ),
    ("tar failed", "tar falhou"),
    (
        "no governor service enabled",
        "nenhum serviço de governor ligado",
    ),
    ("no governor installed", "nenhum governor instalado"),
    (
        "needs root (the interface button asks for the password)",
        "precisa de root (o botão da interface pede a senha)",
    ),
    (
        "Done. Reboot the computer to apply. Kernel updates keep the option.",
        "Pronto. Reinicie o computador para valer. Atualizações do kernel mantêm a opção.",
    ),
    (
        "needs root (use sudo, or the interface button asks for the password)",
        "precisa de root (use sudo, ou o botão da interface pede a senha)",
    ),
    (
        "No initramfs tool found; the file applies when the module loads from disk.",
        "Nenhuma ferramenta de initramfs encontrada; o arquivo vale quando o módulo carregar do disco.",
    ),
    (
        "Done. Kernel updates keep the option.",
        "Pronto. Atualizações do kernel mantêm a opção.",
    ),
    ("It was already off.", "Já estava desligado."),
    ("Nothing changed in the file.", "Nada mudou no arquivo."),
    ("Done. Reboot to apply.", "Pronto. Reinicie para valer."),
    ("Nothing to change.", "Nada a mudar."),
    (
        "bootloader not recognized (Limine, systemd-boot/sdboot-manage, GRUB or rEFInd)",
        "não reconheci o bootloader (Limine, systemd-boot/sdboot-manage, GRUB ou rEFInd)",
    ),
    ("medium", "médio"),
    ("AMD: SRSO and TSA", "AMD: SRSO e TSA"),
    ("only in VMs", "só em VMs"),
    ("low without third-party VMs", "baixo sem VMs de terceiros"),
    (
        "Only for virtual machines (iTLB multihit, VMScape)",
        "Só para máquinas virtuais (iTLB multihit, VMScape)",
    ),
    ("low to medium", "baixo a médio"),
    ("low (faster RDRAND)", "baixo (RDRAND mais rápido)"),
    (
        "high in AVX code (compression, AI on the CPU)",
        "alto em código com AVX (compressão, IA na CPU)",
    ),
    (
        "high when the mitigation uses IBRS",
        "alto quando a mitigação usa IBRS",
    ),
    ("low outside VMs", "baixo fora de VMs"),
    (
        "low outside virtual machines",
        "baixo fora de máquinas virtuais",
    ),
    (
        "All four use the same clearing (VERW): there is only a gain by turning them all off together.",
        "As quatro usam a mesma limpeza (VERW): só há ganho desligando todas juntas.",
    ),
    (
        "medium to high (clearing on every context switch)",
        "médio a alto (limpeza a cada troca de contexto)",
    ),
    (
        "Buffer clearing: MDS, TAA, MMIO, RFDS",
        "Limpeza de buffers: MDS, TAA, MMIO, RFDS",
    ),
    (
        "low (by default it only applies to sandboxed programs)",
        "baixo (por padrão só vale para programas em sandbox)",
    ),
    (
        "Attacks between programs and against the kernel, including through JavaScript.",
        "Ataques entre programas e contra o kernel, inclusive por JavaScript.",
    ),
    (
        "medium (retpoline/IBRS on every indirect call)",
        "médio (retpoline/IBRS em cada chamada indireta)",
    ),
    (
        "Cheap to keep; hardly worth turning off.",
        "Barato de manter; quase não vale desligar.",
    ),
    (
        "A program can read the kernel's memory.",
        "Um programa pode ler a memória do kernel.",
    ),
    (
        "high in disk, network and system calls; medium in games",
        "alto em disco, rede e chamadas ao sistema; médio em jogos",
    ),
    (
        "Fixes external displays (USB-C/MST) flickering when the mouse is on the laptop screen. Uses a bit more battery.",
        "Corrige telas externas (USB-C/MST) piscando quando o mouse está na tela do notebook. Gasta um pouco mais de bateria.",
    ),
    (
        "No Panel Self Refresh (AMD)",
        "Sem Panel Self Refresh (AMD)",
    ),
    (
        "Lower latency all the time, but more heat and idle power. numapilot already does this only while a game runs.",
        "Menor latência o tempo todo, mas mais calor e consumo parado. O numapilot já faz isso só enquanto um jogo roda.",
    ),
    (
        "Always limit the idle states",
        "Limitar os estados de economia sempre",
    ),
    (
        "Avoids drops and latency when waking the cards' link; uses a bit more power.",
        "Evita quedas e latência ao acordar o link das placas; consome um pouco mais.",
    ),
    ("No PCIe power saving (ASPM)", "Sem economia no PCIe (ASPM)"),
    (
        "Fewer periodic interrupts (CachyOS usually has it already).",
        "Menos interrupções periódicas (o CachyOS já costuma usar).",
    ),
    ("No watchdog", "Sem watchdog"),
    (
        "Recommended on the BC-250 (its IOMMU causes freezes). Prevents passing cards to virtual machines.",
        "Recomendado na BC-250 (o IOMMU dela causa travamentos). Impede passar placas para máquinas virtuais.",
    ),
    ("Turn off the AMD IOMMU", "Desligar o IOMMU da AMD"),
    (
        "With the IOMMU on, avoids the DMA translation cost for the cards that stay on Linux.",
        "Com o IOMMU ligado, evita o custo de tradução no DMA das placas que ficam no Linux.",
    ),
    ("IOMMU in passthrough", "IOMMU em passthrough"),
    (
        "Needed to pass a GPU to a virtual machine (VFIO).",
        "Necessário para passar uma GPU para uma máquina virtual (VFIO).",
    ),
    ("Intel IOMMU", "IOMMU da Intel"),
    (
        "May free up Resizable BAR and the whole VRAM visible on X99/C612 boards. On some boards it prevents booting: if that happens, edit the entry in the boot menu and remove the parameter.",
        "Pode liberar o Resizable BAR e a VRAM inteira visível em placas X99/C612. Em algumas placas impede o boot: se acontecer, edite a entrada no menu do boot e tire o parâmetro.",
    ),
    ("Reallocate the PCI windows", "Realocar as janelas PCI"),
    (
        "turn the container on to see the apps",
        "ligue o container para ver os apps",
    ),
    ("no podman/docker", "sem podman/docker"),
    ("podman/docker not installed", "podman/docker não instalado"),
    (
        "could not pin the test to the cores (sched_setaffinity)",
        "não consegui prender o teste nos núcleos (sched_setaffinity)",
    ),
    (
        "there is only one core: nothing to compare",
        "só há um núcleo: nada a comparar",
    ),
    (
        "limit too low (minimum 20 W)",
        "limite muito baixo (mínimo 20 W)",
    ),
    (
        "RAPL unavailable on this socket",
        "RAPL indisponível neste socket",
    ),
    ("uncore unavailable", "uncore indisponível"),
    (
        "uncore unavailable (modprobe intel_uncore_frequency)",
        "uncore indisponível (modprobe intel_uncore_frequency)",
    ),
    (
        "this system does not expose turbo control",
        "este sistema não expõe o controle do turbo",
    ),
    (
        "daemon is not running (systemctl status numapilot)",
        "daemon não está rodando (systemctl status numapilot)",
    ),
    (
        "the card is asleep; it will be applied when it wakes",
        "a placa está dormindo; aplico quando ela acordar",
    ),
    ("learned (2 sockets)", "aprendido (2 sockets)"),
    (
        "affinity set by another program (taskset?)",
        "afinidade definida por outro programa (taskset?)",
    ),
    ("on the ignore list", "na lista ignore"),
    ("system process", "processo do sistema"),
    ("automatic (board chip)", "automática (chip da placa)"),
    ("nothing changed", "nada mudou"),
    ("fan on the curve", "ventoinha pela curva"),
    ("automatic fan", "ventoinha automática"),
    ("factory clock/voltage", "clock/voltagem de fábrica"),
    ("clock/voltage applied", "clock/voltagem aplicados"),
    (
        "clock offset here is NVIDIA only",
        "deslocamento de clock por aqui é só para NVIDIA",
    ),
    ("normal clock", "clock normal"),
    (
        "locking the clock here is for NVIDIA and Intel; on AMD use clock/voltage",
        "travar o clock por aqui é para NVIDIA e Intel; nas AMD use clock/voltagem",
    ),
    (
        "this card does not allow fan control (no pwm1 in hwmon)",
        "esta placa não permite controlar a ventoinha (sem pwm1 no hwmon)",
    ),
    ("invalid governor", "governador inválido"),
    (
        "could not change the governor (cpufreq unavailable?)",
        "não consegui mudar o governador (cpufreq indisponível?)",
    ),
    ("node does not exist", "nó não existe"),
    (
        "nothing to move (the program uses all sockets)",
        "nada a mover (o programa usa todos os sockets)",
    ),
    ("profile applied", "perfil aplicado"),
    ("no profile", "sem perfil"),
    ("process does not exist", "processo não existe"),
    (
        "this process belongs to another user",
        "esse processo é de outro usuário",
    ),
    (
        "learned: uses this socket's GPU",
        "aprendido: usa a GPU deste socket",
    ),
    ("no permission", "sem permissão"),
    ("request in the wrong place", "pedido no lugar errado"),
    ("notifications off", "avisos desligados"),
    ("notifications on", "avisos ligados"),
    ("measurement saved", "medição guardada"),
    ("too small to use", "pequena demais para usar"),
    (
        "  GPU  not using a card (or the driver does not say: NVIDIA)",
        "  GPU  não está usando placa (ou o driver não informa: NVIDIA)",
    ),
    (
        "Could not hold the clock at full speed (service or performance governor missing): the result may vary with the clock.",
        "Não deu para segurar o clock no máximo (falta o serviço ou o governor performance): o resultado pode variar com o clock.",
    ),
    (
        "no performance governor on this PC",
        "este PC não tem o governor performance",
    ),
    ("in use for choosing cores", "em uso na escolha de núcleos"),
    ("invalid measurement", "medição inválida"),
    ("could not read the request", "não consegui ler o pedido"),
    ("Hardware problem", "Problema no hardware"),
    ("manual pin (numapilot pin)", "pin manual (numapilot pin)"),
    ("by scanning", "por varredura"),
    ("instant (proc connector)", "instantânea (proc connector)"),
    ("choice made in the interface", "escolha feita na interface"),
    (
        "no permission to change the affinity",
        "sem permissão para mudar a afinidade",
    ),
    ("on battery", "na bateria"),
    ("on AC power", "na tomada"),
    (
        "The game will use both processors: in games this usually tanks the FPS (NUMA latency).",
        "O jogo vai usar os dois processadores: em jogos isso costuma derrubar o FPS (latência de NUMA).",
    ),
    (" (no hyper-threading)", " (sem hyper-threading)"),
    (
        "chosen GPUs are on different sockets → all nodes",
        "GPUs escolhidas estão em sockets diferentes → todos os nós",
    ),
    (
        "learned: this program does better with both sockets",
        "aprendido: este programa rende mais com os 2 sockets",
    ),
    (
        "known compute program → ROCm GPU",
        "programa conhecido de computação → GPU ROCm",
    ),
    ("Steam game → graphics", "jogo da Steam → gráfico"),
    (
        "profile saved by the graphical interface",
        "perfil salvo pela interface gráfica",
    ),
    ("(unavailable)\n", "(indisponível)\n"),
    ("service (log)", "serviço (log)"),
    ("lspci (tree)", "lspci (árvore)"),
    ("Steam not found", "Steam não encontrada"),
    ("configuration", "configuração"),
    (
        "Interface → Programs → \"Apply to all Steam games\"",
        "Interface → Programas → \"Aplicar em todos os jogos da Steam\"",
    ),
    ("games with numapilot", "jogos com numapilot"),
    (
        "not installed: could not test GPU selection in Vulkan",
        "não instalado: não deu para testar a seleção de GPU no Vulkan",
    ),
    ("Streaming tab", "aba Streaming"),
    ("gamescope per game", "gamescope por jogo"),
    ("FPS optimizer", "otimizador de FPS"),
    ("lab, AI server", "laboratório, servidor de IA"),
    (
        "sudo usermod -aG render,video $USER (and log in again)",
        "sudo usermod -aG render,video $USER (e entre de novo na sessão)",
    ),
    ("user not in the group", "usuário fora do grupo"),
    (
        "Mesa's GPU selection did not work: send me the report",
        "A seleção de GPU do Mesa não funcionou: me mande o relatório",
    ),
    (
        "In the BIOS: \"Above 4G Decoding\" and \"Resizable BAR\" (if present). On old X99/C612 boards, try the pci=realloc parameter",
        "Na BIOS: \"Above 4G Decoding\" e \"Resizable BAR\" (se existir). Em placas X99/C612 antigas, tente o parâmetro pci=realloc",
    ),
    ("PCIe link", "link PCIe"),
    (
        "Link narrower than possible: check the slot (some are x8 or share lanes) and the BIOS",
        "Link mais estreito que o possível: confira o slot (alguns são x8 ou dividem linhas) e a BIOS",
    ),
    (
        "sudo numapilot boot overdrive on (or the button in the Graphics cards tab) and reboot",
        "sudo numapilot boot overdrive on (ou o botão na aba Placas de vídeo) e reinicie",
    ),
    ("unavailable", "indisponível"),
    (
        "unavailable: OverDrive is on, but the driver gives no table for this card",
        "indisponível: o OverDrive está ligado, mas o driver não dá a tabela desta placa",
    ),
    (
        "clock/voltage unavailable (OverDrive on, but the driver gives no table for this card)",
        "clock/voltagem indisponíveis (OverDrive ligado, mas o driver não dá a tabela desta placa)",
    ),
    ("clock/voltage (OD)", "clock/voltagem (OD)"),
    ("power limit", "limite de potência"),
    (
        "On the new AMD cards (RX 7000/9000) the fan is controlled by the firmware \
                 curve, which only shows up with OverDrive on: Graphics cards → OverDrive \
                 (needs a reboot)",
        "Nas placas AMD novas (RX 7000/9000) a ventoinha é controlada pela curva do \
                 firmware, que só aparece com o OverDrive ligado: Placas de vídeo → OverDrive \
                 (precisa reiniciar)",
    ),
    ("no control from the driver", "sem controle pelo driver"),
    ("Rebuild (AUR)", "Recompilar (AUR)"),
    (
        "Rebuilds the package against the current system libraries, in a terminal (may ask for the password)",
        "Recompila o pacote com as bibliotecas atuais do sistema, num terminal (pode pedir a senha)",
    ),
    (
        "no control: OverDrive is off",
        "sem controle: OverDrive desligado",
    ),
    (
        "controlled by the laptop (power profile)",
        "controlada pelo notebook (perfil de energia)",
    ),
    (
        "Check whether the amdgpu module loaded with KFD (dmesg | grep kfd)",
        "Verifique se o módulo amdgpu carregou com KFD (dmesg | grep kfd)",
    ),
    ("does not show up in KFD", "não aparece no KFD"),
    ("connected to this card", "ligado nesta placa"),
    (
        "numapilot: warning: inside Steam game mode the profile's gamescope is not opened (the game already runs in the session's)",
        "numapilot: aviso: dentro do modo Steam o gamescope do perfil não é aberto (o jogo já roda no da sessão)",
    ),
    ("game mode", "modo Steam"),
    (
        "profiles, launch options, FSR 4 and ANR made on the desktop also apply in game mode",
        "perfis, opções de inicialização, FSR 4 e ANR feitos no desktop também valem no modo Steam",
    ),
    (
        "Profile → Presentation → \"Steam game mode: open the nested gamescope anyway\" (experimental), or use what runs inside the game (lsfg-vk, MAKO, afmf) and Steam's scaling filter",
        "Perfil → Apresentação → \"Modo Steam: abrir o gamescope aninhado mesmo assim\" (experimental), ou use o que roda dentro do jogo (lsfg-vk, MAKO, afmf) e o filtro de escala da Steam",
    ),
    (
        "Set it in [gpu_node] in /etc/numapilot.toml",
        "Defina em [gpu_node] no /etc/numapilot.toml",
    ),
    ("identification", "identificação"),
    ("Service", "Serviço"),
    ("control groups", "grupos de controle"),
    ("Send me this report", "Me mande este relatório"),
    ("scanning only", "só por varredura"),
    ("proc connector active", "proc connector ativo"),
    ("instant detection", "detecção instantânea"),
    ("as root", "como root"),
    (
        "See: journalctl -u numapilot -n 50",
        "Veja: journalctl -u numapilot -n 50",
    ),
    ("no response", "sem resposta"),
    ("control socket", "socket de controle"),
    (
        "running: may undo the GPU interrupt tuning",
        "rodando: pode desfazer as interrupções das GPUs",
    ),
    (
        "sudo sensors-detect (lm_sensors package) tells which driver to load, e.g. sudo modprobe nct6775",
        "sudo sensors-detect (pacote lm_sensors) diz qual driver carregar, ex.: sudo modprobe nct6775",
    ),
    ("motherboard fans", "ventoinhas da placa-mãe"),
    (
        "not recognized: kernel parameters only by hand",
        "não reconhecido: parâmetros do kernel só à mão",
    ),
    (
        "Machine → Processor mitigations",
        "Máquina → Mitigações do processador",
    ),
    ("active mitigations", "mitigações ativas"),
    ("scx_loader not installed", "scx_loader não instalado"),
    ("sched_ext scheduler", "escalonador sched_ext"),
    ("kernel default", "padrão do kernel"),
    ("cpuidle unavailable", "cpuidle indisponível"),
    ("idle states", "estados de economia"),
    (
        "measurement only on Ryzen (limits in the BIOS)",
        "só medição no Ryzen (limites pela BIOS)",
    ),
    (
        "measurement only on Ryzen; the limits go through ryzenadj (Machine → Ryzen limits)",
        "só medição no Ryzen; os limites vão pelo ryzenadj (Máquina → Limites do Ryzen)",
    ),
    (
        "measurement only (no limits exposed)",
        "só medição (sem limites expostos)",
    ),
    ("power (RAPL)", "potência (RAPL)"),
    (
        "sudo modprobe intel_uncore_frequency (and echo intel_uncore_frequency | sudo tee /etc/modules-load.d/uncore.conf)",
        "sudo modprobe intel_uncore_frequency (e echo intel_uncore_frequency | sudo tee /etc/modules-load.d/uncore.conf)",
    ),
    ("control unavailable", "controle indisponível"),
    (
        "not collected yet (the service collects 1 min after starting)",
        "ainda sem coleta (o serviço coleta 1 min depois de iniciar)",
    ),
    ("Health", "Saúde"),
    ("smartctl not installed", "smartctl não instalado"),
    ("disks (SMART)", "discos (SMART)"),
    (
        "sudo systemctl disable --now irqbalance (optional)",
        "sudo systemctl disable --now irqbalance (opcional)",
    ),
    (
        "on: it spreads the interrupts and the service reapplies every 5 min",
        "ligado: ele espalha as interrupções e o serviço reaplica a cada 5 min",
    ),
    ("Interrupts", "Interrupções"),
    ("disks and network", "discos e rede"),
    (
        "Graphics cards → community tweaks → Install",
        "Placas de vídeo → ajustes da comunidade → Instalar",
    ),
    (
        "Live unlock through BC250 Control Center (Graphics cards → community tweaks); the live reading shows up here after opening its CU page",
        "Desbloqueio ao vivo pelo BC250 Control Center (Placas de vídeo → ajustes da comunidade); a leitura ao vivo aparece aqui depois de abrir a página de CUs nele",
    ),
    ("GPU CUs", "CUs da GPU"),
    (
        "Do not use the live unlock (umr, bc250-cu-live-manager) together with it: the driver already counts them all",
        "Não use o desbloqueio ao vivo (umr, bc250-cu-live-manager) junto: o driver já conta todos",
    ),
    ("CUs by the kernel", "CUs pelo kernel"),
    (
        "Can be unlocked with the community programs (Graphics cards → community tweaks)",
        "Dá para desbloquear pelos programas da comunidade (Placas de vídeo → ajustes da comunidade)",
    ),
    ("CPU cores", "núcleos da CPU"),
    ("core unlock", "desbloqueio dos núcleos"),
    (
        "Machine → Kernel parameters",
        "Máquina → Parâmetros do kernel",
    ),
    (
        "recommended by the community",
        "recomendado pela comunidade",
    ),
    (
        "Graphics cards → install/enable the governor",
        "Placas de vídeo → instalar/ligar o governor",
    ),
    (
        "none running: the GPU stays at a fixed clock",
        "nenhum rodando: a GPU fica com clock fixo",
    ),
    ("clock governor", "governor de clock"),
    ("GPU sensors", "sensores da GPU"),
    (
        "Install another version (e.g. linux-cachyos-lts) and pick it at boot",
        "Instale outra versão (ex.: linux-cachyos-lts) e escolha no boot",
    ),
    (
        "the laptop does not allow it from Linux",
        "o notebook não permite pelo Linux",
    ),
    ("charge limit", "limite de carga"),
    (
        "module not loaded: no manual fan, 80% limit or RGB",
        "módulo não carregado: sem ventoinha manual, limite de 80% e RGB",
    ),
    ("ryzenadj not installed", "ryzenadj não instalado"),
    ("Ryzen limits", "limites do Ryzen"),
    (
        "run with sudo to read (ryzenadj needs root)",
        "rode com sudo para ler (o ryzenadj precisa de root)",
    ),
    (
        "on: numapilot's modes switch the profile through it (the desktop selector follows)",
        "ligado: os modos do numapilot trocam o perfil por ele (o seletor do desktop acompanha)",
    ),
    (
        "sudo numapilot hybrid xwayland on (Xwayland uses only Mesa)",
        "sudo numapilot hybrid xwayland on (o Xwayland usa só o Mesa)",
    ),
    (
        "may open the NVIDIA for no reason (X11 programs)",
        "pode abrir a NVIDIA à toa (programas X11)",
    ),
    (
        "Machine → Laptop → NVIDIA: Automatic turns it off on battery and brings it back on AC power, without leaving the session",
        "Máquina → Notebook → NVIDIA: Automático desliga na bateria e devolve na tomada, sem sair da sessão",
    ),
    (
        "leave as is (stays in the system; sleeps when nobody uses it)",
        "não mexer (fica no sistema; dorme quando ninguém usa)",
    ),
    ("NVIDIA mode", "modo da NVIDIA"),
    (
        "if you no longer use those programs, remove ec_sys write_support=1 from /etc/modprobe.d",
        "se não usa mais esses programas, remova ec_sys write_support=1 do /etc/modprobe.d",
    ),
    (
        "on (used by programs like NitroSense that write straight to the EC)",
        "ligada (usada por programas tipo NitroSense que escrevem direto no EC)",
    ),
    (
        "controller write access (ec_sys)",
        "escrita no controlador (ec_sys)",
    ),
    (
        "they touch the same fans/profiles: close them and remove them from startup",
        "eles mexem nas mesmas ventoinhas/perfis: feche e tire da inicialização",
    ),
    ("other controllers running", "outros controladores rodando"),
    (
        "on: power profiles and fans through the kernel (numapilot uses it)",
        "ligado: perfis de energia e ventoinhas pelo kernel (o numapilot usa)",
    ),
    (
        "the compositor (KWin/Xwayland) opened the dedicated card",
        "o compositor (KWin/Xwayland) abriu a placa dedicada",
    ),
    ("desktop holding the NVIDIA", "desktop prendendo a NVIDIA"),
    ("keeps the NVIDIA awake", "mantém a NVIDIA acordada"),
    (
        "Open these programs on the integrated card so the dedicated one can sleep",
        "Abra esses programas na placa integrada para a dedicada dormir",
    ),
    (
        "Machine → Laptop → dedicated card: sleep when nobody uses it",
        "Máquina → Notebook → placa dedicada: dormir quando ninguém usa",
    ),
    (
        "the dedicated card never sleeps (drains the battery)",
        "a placa dedicada nunca dorme (gasta bateria)",
    ),
    (
        "Graphics cards → Update (updates the system too)",
        "Placas de vídeo → Atualizar (atualiza o sistema junto)",
    ),
    ("update", "atualização"),
    (
        "Graphics cards → Install official driver (or sudo numapilot driver install)",
        "Placas de vídeo → Instalar driver oficial (ou sudo numapilot driver install)",
    ),
    ("official driver not loaded", "driver oficial não carregado"),
    (
        "using nouveau (no performance for games)",
        "usando o nouveau (sem desempenho para jogos)",
    ),
    (
        "Reboot to use the installed driver",
        "Reinicie para usar o driver instalado",
    ),
    (
        "For undervolt/overclock: Graphics cards → \"Enable OverDrive\" (or sudo numapilot boot overdrive on) and reboot",
        "Para undervolt/overclock: Placas de vídeo → \"Ativar OverDrive\" (ou sudo numapilot boot overdrive on) e reinicie",
    ),
    ("OverDrive (clock/voltage)", "OverDrive (clock/voltagem)"),
    ("Reboot the computer", "Reinicie o computador"),
    ("turns on after a reboot", "liga depois de reiniciar"),
    ("Performance level", "Nível de desempenho"),
    (": saved in LACT", ": salvo no LACT"),
    (
        "In LACT, set the card's performance level to Automatic (or stop lactd); with \"idle saving\" on, numapilot puts the card back to auto when it gets busy",
        "No LACT, ponha o nível de desempenho da placa em Automático (ou pare o lactd); com a \"economia quando parada\" ligada, o numapilot devolve a placa ao automático quando ela é usada",
    ),
    (
        "The system needs cgroups v2 (default on CachyOS) for memory limits and exclusive cores",
        "O sistema precisa de cgroups v2 (padrão no CachyOS) para limites de memória e núcleos exclusivos",
    ),
    (
        "kernel automatic balancing",
        "balanceamento automático do kernel",
    ),
    ("1 NUMA node", "1 nó NUMA"),
    ("nodes", "nós"),
    (
        "In the BIOS: turn off \"Node Interleaving\" (keep NUMA enabled)",
        "Na BIOS: desligue \"Node Interleaving\" (deixe NUMA ativo)",
    ),
    ("2 sockets but 1 NUMA node", "2 sockets mas 1 nó NUMA"),
    (
        "Done. If the driver version changed, reboot.",
        "Pronto. Se a versão do driver mudou, reinicie.",
    ),
    (
        "On Arch/CachyOS the driver is updated along with the system (updating only it would break the dependencies).",
        "No Arch/CachyOS o driver é atualizado junto com o sistema (atualizar só ele quebraria as dependências).",
    ),
    (
        "Done. Reboot the computer to load the new driver.",
        "Pronto. Reinicie o computador para carregar o driver novo.",
    ),
    (
        "could not find the driver packages in the repositories",
        "não achei os pacotes do driver nos repositórios",
    ),
    (
        "chwd failed; installing the packages directly.",
        "O chwd falhou; instalando os pacotes diretamente.",
    ),
    (
        "Using chwd (CachyOS hardware detection).",
        "Usando o chwd (detecção de hardware do CachyOS).",
    ),
    ("no NVIDIA card found", "nenhuma placa NVIDIA encontrada"),
    (
        "580xx (last series for Maxwell/Pascal/Volta)",
        "580xx (última série para Maxwell/Pascal/Volta)",
    ),
    (
        "current (NVIDIA open modules)",
        "atual (módulos abertos da NVIDIA)",
    ),
    ("optimal (quiet)", "ótimo (silencioso)"),
    ("maximum", "máximo"),
    ("default", "padrão"),
    ("ipmitool failed", "ipmitool falhou"),
    ("Supermicro boards only", "só em placas Supermicro"),
    (
        "the curve needs at least 2 points",
        "a curva precisa de pelo menos 2 pontos",
    ),
    ("no default limit", "sem limite padrão"),
    ("no hwmon", "sem hwmon"),
    (
        "install mesa-utils (sudo pacman -S mesa-utils)",
        "instale o mesa-utils (sudo pacman -S mesa-utils)",
    ),
    (
        "OpenGL (and old DirectX through WineD3D)",
        "OpenGL (e DirectX antigo pelo WineD3D)",
    ),
    (
        "install vulkan-tools (sudo pacman -S vulkan-tools)",
        "instale o vulkan-tools (sudo pacman -S vulkan-tools)",
    ),
    (
        "Vulkan (and DirectX through DXVK/VKD3D)",
        "Vulkan (e DirectX pelo DXVK/VKD3D)",
    ),
    (
        "glxinfo did not answer (needs a graphical session)",
        "o glxinfo não respondeu (precisa de uma sessão gráfica)",
    ),
    (
        "Vulkan listed no card with this choice",
        "o Vulkan não listou nenhuma placa com esta escolha",
    ),
    (
        "no disk found in /sys/block",
        "nenhum disco encontrado em /sys/block",
    ),
    ("no SMART data", "sem dados SMART"),
    (
        "a single module: memory runs in single channel (half the bandwidth or less)",
        "um pente só: a memória roda em canal único (metade da banda ou menos)",
    ),
    (
        "modules of different sizes: the channels may not work together",
        "pentes de tamanhos diferentes: os canais podem não trabalhar em conjunto",
    ),
    (
        "Xwayland not found in /usr/bin",
        "Xwayland não encontrado em /usr/bin",
    ),
    ("Off (integrated only)", "Desligada (só a integrada)"),
    ("Always available", "Sempre disponível"),
    (
        "Automatic (AC power: available, battery: off)",
        "Automático (tomada: disponível, bateria: desligada)",
    ),
    ("IPMI fans", "ventoinhas IPMI"),
    ("Ryzen limits (original)", "limites do Ryzen (originais)"),
    ("dedicated card sleep", "placa dedicada dormir"),
    ("platform profile", "perfil da plataforma"),
    ("invalid IPMI fan mode", "modo de ventoinha IPMI inválido"),
    (
        "charge limit between 20% and 100%",
        "limite de carga entre 20% e 100%",
    ),
    ("invalid scheduler name", "nome de escalonador inválido"),
    ("EPB goes from 0 to 15", "EPB vai de 0 a 15"),
    (
        "Measurement deleted: core choice goes back to the system order.",
        "Medição apagada: a escolha de núcleos volta à ordem do sistema.",
    ),
    ("failed", "não deu"),
    ("WRONG  ", "ERRADA "),
    ("right  ", "certa  "),
    (
        "could not save (needs sudo?)",
        "não consegui salvar (precisa de sudo?)",
    ),
    ("process not found", "processo não encontrado"),
    ("NODES", "NÓS"),
    ("CORES", "NÚCL."),
    (
        "the daemon does not seem to be running (systemctl status numapilot)",
        "o daemon não parece estar rodando (systemctl status numapilot)",
    ),
    (
        "use a number in GiB (e.g. 14) or default",
        "use um número em GiB (ex.: 14) ou default",
    ),
    ("default (half the RAM)", "padrão (metade da RAM)"),
    (
        " (set on the kernel command line)",
        " (definido na linha do kernel)",
    ),
    (" (off)", " (desligado)"),
    ("no test has finished yet", "nenhum teste terminou ainda"),
    (
        "there is no optimization for this program",
        "não há otimização para esse programa",
    ),
    ("compute (ROCm)", "computação (ROCm)"),
    ("graphics (game/video)", "gráfico (jogo/vídeo)"),
    (" (applied by the service)", " (aplicada pelo serviço)"),
    ("automatic", "automático"),
    ("the program is missing", "faltou o programa"),
    ("video (monitor connected)", "vídeo (monitor ligado)"),
    ("no network", "sem rede"),
    ("no", "não"),
    (" (protected)", " (protegido)"),
    (" (a user service? use --user)", " (do usuário? use --user)"),
    (
        "normal (may hold the NVIDIA)",
        "normal (pode prender a NVIDIA)",
    ),
    ("Mesa only (EGL)", "só Mesa (EGL)"),
    (", no hyper-threading", ", sem hyper-threading"),
    (
        "the driver is waiting for a program to let go of the NVIDIA to finish removing it; if nothing lets go, only a reboot brings it back",
        "o driver está esperando algum programa soltar a NVIDIA para terminar de tirá-la; se nada soltar, só reiniciando ela volta",
    ),
    (
        "run it as your user, without sudo",
        "rode com o seu usuário, sem sudo",
    ),
    (
        "only for a laptop with an integrated card and an NVIDIA",
        "só para notebook com placa integrada e NVIDIA",
    ),
    (
        "could not open the log out dialog: log out from the menu",
        "não consegui abrir a janela de sair: saia pelo menu",
    ),
    ("leave as is", "não mexer"),
    (" [display]", " [tela]"),
    ("normal Xwayland", "Xwayland normal"),
    ("Xwayland using only Mesa", "Xwayland usando só o Mesa"),
    (
        "--iso Windows file (.iso)",
        "--iso arquivo do Windows (.iso)",
    ),
    ("--gpu CARD", "--gpu PLACA"),
    ("name the VM", "diga o nome da VM"),
    (
        "name the card (see numapilot topo)",
        "diga a placa (veja numapilot topo)",
    ),
    ("the name is missing", "faltou o nome"),
    (
        "the link is missing (the one from the other PC's QR code)",
        "faltou o link (o do QR code do outro PC)",
    ),
    (
        "could not find the game's executable",
        "não achei o executável do jogo",
    ),
    (
        "game not found in the Steam libraries",
        "jogo não encontrado nas bibliotecas da Steam",
    ),
    ("the Steam appid is missing", "faltou o appid da Steam"),
    (
        "which game? numapilot steam command APPID_OR_NAME [--gpu CARD]",
        "qual jogo? numapilot steam command APPID_OU_NOME [--gpu PLACA]",
    ),
    (
        "The card is the one in the game's saved profile. To force one:",
        "A placa é a do perfil salvo do jogo. Para forçar uma:",
    ),
    ("no board with a governor", "nenhuma placa com governor"),
    ("the file is missing", "faltou o arquivo"),
    ("MISSING ", "FALTA   "),
    ("ready   ", "pronto  "),
    (
        "NVIDIA service: numapilot stops and starts it along with the card",
        "serviço da NVIDIA: o numapilot para e liga junto com a placa",
    ),
    (
        "Xwayland: sudo numapilot hybrid xwayland on and log in again",
        "Xwayland: sudo numapilot hybrid xwayland on e entre de novo na sessão",
    ),
    (
        "Sunshine: encodes on the NVIDIA (NVENC). Choose VA-API in the Streaming tab (uses the 680M) or remove Sunshine from startup",
        "Sunshine: codifica na NVIDIA (NVENC). Escolha VA-API na aba Streaming (usa a 680M) ou tire o Sunshine da inicialização",
    ),
    (
        "LACT: its service reads the NVIDIA all the time (NVML). If numapilot already does what you use it for: sudo systemctl disable --now lactd",
        "LACT: o serviço dele lê a NVIDIA o tempo todo (NVML). Se o numapilot já faz o que você usa nele: sudo systemctl disable --now lactd",
    ),
    ("systemctl failed", "systemctl falhou"),
    (
        "neither acer_wmi nor linuwu_sense loaded: the laptop has no power profile and no \
             Acer controls",
        "sem acer_wmi nem linuwu_sense carregados: o notebook fica sem perfil de energia e sem \
             controles da Acer",
    ),
    (
        "Linuwu-Sense does not show up in dkms status",
        "Linuwu-Sense não aparece no dkms status",
    ),
    (
        "no power profile provider (/sys/class/platform-profile is empty)",
        "nenhum fornecedor de perfil de energia (/sys/class/platform-profile vazio)",
    ),
    ("not loaded", "não carregado"),
    (
        "no power profile provider",
        "nenhum fornecedor de perfil de energia",
    ),
    (
        "this laptop does not allow limiting the charge from Linux",
        "este notebook não permite limitar a carga pelo Linux",
    ),
    ("no topic configured", "sem tópico configurado"),
    (
        "topic: at least 6 letters, numbers, - or _",
        "tópico: pelo menos 6 letras, números, - ou _",
    ),
    (
        "server must start with https://",
        "servidor deve começar com https://",
    ),
    (
        "the card does not report the default limit",
        "a placa não informa o limite padrão",
    ),
    ("card asleep or no driver", "placa dormindo ou sem driver"),
    (
        "NVIDIA card not found by nvidia-smi (driver loaded?)",
        "placa NVIDIA não encontrada pelo nvidia-smi (driver carregado?)",
    ),
    (
        "this driver has no nvmlDeviceSetMemClkVfOffset",
        "este driver não tem nvmlDeviceSetMemClkVfOffset",
    ),
    (
        "this driver has no nvmlDeviceSetGpcClkVfOffset",
        "este driver não tem nvmlDeviceSetGpcClkVfOffset",
    ),
    ("nvmlErrorString missing", "nvmlErrorString ausente"),
    (
        "nvmlDeviceGetHandleByPciBusId_v2 missing",
        "nvmlDeviceGetHandleByPciBusId_v2 ausente",
    ),
    ("nvmlShutdown missing", "nvmlShutdown ausente"),
    ("nvmlInit_v2 missing", "nvmlInit_v2 ausente"),
    ("echo; echo '==> Done'", "echo; echo '==> Pronto'"),
    (
        "I do not know where the program came from: only the startup entry is removed",
        "não sei de onde o programa veio: só a inicialização é removida",
    ),
    (" (asks for the password)", " (pede a senha)"),
    (
        "it is numapilot itself: use ./uninstall.sh",
        "é o próprio numapilot: use o ./uninstall.sh",
    ),
    (
        "could not find out where it came from",
        "não descobri de onde veio",
    ),
    ("file installed by hand", "arquivo instalado à mão"),
    (" (user)", " (do usuário)"),
    (
        "I do not know its address yet: enable Wake-on-LAN there (Machine → Network) and open this panel once with it on",
        "ainda não sei o endereço dele: ligue o Wake-on-LAN lá (Máquina → Rede) e abra este painel com ele ligado uma vez",
    ),
    (
        "invalid link: copy the link with ?t= from the other PC's panel",
        "link inválido: copie o link com ?t= do painel do outro PC",
    ),
    ("the process has already ended", "o processo já terminou"),
    (
        "is part of the graphical session or the system",
        "faz parte da sessão gráfica ou do sistema",
    ),
    (
        "not yours (belongs to the system or another user)",
        "não é seu (é do sistema ou de outro usuário)",
    ),
    ("kernel process", "processo do kernel"),
    ("profile without a key", "perfil sem chave"),
    (
        "processor limit: from 5% to 6400% (100% = one core)",
        "limite de processador: de 5% a 6400% (100% = um núcleo)",
    ),
    (
        "memory limit too low (minimum 0.25 GB)",
        "limite de memória muito baixo (mínimo 0,25 GB)",
    ),
    ("cores: at least 1", "núcleos: pelo menos 1"),
    ("empty recipes file", "arquivo de receitas vazio"),
    ("Slow PPT", "PPT lento"),
    ("Fast PPT", "PPT rápido"),
    ("could not run it", "não consegui rodar"),
    ("(no output)", "(sem saída)"),
    ("Commands (read-only)", "Comandos (só leitura)"),
    ("AI server", "servidor de IA"),
    ("lab", "laboratório"),
    ("wake over the network", "ligar pela rede"),
    ("disk health", "saúde dos discos"),
    ("Vulkan test", "teste do Vulkan"),
    ("automatic undervolt", "undervolt automático"),
    ("Helper programs", "Programas auxiliares"),
    ("Doctor checks", "Verificações do doctor"),
    (
        "Diagnosis (numapilot doctor)",
        "Diagnóstico (numapilot doctor)",
    ),
    ("GPU memory (TTM)", "Memória da GPU (TTM)"),
    (
        "could not find active_cu_number in the kernel log or in KFD",
        "não achei active_cu_number no log do kernel nem no KFD",
    ),
    ("Active cores", "Núcleos ativos"),
    ("Special board", "Placa especial"),
    (
        "needs root to read (the service reads it)",
        "precisa de root para ler (o serviço lê)",
    ),
    (
        "ryzenadj not installed or not a laptop Ryzen",
        "ryzenadj não instalado ou não é Ryzen de notebook",
    ),
    ("Ryzen limits (ryzenadj)", "Limites do Ryzen (ryzenadj)"),
    ("not an Acer", "não é Acer"),
    (
        "no hybrid NVIDIA or service stopped",
        "sem NVIDIA híbrida ou serviço parado",
    ),
    ("off (removed)", "desligada (tirada)"),
    ("Hybrid NVIDIA", "NVIDIA híbrida"),
    ("Power profile", "Perfil de energia"),
    ("AC state unknown", "tomada desconhecida"),
    ("Battery and AC power", "Bateria e tomada"),
    (
        " (smartctl not found by the service)",
        " (smartctl não encontrado pelo serviço)",
    ),
    ("Service collection", "Coleta do serviço"),
    ("Hardware health", "Saúde do hardware"),
    (
        "vulkaninfo not installed (vulkan-tools package)",
        "vulkaninfo não instalado (pacote vulkan-tools)",
    ),
    (
        "clock/voltage unavailable (OverDrive off)",
        "clock/voltagem indisponíveis (OverDrive desligado)",
    ),
    (
        "clock/voltage available (OverDrive on)",
        "clock/voltagem disponíveis (OverDrive ligado)",
    ),
    (
        "nvidia-smi did not answer for this card",
        "nvidia-smi não respondeu para esta placa",
    ),
    (
        " · NVML unavailable (no clock offset)",
        " · NVML indisponível (sem deslocamento de clock)",
    ),
    (
        " · NVML ok (clock offset)",
        " · NVML ok (deslocamento de clock)",
    ),
    ("no render node", "sem nó de render"),
    ("usage and VRAM not available", "uso e VRAM não disponíveis"),
    (
        "could not read temperature or power",
        "não consegui ler temperatura nem potência",
    ),
    (
        "the firmware sends impossible values (e.g. 0 °C, more than 1000 W): ignored",
        "o firmware manda valores impossíveis (ex.: 0 °C, mais de 1000 W): ignorados",
    ),
    (
        "asleep (power saving): sensors not read so as not to wake it",
        "dormindo (economia de energia): sensores não lidos para não acordar",
    ),
    ("no GPU found", "nenhuma GPU encontrada"),
    ("Graphics cards", "Placas de vídeo"),
    ("no special board", "nenhuma placa especial"),
    ("Recipes and special boards", "Receitas e placas especiais"),
    ("phone notifications off", "avisos no celular desligados"),
    ("phone notifications on", "avisos no celular ligados"),
    ("Other PCs and notifications", "Outros PCs e avisos"),
    ("Saved choices", "Escolhas salvas"),
    (
        "Machine (mode, power, laptop)",
        "Máquina (modo, energia, notebook)",
    ),
    ("Main configuration", "Configuração principal"),
    ("Configuration", "Configuração"),
    ("no curl", "sem curl"),
    ("panel on, but no token", "painel ligado, mas sem token"),
    (
        "panel is not on (Settings → phone panel)",
        "painel não está ligado (Configurações → painel no celular)",
    ),
    ("Web panel and /metrics", "Painel web e /metrics"),
    ("no journalctl", "sem journalctl"),
    ("none in this boot", "nenhum neste boot"),
    (
        "Service errors in the journal",
        "Erros do serviço no journal",
    ),
    (
        "does not exist yet (this version's service has not run yet)",
        "ainda não existe (o serviço desta versão ainda não rodou)",
    ),
    ("Service log", "Registro do serviço"),
    ("Talking to the service", "Conversa com o serviço"),
    ("no systemctl", "sem systemctl"),
    ("numapilot service", "Serviço numapilot"),
    (
        "no cpufreq (VM or missing driver)",
        "sem cpufreq (VM ou driver ausente)",
    ),
    ("Processor frequency", "Frequência do processador"),
    (
        "no sensor (k10temp/zenpower/coretemp) found",
        "nenhum sensor (k10temp/zenpower/coretemp) encontrado",
    ),
    ("Processor temperature", "Temperatura do processador"),
    (
        "could not read /proc/meminfo",
        "não consegui ler /proc/meminfo",
    ),
    ("Memory", "Memória"),
    ("could not read /proc/stat", "não consegui ler /proc/stat"),
    ("CPU usage", "Uso da CPU"),
    (
        "could not find sockets/cores in /sys",
        "não achei sockets/núcleos em /sys",
    ),
    ("Kernel and system", "Kernel e sistema"),
    (
        "installed by install.sh (no git repository)",
        "instalado pelo install.sh (sem repositório git)",
    ),
    ("Version", "Versão"),
    (
        "Read-only: nothing is changed on this machine.",
        "Só lê: nada é mudado nesta máquina.",
    ),
    (
        "I do not know where numapilot was installed from: run install.sh again from the code folder",
        "não sei de onde o numapilot foi instalado: rode o install.sh de novo pela pasta do código",
    ),
    ("(nothing in the log)", "(nada no log)"),
    (
        "essential for the system, the network or login",
        "essencial para o sistema, a rede ou o login",
    ),
    ("finished (ok)", "terminou (ok)"),
    ("shortcut without a name", "atalho sem nome"),
    ("empty command", "comando vazio"),
    ("you", "você"),
    (
        "nothing saved at the last logout",
        "nada salvo no último logout",
    ),
    (
        "Reopen what was open (KDE)",
        "Reabrir o que estava aberto (KDE)",
    ),
    (
        "essential for the graphical session",
        "essencial para a sessão gráfica",
    ),
    (
        "parts of the desktop; the essential ones cannot be turned off",
        "partes do desktop; as essenciais não podem ser desligadas",
    ),
    (
        "run from boot, before login; changing them asks for the password",
        "rodam desde o boot, antes do login; mudar pede a senha",
    ),
    (
        "run in the background from login",
        "rodam em segundo plano a partir do login",
    ),
    ("start when you log in", "abrem quando você entra na sessão"),
    ("Session components", "Componentes da sessão"),
    ("System services (boot)", "Serviços do sistema (boot)"),
    ("User services", "Serviços do usuário"),
    ("Login programs", "Programas no login"),
    (
        "Close Steam first (it rewrites this configuration on exit).",
        "Feche a Steam primeiro (ela regrava essa configuração ao sair).",
    ),
    (
        "both sockets without HT (comparison)",
        "os dois sockets sem HT (comparação)",
    ),
    (
        "8 cores without HT (GPU's socket)",
        "8 núcleos sem HT (socket da GPU)",
    ),
    (
        "interrupted: went back to what it was before",
        "interrompido: voltei ao que era antes",
    ),
    (
        "not even the starting point held (the card raised a kernel error): nothing was changed",
        "nem o ponto de partida aguentou (a placa deu erro no kernel): nada foi mudado",
    ),
    (
        "  reached the safe limit: stopping here",
        "  chegou ao limite seguro: parando aqui",
    ),
    (
        "no load program runs on this card (vkmark and glmark2 crashed on start): nothing was changed",
        "nenhum programa de carga roda nesta placa (vkmark e glmark2 caíram ao abrir): nada foi mudado",
    ),
    (
        "interrupted: nothing was changed",
        "interrompido: nada foi mudado",
    ),
    (
        "  picking the load program that pushes the card hardest (8 s each):",
        "  escolhendo o programa de carga que mais puxa a placa (8 s cada):",
    ),
    (
        "install vkmark or glmark2 (sudo pacman -S vkmark glmark2)",
        "instale o vkmark ou o glmark2 (sudo pacman -S vkmark glmark2)",
    ),
    (
        "this card does not expose voltage (neither curve nor offset) in pp_od_clk_voltage",
        "esta placa não expõe voltagem (nem curva nem deslocamento) no pp_od_clk_voltage",
    ),
    (
        "OverDrive is off: turn it on in Settings → Boot options (amdgpu.ppfeaturemask) and reboot",
        "OverDrive desligado: ligue em Configurações → Opções de boot (amdgpu.ppfeaturemask) e reinicie",
    ),
    (
        "OptiScaler was not installed by numapilot in this folder",
        "o OptiScaler não foi instalado pelo numapilot nesta pasta",
    ),
    (
        "OptiScaler.dll not found in the package",
        "OptiScaler.dll não encontrado no pacote",
    ),
    (
        "download OptiScaler first (Download button / numapilot upscale fetch)",
        "baixe o OptiScaler antes (botão Baixar / numapilot upscale fetch)",
    ),
    (
        "install 7zip (sudo pacman -S 7zip)",
        "instale o 7zip (sudo pacman -S 7zip)",
    ),
    (
        "could not extract the file",
        "não consegui extrair o arquivo",
    ),
    ("download failed", "download falhou"),
    ("no link", "sem link"),
    (
        "the release does not have the OptiScaler file",
        "a versão não tem o arquivo do OptiScaler",
    ),
    ("response without a version", "resposta sem versão"),
    (
        "could not query the OptiScaler versions on GitHub",
        "não consegui consultar as versões do OptiScaler no GitHub",
    ),
    (
        "adds FSR/XeSS (and experimental FSR 4 INT8) to games that only have DLSS or nothing",
        "põe FSR/XeSS (e FSR 4 INT8 experimental) em jogos que só têm DLSS ou nada",
    ),
    (
        "updates the game's XeSS (runs on any card)",
        "atualiza o XeSS do jogo (roda em qualquer placa)",
    ),
    ("Newest XeSS", "XeSS mais novo"),
    (
        "updates the game's DLSS DLL",
        "atualiza a DLL do DLSS do jogo",
    ),
    ("Newest DLSS (NVIDIA)", "DLSS mais novo (NVIDIA)"),
    ("updates the game's FSR 3.1", "atualiza o FSR 3.1 do jogo"),
    ("Newest FSR 3.1", "FSR 3.1 mais novo"),
    (
        "the same swap with the RX 7000 compatibility path",
        "a mesma troca com o caminho de compatibilidade das RX 7000",
    ),
    ("FSR 4 for RDNA 3", "FSR 4 para RDNA 3"),
    (
        "swaps the game's FSR 3.1 for FSR 4 (proton-cachyos/GE download the DLL)",
        "troca o FSR 3.1 do jogo pelo FSR 4 (proton-cachyos/GE baixam a DLL)",
    ),
    ("the game as it is", "o jogo como ele é"),
    (
        "VM name: letters, numbers, - and _",
        "nome da VM: letras, números, - e _",
    ),
    (
        "Done. Reboot for the card to go back to Linux.",
        "Pronto. Reinicie para a placa voltar ao Linux.",
    ),
    ("needs root (sudo)", "precisa de root (sudo)"),
    (
        "Done. Reboot: the card will show up with the vfio-pci driver (numapilot vm check).",
        "Pronto. Reinicie: a placa vai aparecer com o driver vfio-pci (numapilot vm check).",
    ),
    (
        "it is the only graphics card: Linux would have no display",
        "é a única placa de vídeo: o Linux ficaria sem imagem",
    ),
    (
        "there is another card of the same model: both would go to vfio",
        "há outra placa com o mesmo modelo: as duas iriam para o vfio",
    ),
    (
        "this model does not reset by itself after the VM shuts down",
        "este modelo não reinicia sozinho depois de desligar a VM",
    ),
    ("unique model", "modelo único"),
    (
        "the Linux monitor is on it; connect it to another card first",
        "o monitor do Linux está nela; ligue-o em outra placa antes",
    ),
    ("no group (IOMMU off?)", "sem grupo (IOMMU desligado?)"),
    (
        "move the card to another slot (the ones wired straight to the CPU are usually isolated)",
        "troque a placa de slot (os ligados direto na CPU costumam ficar isolados)",
    ),
    (
        "sudo usermod -aG libvirt $USER (and log in again)",
        "sudo usermod -aG libvirt $USER (e entre de novo)",
    ),
    ("you in the libvirt group", "você no grupo libvirt"),
    ("VM TPM (Windows 11)", "TPM da VM (Windows 11)"),
    ("VM UEFI (OVMF)", "UEFI da VM (OVMF)"),
    ("virt-manager (VM window)", "virt-manager (janela da VM)"),
    (
        "enable IOMMU/AMD-Vi in the BIOS",
        "ligue IOMMU/AMD-Vi na BIOS",
    ),
    (
        "enable VT-d in the BIOS; numapilot vm prepare adds intel_iommu=on iommu=pt",
        "ligue VT-d na BIOS; numapilot vm prepare adiciona intel_iommu=on iommu=pt",
    ),
    ("enable VT-x / SVM in the BIOS", "ligue VT-x / SVM na BIOS"),
    ("VT-x/AMD-V enabled", "VT-x/AMD-V ligado"),
    ("CPU virtualization", "virtualização da CPU"),
    ("AI server stopped", "Servidor de IA parou"),
    ("not found", "não encontrado"),
    (
        "web panel: too many attempts with a wrong token",
        "painel web: muitas tentativas com token errado",
    ),
    (
        "Sunshine not installed on this PC",
        "Sunshine não instalado neste PC",
    ),
    ("Sunshine starting", "Sunshine ligando"),
    ("Sunshine starting (Flatpak)", "Sunshine ligando (Flatpak)"),
    ("Sunshine on", "Sunshine ligado"),
    ("key is missing", "falta key"),
    ("game not installed here", "jogo não instalado aqui"),
    ("invalid appid", "appid inválido"),
    ("appid is missing", "falta appid"),
    ("name is missing", "falta name"),
    (" no HT", " sem HT"),
    ("both sockets", "dois sockets"),
    ("GPU's socket", "socket da GPU"),
    (
        "could not send the packet (network?)",
        "não consegui mandar o pacote (rede?)",
    ),
    ("invalid interface name", "nome de interface inválido"),
    ("fixed", "fixo"),
    ("wave", "onda"),
    ("shifting", "alternando"),
    ("meteor", "meteoro"),
    ("twinkling", "piscando"),
    ("on", "ligado"),
    ("low", "baixo"),
    ("high", "alto"),
    ("none", "nenhuma"),
    ("watching", "observando"),
    ("[FAIL]", "[FALHA]"),
    ("[warn]", "[aviso]"),
    ("Tools", "Ferramentas"),
    ("installed", "instalado"),
    ("games", "jogos"),
    ("missing", "ausente"),
    ("exists", "existe"),
    ("fan", "ventoinha"),
    ("unknown", "desconhecido"),
    ("answers", "responde"),
    ("stopped", "parado"),
    ("running", "rodando"),
    ("System", "Sistema"),
    ("Processor", "Processador"),
    ("overall", "geral"),
    ("alert", "alerta"),
    ("tip", "dica"),
    ("displays", "telas"),
    ("power", "energia"),
    ("off", "desligado"),
    ("scheduler", "escalonador"),
    ("lines", "linhas"),
    ("STATE", "ESTADO"),
    ("PROGRAM", "PROGRAMA"),
    ("another", "outra"),
    ("nothing", "nada"),
    ("battery", "bateria"),
    ("AC power", "tomada"),
    ("removed", "removido"),
    ("optional", "opcional"),
    ("loaded", "carregado"),
    ("present", "presente"),
    ("active", "ativo"),
    ("Topology", "Topologia"),
    ("Restart", "Reiniciar"),
    ("Stop", "Parar"),
    ("Start", "Iniciar"),
    ("reloading", "recarregando"),
    ("stopping", "parando"),
    ("starting", "iniciando"),
    ("waiting", "esperando"),
    ("interrupted", "interrompido"),
    ("None", "Nenhum"),
    ("turning off", "desligando"),
    ("turning on", "ligando"),
    ("exclusive", "exclusivo"),
    ("asleep", "dormindo"),
    (
        "No menu or desktop shortcut starts this program.",
        "Nenhum atalho do menu ou da área de trabalho abre este programa.",
    ),
    // recipes/default.toml (community programs and tips)
    (
        "does everything on the BC-250: GPU governor and voltage lab, CPU overclock, fan, 40 CUs live, 8 cores, GPU memory (TTM), telemetry. The author's own -git package: updating rebuilds from the newest code",
        "faz tudo da BC-250: governor e laboratório de voltagem da GPU, overclock da CPU, ventoinha, 40 CUs ao vivo, 8 núcleos, memória da GPU (TTM), telemetria. Pacote -git do próprio autor: atualizar recompila do código mais novo",
    ),
    (
        "access to the GPU registers, used to enable the 40 CUs without a patched kernel",
        "acesso aos registradores da GPU, usado para ligar os 40 CUs sem kernel com patch",
    ),
    (
        "turns CUs/WGPs on and off live through umr, with a table saved for boot; do not use it with the kernel that already unlocks the 40 CUs (bc250_cc_write_mode=3)",
        "liga e desliga CUs/WGPs ao vivo pelo umr, com tabela salva para o boot; não use com o kernel que já libera os 40 CUs (bc250_cc_write_mode=3)",
    ),
    (
        "enables the 2 extra cores through the SMU with the system running; lost when unplugged from the wall (a reboot keeps them)",
        "liga os 2 núcleos extras pela SMU com o sistema rodando; some ao desligar da tomada (reinício não perde)",
    ),
    (
        "scripts for the 8 cores and the 40 CUs (status/apply/install), 8-core ACPI tables and a per-core test",
        "scripts dos 8 núcleos e dos 40 CUs (status/apply/install), tabelas ACPI de 8 núcleos e teste por núcleo",
    ),
    (
        "CPU overclock and undervolt through the SMU (bc250-detect finds the stable point, bc250-apply applies it and installs the service)",
        "overclock e undervolt da CPU pela SMU (bc250-detect acha o estável, bc250-apply aplica e instala o serviço)",
    ),
    (
        "APU telemetry service and web panel (temperature, power, clocks, memory temperature), with MangoHud integration",
        "serviço e painel web de telemetria da APU (temperatura, potência, clocks, temperatura da memória), com integração ao MangoHud",
    ),
    (
        "EFI that enables the 8 cores before every boot (not lost when unplugged). Installing it changes the boot order: follow its README (numapilot does not install it)",
        "EFI que liga os 8 núcleos antes de cada boot (não some ao desligar). A instalação mexe na ordem de boot: siga o README dele (o numapilot não instala)",
    ),
    (
        "reads the GDDR6 memory temperature through the SMU (BC250-Telemetry already includes it)",
        "lê a temperatura da memória GDDR6 pela SMU (o BC250-Telemetry já inclui)",
    ),
    (
        "The GPU clock needs a community governor (the -smu one needs no patched kernel); without it the GPU stays stuck at ~1000-1500 MHz and draws ~20 W more when idle.",
        "O clock da GPU precisa de um governor da comunidade (o -smu dispensa kernel com patch); sem ele a GPU fica parada em ~1000-1500 MHz e gasta ~20 W a mais parada.",
    ),
    (
        "The IOMMU causes freezes on the BC-250: use amd_iommu=off (Machine tab, Kernel parameters).",
        "O IOMMU causa travamentos na BC-250: use amd_iommu=off (aba Máquina, Parâmetros do kernel).",
    ),
    (
        "CPU overclock through the SMU (bc250_smu_oc): even at the factory frequency it applies a large undervolt.",
        "Overclock da CPU pela SMU (bc250_smu_oc): mesmo na frequência de fábrica ele aplica um undervolt grande.",
    ),
    (
        "With the current CachyOS kernel a patched kernel is no longer needed: the 40 CUs and the 8 cores are unlocked by the programs below.",
        "Com o kernel atual do CachyOS não precisa mais de kernel com patch: os 40 CUs e os 8 núcleos se desbloqueiam pelos programas abaixo.",
    ),
    (
        "After unlocking cores or CUs, an overclock/undervolt that was stable may stop being so: redo the tests (CPU and GPU share the same power and the same heat).",
        "Depois de desbloquear núcleos ou CUs, o overclock/undervolt que era estável pode deixar de ser: refaça os testes (CPU e GPU dividem a mesma energia e o mesmo calor).",
    ),
    (
        "8 cores through bc250-core-unlock are lost when unplugged from the wall (they only survive a reboot); through the biosmod or bc250-efi-core-unlock they stay. The VRAM (UMA) is changed in the BIOS.",
        "8 núcleos pelo bc250-core-unlock se perdem ao desligar da tomada (só sobrevivem a reinício); pelo biosmod ou pelo bc250-efi-core-unlock ficam. A VRAM (UMA) se muda na BIOS.",
    ),
    (
        "With the linux-cachyos-bc250 kernel and amdgpu.bc250_cc_write_mode=3, the 40 CUs are already unlocked from boot: do not use the live unlock (umr) together with it.",
        "Com o kernel linux-cachyos-bc250 e amdgpu.bc250_cc_write_mode=3, os 40 CUs já vêm liberados do boot: não use o desbloqueio ao vivo (umr) junto.",
    ),
    (
        "GPU clock: trust hwmon (freq1_input). With 8 cores and the wrong SMU table, pp_dpm_sclk, temperature and power come out wrong; Cyan Skillfish's pp_dpm_fclk repeats the memory clock, it is not a separate FCLK.",
        "Clock da GPU: confie no hwmon (freq1_input). Com 8 núcleos sem a tabela certa da SMU, pp_dpm_sclk, temperatura e potência vêm erradas; o pp_dpm_fclk da Cyan Skillfish repete o clock da memória, não é um FCLK separado.",
    ),
    (
        "If the GPU hangs with the governor running, stop the governor before problematic games.",
        "Se a GPU travar com o governor rodando, pare o governor antes de jogos problemáticos.",
    ),
    (
        "Card without a video output: render on it and show the image through the other card (like the MI50s).",
        "Placa sem saída de vídeo: renderiza nela e mostra a imagem pela outra placa (como as MI50).",
    ),
    (
        "Clock and voltage through the 3-point curve (like Vega20/RDNA1), blower fan through hwmon.",
        "Clock e voltagem pela curva de 3 pontos (como Vega20/RDNA1), ventoinha blower pelo hwmon.",
    ),
    (
        "No official ROCm (gfx1011): for AI, use llama.cpp with Vulkan.",
        "Sem ROCm oficial (gfx1011): para IA, use o llama.cpp com Vulkan.",
    ),
    (
        "ROCm from the community (mixa3607/ML-gfx906), with validation before each update (gfx906-rocm).",
        "ROCm pela comunidade (mixa3607/ML-gfx906), com validação antes de cada atualização (gfx906-rocm).",
    ),
    (
        "Broadwell with 128 MB of eDRAM (works as an L4 cache) and Iris Pro 6200.",
        "Broadwell com 128 MB de eDRAM (funciona como cache L4) e Iris Pro 6200.",
    ),
    (
        "Undervolt through the intel-undervolt tool (AUR), if the BIOS does not block it.",
        "Undervolt pela ferramenta intel-undervolt (AUR), se a BIOS não bloquear.",
    ),
    (
        "8-core/16-thread Comet Lake with a locked multiplier: what can be tuned are the power limits (PL1/PL2) in the Machine tab.",
        "Comet Lake de 8 núcleos/16 threads com multiplicador travado: o que dá para ajustar são os limites de potência (PL1/PL2) na aba Máquina.",
    ),
    (
        "Broadwell-EP: uncore at maximum and games on a single socket make the biggest difference; mitigations are expensive on this generation.",
        "Broadwell-EP: uncore no máximo e jogos num socket só fazem a maior diferença; mitigações custam caro nesta geração.",
    ),
    (
        "frame generation: from 1× (off) to 4×",
        "geração de quadros: de 1× (desligada) a 4×",
    ),
    (
        "minimum base FPS: from 10 to 240",
        "FPS mínimo de base: de 10 a 240",
    ),
    (
        "MangoHud is not installed: no real × shown measurement (sudo pacman -S mangohud)",
        "MangoHud não instalado: sem medição de real × mostrado (sudo pacman -S mangohud)",
    ),
    (
        "numapilot: MangoHud did not record this session (played less than ~10 s?)",
        "numapilot: o MangoHud não gravou esta sessão (jogou menos de ~10 s?)",
    ),
    (
        "upscaling needs a game resolution lower than the output (gamescope block)",
        "o upscaling precisa de uma resolução do jogo menor que a de saída (bloco do gamescope)",
    ),
    (
        "lsfg-vk is not installed: no frame generation",
        "lsfg-vk não instalado: sem geração de quadros",
    ),
    (
        "none (output at the game's resolution)",
        "nenhum (saída na resolução do jogo)",
    ),
    ("Anime4K (planned)", "Anime4K (planejado)"),
    (
        "Anime4K CNN 2× S (fastest)",
        "Anime4K CNN 2× S (mais rápido)",
    ),
    ("Anime4K CNN 2× M", "Anime4K CNN 2× M"),
    (
        "Anime4K CNN 2× L (sharpest)",
        "Anime4K CNN 2× L (mais nítido)",
    ),
    ("Anime4K (= M)", "Anime4K (= M)"),
    (
        "could not download the model",
        "não foi possível baixar o modelo",
    ),
    (
        "ArtCNN C4F16 (light, sharp edges)",
        "ArtCNN C4F16 (leve, bordas nítidas)",
    ),
    ("ArtCNN C4F32", "ArtCNN C4F32"),
    (
        "FSRCNNX 8 (downloaded on first use)",
        "FSRCNNX 8 (baixado no primeiro uso)",
    ),
    (
        "FSRCNNX 16 (downloaded on first use)",
        "FSRCNNX 16 (baixado no primeiro uso)",
    ),
    ("SRVGGNetCompact (planned)", "SRVGGNetCompact (planejado)"),
    (
        "Lossless Scaling on the game's card (lsfg-vk)",
        "Lossless Scaling na placa do jogo (lsfg-vk)",
    ),
    (
        "Lossless Scaling on the output card (lsfg-vk in gamescope)",
        "Lossless Scaling na placa de saída (lsfg-vk no gamescope)",
    ),
    (
        "numapilot: block matching on the output card (2×, with a layer model)",
        "numapilot: block matching na placa de saída (2×, com um modelo da camada)",
    ),
    (
        "numapilot's frame generation runs in its upscaling layer: choose one of the layer's models (Anime4K, ArtCNN, FSRCNNX); no frame generation",
        "a geração de quadros do numapilot roda na camada de upscaling dele: escolha um dos modelos da camada (Anime4K, ArtCNN, FSRCNNX); sem geração de quadros",
    ),
    (
        "numapilot's frame generation makes 2× only: using 2×",
        "a geração de quadros do numapilot faz só 2×: usando 2×",
    ),
    ("RIFE v4 lite (planned)", "RIFE v4 lite (planejado)"),
    (
        "MAKO FG on the game's card (open model, no Lossless Scaling needed)",
        "MAKO FG na placa do jogo (modelo aberto, sem precisar do Lossless Scaling)",
    ),
    (
        "afmf-linux on the game's card (AMD Fluid Motion Frames style, 2×)",
        "afmf-linux na placa do jogo (no estilo do AMD Fluid Motion Frames, 2×)",
    ),
    (
        "mako-launch was not found: MAKO is loaded by its variables only (layer order not guaranteed)",
        "mako-launch não encontrado: o MAKO é carregado só pelas variáveis (ordem das camadas não garantida)",
    ),
    (
        "afmf-linux makes 2× only: using 2×",
        "o afmf-linux faz só 2×: usando 2×",
    ),
    ("lsfg-vk is not installed", "lsfg-vk não instalado"),
    (
        "Lossless Scaling is not installed through Steam (app 993090)",
        "Lossless Scaling não instalado pela Steam (app 993090)",
    ),
    (
        "Lossless Scaling is not on the \"lsfg-vk\" branch (Steam → Properties → Betas)",
        "Lossless Scaling fora do ramo \"lsfg-vk\" (Steam → Propriedades → Betas)",
    ),
    (
        "Lossless Scaling is not installed through Steam (lsfg-vk only works with its files): buy and install it there first, \"lsfg-vk\" branch; no frame generation",
        "Lossless Scaling não está instalado pela Steam (o lsfg-vk só funciona com os arquivos dele): compre e instale lá primeiro, ramo \"lsfg-vk\"; sem geração de quadros",
    ),
    (
        "Before lsfg-vk: buy and install Lossless Scaling through Steam (app 993090) and switch it to the \"lsfg-vk\" branch (Properties → Betas). lsfg-vk uses its DLL and generates nothing without it.",
        "Antes do lsfg-vk: compre e instale o Lossless Scaling pela Steam (app 993090) e mude para o ramo \"lsfg-vk\" (Propriedades → Betas). O lsfg-vk usa a DLL dele e não gera nada sem ela.",
    ),
    (
        "RDNA 4: official FSR 4; Proton's swap is enough (mode \"FSR 4 (RDNA 4)\")",
        "RDNA 4: FSR 4 oficial; a troca do Proton basta (modo \"FSR 4 (RDNA 4)\")",
    ),
    (
        "NVIDIA: use the game's own DLSS (mode \"Newest DLSS\")",
        "NVIDIA: use o DLSS do próprio jogo (modo \"DLSS mais novo\")",
    ),
    (
        "FSR 4 INT8 with the BC250 FSR4 DLL (INT8 dot product in hardware, waves of 32)",
        "FSR 4 INT8 com a DLL do BC250 FSR4 (produto escalar INT8 em hardware, ondas de 32)",
    ),
    (
        "FSR 4 INT8 on wave64 (AMD's 4.0.2 by default, or the 4.1.1 rebuilds with --dll): the 4.1.1 rebuild looked worse than native on the MI50 (Spider-Man, 1440p); compare with the game's upscaler",
        "FSR 4 INT8 em wave64 (a 4.0.2 da AMD por padrão, ou as 4.1.1 recompiladas com --dll): a 4.1.1 recompilada ficou pior que a imagem nativa na MI50 (Spider-Man, 1440p); compare com o upscaler do jogo",
    ),
    (
        "FSR 4 INT8 with the wave64 DLL, without an INT8 dot product: works, but costs about 5 ms per frame at 1080p",
        "FSR 4 INT8 com a DLL wave64, sem produto escalar INT8: funciona, mas custa cerca de 5 ms por quadro em 1080p",
    ),
    (
        "Polaris has no INT8 dot product: FSR 4 needs a patched RADV (github.com/Schaka/fsr4-gfx803), which numapilot does not install; use FSR 3.1 or XeSS",
        "A Polaris não tem produto escalar INT8: o FSR 4 precisa de um RADV com patch (github.com/Schaka/fsr4-gfx803), que o numapilot não instala; use FSR 3.1 ou XeSS",
    ),
    (
        "no FSR 4 on this card: use FSR 3.1 or XeSS",
        "sem FSR 4 nesta placa: use FSR 3.1 ou XeSS",
    ),
    (
        "could not extract the file (install 7zip: sudo pacman -S 7zip)",
        "não consegui extrair o arquivo (instale o 7zip: sudo pacman -S 7zip)",
    ),
    ("downloading OptiPatcher", "baixando o OptiPatcher"),
    (
        "downloading NVIDIA's DLSS DLL (OptiScaler offers DLSS to the game through it)",
        "baixando a DLL do DLSS da NVIDIA (o OptiScaler oferece o DLSS ao jogo por ela)",
    ),
    (
        "FSR 4.0.2 INT8 (AMD's leaked build)",
        "FSR 4.0.2 INT8 (versão vazada da AMD)",
    ),
    (
        "FSR 4.1.1 rebuilt for Vega (fsr4-gfx803)",
        "FSR 4.1.1 recompilado para Vega (fsr4-gfx803)",
    ),
    (
        "FSR 4.1.1 rebuilt for wave64 (fsr4-gfx803 bc250)",
        "FSR 4.1.1 recompilado para wave64 (fsr4-gfx803 bc250)",
    ),
    (
        "downloading the FSR 4.0.2 INT8 DLL",
        "baixando a DLL do FSR 4.0.2 INT8",
    ),
    (
        "downloading the wave64 FSR 4 DLL (fsr4-gfx803)",
        "baixando a DLL wave64 do FSR 4 (fsr4-gfx803)",
    ),
    (
        "FSR 4 INT8 on the game's card",
        "FSR 4 INT8 na placa do jogo",
    ),
    (
        "FSR 4.1 inside the game on cards without RDNA 4 (MI50, BC-250, RDNA 2/3): OptiScaler with a DLL made for them; the game must have DLSS, FSR 2+ or XeSS",
        "FSR 4.1 dentro do jogo em placas sem RDNA 4 (MI50, BC-250, RDNA 2/3): OptiScaler com uma DLL feita para elas; o jogo precisa ter DLSS, FSR 2+ ou XeSS",
    ),
    (
        "FSR 4 runs inside the game: only games with DLSS, FSR 2+ or XeSS, through Proton. Not in online games (anti-cheat).",
        "O FSR 4 roda dentro do jogo: só jogos com DLSS, FSR 2+ ou XeSS, pelo Proton. Não em jogos online (anti-cheat).",
    ),
    (
        "card not found (numapilot topo lists them)",
        "placa não encontrada (numapilot topo mostra as placas)",
    ),
    (
        "numapilot: warning: OptiScaler in the game's folder came without the FSR 4 INT8 DLL: reinstall it from the profile (Adjust… → Upscaling)",
        "numapilot: aviso: o OptiScaler na pasta do jogo veio sem a DLL do FSR 4 INT8: reinstale pelo perfil (Ajustar… → Upscaling)",
    ),
    (
        "numapilot: warning: the game already upscales with FSR 4: in the presentation block use upscaling \"none\" and the gamescope game resolution equal to the output (lsfg-vk on the output card still generates frames)",
        "numapilot: aviso: o jogo já amplia com o FSR 4: no bloco de apresentação use upscaling \"nenhum\" e a resolução do jogo no gamescope igual à de saída (o lsfg-vk na placa de saída continua gerando quadros)",
    ),
    (
        "could not compute the SHA-256 (sha256sum)",
        "não consegui calcular o SHA-256 (sha256sum)",
    ),
    ("not installed", "não instalado"),
    (
        "Docker is installed but this user cannot use it: sudo usermod -aG docker $USER, then log in again",
        "O Docker está instalado, mas este usuário não pode usar: sudo usermod -aG docker $USER e entre de novo na sessão",
    ),
    (
        "the docker command here is Podman's; Nod needs Docker Engine 25 or newer",
        "o comando docker aqui é o do Podman; o Nod precisa do Docker Engine 25 ou mais novo",
    ),
    (
        "the Docker service is not running: sudo systemctl start docker",
        "o serviço do Docker não está rodando: sudo systemctl start docker",
    ),
    (
        "Nod needs Docker Engine 25 or newer",
        "O Nod precisa do Docker Engine 25 ou mais novo",
    ),
    (
        "Docker Buildx is missing (Nod's images need BuildKit): sudo pacman -S docker-buildx",
        "Falta o Docker Buildx (as imagens do Nod precisam do BuildKit): sudo pacman -S docker-buildx",
    ),
    (
        "Docker Compose v2 is missing: sudo pacman -S docker-compose",
        "Falta o Docker Compose v2: sudo pacman -S docker-compose",
    ),
    (
        "Nod needs Docker: sudo pacman -S docker docker-compose",
        "O Nod precisa do Docker: sudo pacman -S docker docker-compose",
    ),
    (
        "Creating the n8n container (downloads the image the first time)",
        "Criando o container do n8n (baixa a imagem na primeira vez)",
    ),
    (
        "Downloading Nod (github.com/n8n-io/nod)",
        "Baixando o Nod (github.com/n8n-io/nod)",
    ),
    (
        "n8n joined Nod's network: in Nod, n8n is at http://n8n:5678",
        "O n8n entrou na rede do Nod: no Nod, o n8n fica em http://n8n:5678",
    ),
    (
        "Starting Nod (the first time it builds its images: several minutes)",
        "Ligando o Nod (na primeira vez ele monta as imagens: vários minutos)",
    ),
    (
        "Nod skipped: it needs Docker (sudo pacman -S docker docker-compose)",
        "O Nod não foi ligado: precisa do Docker (sudo pacman -S docker docker-compose)",
    ),
    (
        "Nod is not installed yet (numapilot automation up)",
        "O Nod ainda não está instalado (numapilot automation up)",
    ),
    (
        "usage: numapilot automation up | down | update | status | token | install-docker",
        "uso: numapilot automation up | down | update | status | token | install-docker",
    ),
    (
        "you are already in the docker group: log out and back in (or restart) for it to apply",
        "você já está no grupo docker: saia da sessão e entre de novo (ou reinicie) para valer",
    ),
    (
        "the Docker installation failed (see the messages above)",
        "a instalação do Docker falhou (veja as mensagens acima)",
    ),
    ("empty folder", "pasta vazia"),
    (
        "Creating the data science container (downloads about 2 GB the first time)",
        "Criando o container de ciência de dados (baixa uns 2 GB na primeira vez)",
    ),
    ("not created yet", "ainda não criado"),
    (
        "usage: numapilot datasci up [--dir FOLDER] | down | update | status | url | spyder | pycharm",
        "uso: numapilot datasci up [--dir PASTA] | down | update | status | url | spyder | pycharm",
    ),
    ("not prepared", "não preparado"),
    (
        "No micromamba, mamba or conda: downloading micromamba to ~/.local/bin",
        "Sem micromamba, mamba ou conda: baixando o micromamba para ~/.local/bin",
    ),
    (
        "the environment was not created",
        "o ambiente não foi criado",
    ),
    (
        "Spyder is not prepared yet",
        "O Spyder ainda não foi preparado",
    ),
    (
        "No AI tool created on this PC yet: create the lab, the AI server or the data science container first.",
        "Nenhuma ferramenta de IA criada neste PC ainda: crie antes o laboratório, o servidor de IA ou o container de ciência de dados.",
    ),
    (
        "usage: numapilot shortcuts create | remove | list | names | name KEY [NAME]",
        "uso: numapilot shortcuts create | remove | list | names | name CHAVE [NOME]",
    ),
    (
        "Recreating the container to give Spyder access to the screen (your folder and conda environments are kept)",
        "Recriando o container para o Spyder ter acesso à tela (sua pasta e os ambientes conda ficam)",
    ),
    (
        "Installing Spyder in the container (a few minutes, only after creating it)",
        "Instalando o Spyder no container (alguns minutos, só depois de criar)",
    ),
    (
        "Installing Qt's Wayland support in the container",
        "Instalando o suporte do Qt ao Wayland no container",
    ),
    (
        "no X11 screen (DISPLAY): Spyder needs a desktop session with X11 or Xwayland",
        "sem tela X11 (DISPLAY): o Spyder precisa de uma sessão gráfica com X11 ou Xwayland",
    ),
    (
        "Spyder is opening (from the data science container)",
        "O Spyder está abrindo (do container de ciência de dados)",
    ),
    (
        "which container? lab, llm, datasci or automation",
        "qual container? lab, llm, datasci ou automation",
    ),
    ("GPU lab", "laboratório GPU"),
    ("Data science", "Ciência de dados"),
    (
        "invalid name: use letters, digits, '.', '_' or '-', starting with a letter or digit",
        "nome inválido: use letras, números, '.', '_' ou '-', começando por letra ou número",
    ),
    (
        "distrobox is not installed: sudo pacman -S distrobox",
        "o distrobox não está instalado: sudo pacman -S distrobox",
    ),
    ("Menu shortcuts updated", "Atalhos do menu atualizados"),
    ("JupyterLab (Python)", "JupyterLab (Python)"),
    (
        "Notebooks with Python, pandas, matplotlib and conda: a clean start for studies and small projects.",
        "Notebooks com Python, pandas, matplotlib e conda: um começo limpo para estudos e projetos pequenos.",
    ),
    ("JupyterLab with R", "JupyterLab com R"),
    (
        "Notebooks in R with the tidyverse (statistics, charts), plus Python.",
        "Notebooks em R com o tidyverse (estatística, gráficos), além de Python.",
    ),
    (
        "JupyterLab with PyTorch (CPU)",
        "JupyterLab com PyTorch (CPU)",
    ),
    (
        "Machine learning notebooks with PyTorch on the processor (for the GPU, use the GPU lab).",
        "Notebooks de aprendizado de máquina com PyTorch no processador (para a GPU, use o laboratório GPU).",
    ),
    ("VS Code in the browser", "VS Code no navegador"),
    (
        "A VS Code of its own in the browser, with the chosen folder open.",
        "Um VS Code próprio no navegador, com a pasta escolhida aberta.",
    ),
    (
        "Open WebUI (chat for the AI server)",
        "Open WebUI (chat para o servidor de IA)",
    ),
    (
        "A ChatGPT-style chat page (history, documents) for the models of the AI server (llama.cpp).",
        "Uma página de chat no estilo do ChatGPT (histórico, documentos) para os modelos do servidor de IA (llama.cpp).",
    ),
    ("PostgreSQL database", "Banco de dados PostgreSQL"),
    (
        "A SQL database for classes and projects; the shortcut opens psql. Python connects at localhost with the password shown.",
        "Um banco de dados SQL para aulas e projetos; o atalho abre o psql. O Python conecta em localhost com a senha mostrada.",
    ),
    ("Ubuntu box (distrobox)", "Caixa Ubuntu (distrobox)"),
    (
        "An Ubuntu that shares your home folder and screen: install programs with apt and open them from the menu.",
        "Um Ubuntu que divide sua pasta pessoal e a tela: instale programas com apt e abra pelo menu.",
    ),
    ("Fedora box (distrobox)", "Caixa Fedora (distrobox)"),
    (
        "A Fedora that shares your home folder and screen: install programs with dnf.",
        "Um Fedora que divide sua pasta pessoal e a tela: instale programas com dnf.",
    ),
    (
        "An image is a ready-made system with programs (like an installer). A container is a copy of an image running on your PC, isolated from the rest of the system.",
        "Uma imagem é um sistema pronto com programas (como um instalador). Um container é uma cópia da imagem rodando no seu PC, isolada do resto do sistema.",
    ),
    (
        "Turning a container off does not erase it; removing it does. Your files stay safe in the shared folder (on the PC) and in its data volume.",
        "Desligar um container não apaga nada; remover apaga. Seus arquivos ficam a salvo na pasta compartilhada (no PC) e no volume de dados dele.",
    ),
    (
        "The page of a container opens only on this PC (127.0.0.1), in its own port. The shortcuts in the menu turn the container on and off for you.",
        "A página de um container só abre neste PC (127.0.0.1), numa porta própria. Os atalhos do menu ligam e desligam o container para você.",
    ),
    (
        "Programs installed inside a container disappear when it is recreated. To keep them, use a distrobox box or ask the template's own package manager (conda, pip) to install into the shared folder.",
        "Programas instalados dentro de um container somem quando ele é recriado. Para mantê-los, use uma caixa distrobox ou peça ao gerenciador de pacotes do modelo (conda, pip) para instalar na pasta compartilhada.",
    ),
    (
        "Password copied (paste it on the login screen)",
        "Senha copiada (cole na tela de entrada)",
    ),
    (
        "podman/docker did not answer",
        "o podman/docker não respondeu",
    ),
    (
        "no X11 screen (DISPLAY): the app needs a desktop session with X11 or Xwayland",
        "sem tela X11 (DISPLAY): o programa precisa de uma sessão gráfica com X11 ou Xwayland",
    ),
    ("curl is not installed", "o curl não está instalado"),
    (
        "the PyCharm download did not match its SHA-256",
        "o download do PyCharm não bateu com o SHA-256 dele",
    ),
    (
        "PyCharm is already installed in the container",
        "O PyCharm já está instalado no container",
    ),
    (
        "Unpacking PyCharm in the container",
        "Descompactando o PyCharm no container",
    ),
    (
        "PyCharm installed in the container",
        "PyCharm instalado no container",
    ),
    (
        "PyCharm was unpacked but its menu entry was not found in the container",
        "O PyCharm foi descompactado, mas a entrada de menu dele não apareceu no container",
    ),
    ("broken link", "link quebrado"),
    (
        "could not ask Flatpak what is installed",
        "não consegui perguntar ao Flatpak o que está instalado",
    ),
    (
        "ask Steam to uninstall the game (Steam shows its own confirmation)",
        "pedir para a Steam desinstalar o jogo (a Steam mostra a confirmação dela)",
    ),
    ("== Apps", "== Apps"),
    ("== Games", "== Jogos"),
    ("== Tools and packages", "== Ferramentas e pacotes"),
    (
        " (--all also shows the tools with no menu entry)",
        " (--all mostra também as ferramentas sem atalho no menu)",
    ),
    (
        "No menu shortcut points to a removed program.",
        "Nenhum atalho do menu aponta para um programa removido.",
    ),
    (
        "To delete them: numapilot apps orphans --clean",
        "Para apagar: numapilot apps orphans --clean",
    ),
    (
        "No data left over from uninstalled Flatpak apps.",
        "Nenhum dado sobrou de apps Flatpak desinstalados.",
    ),
    (
        "To delete them: numapilot apps leftovers --clean",
        "Para apagar: numapilot apps leftovers --clean",
    ),
    (
        "No package left without a use.",
        "Nenhum pacote ficou sem uso.",
    ),
    (
        "the pacman lock is not stale: nothing to do",
        "a trava do pacman não está esquecida: nada a fazer",
    ),
    ("pacman is free", "pacman livre"),
    ("no reboot pending", "nenhum reinício pendente"),
    (
        "no package left without a use",
        "nenhum pacote ficou sem uso",
    ),
    (
        "Update Flatpak (each installation on its own): numapilot apps upkeep flatpak",
        "Atualizar o Flatpak (cada instalação separada): numapilot apps upkeep flatpak",
    ),
    ("Apps and upkeep", "Apps e manutenção"),
    ("pacman lock", "trava do pacman"),
    (
        "Installed apps → Upkeep → \"Remove the lock\" (or numapilot apps upkeep unlock)",
        "Apps instalados → Manutenção → \"Tirar a trava\" (ou numapilot apps upkeep unlock)",
    ),
    ("reboot", "reinício"),
    (
        "Reboot when you can: new USB devices and file systems may not load until then",
        "Reinicie quando puder: até lá, dispositivos USB novos e sistemas de arquivos podem não carregar",
    ),
    ("menu shortcuts", "atalhos do menu"),
    (
        "Installed apps → Upkeep (or numapilot apps orphans --clean)",
        "Apps instalados → Manutenção (ou numapilot apps orphans --clean)",
    ),
    ("Flatpak data", "dados do Flatpak"),
    (
        "Installed apps → Upkeep (or numapilot apps leftovers --clean)",
        "Apps instalados → Manutenção (ou numapilot apps leftovers --clean)",
    ),
    (
        "numapilot manages this container: remove it in its own tab (Lab, AI server, data science or automation)",
        "o numapilot cuida deste container: remova pela aba dele (Laboratório, Servidor de IA, ciência de dados ou automação)",
    ),
    (
        "a local server needs a name and a command",
        "um servidor local precisa de nome e comando",
    ),
    (
        "choose a port from 1024 up",
        "escolha uma porta de 1024 para cima",
    ),
    (
        "usage: numapilot local-server list | on NAME | off NAME | add NAME --port PORT [--about TEXT] [--exclusive] --command COMMAND | remove NAME",
        "uso: numapilot local-server list | on NOME | off NOME | add NOME --port PORTA [--about TEXTO] [--exclusive] --command COMANDO | remove NOME",
    ),
    (
        "Hermes Agent is not installed (Install button or numapilot agent install).",
        "O Hermes Agent não está instalado (botão Instalar ou numapilot agent install).",
    ),
    (
        "No local LLM to use: add a local server or choose a model for the llama.cpp AI server.",
        "Nenhum LLM local para usar: adicione um servidor local ou escolha um modelo para o servidor de IA llama.cpp.",
    ),
    (
        "usage: numapilot agent status | install | on [SOURCE] | off | log | sources",
        "uso: numapilot agent status | install | on [FONTE] | off | log | sources",
    ),
];

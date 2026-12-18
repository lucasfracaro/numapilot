# Mudanças

## Unreleased

- **AI server: MTP, q4_0 cache and several conversations** (`gfx906-rocm llm tune`, AI server tab).
  The llama-bench phase also tries the q4_0 KV cache (kept only when clearly faster, since it is
  there for long contexts). A second phase on llama-server measures MTP (`--spec-type draft-mtp
  --spec-draft-n-max 2`, saved when it is 3% faster in one conversation) and the total tokens/s of
  2, 4 and `LLM_PARALLEL` conversations at once. New setting `LLM_PARALLEL` ("Conversations at
  once" in the tab): `llm up` passes `--parallel`, and `LLM_CTX` is split among them; the context
  field now goes up to 1M tokens. `LLM_TUNE_SERVER=0` skips the second phase.
- **Local AI servers** (`src/localsrv.rs`, top of the AI server tab, `numapilot local-server
  list|on|off|add|remove`): one on/off button per AI program installed on this PC outside the
  llama.cpp container (Strata, ComfyUI...). Each one is a command, a port and a description, run as
  a transient systemd user unit: nothing is enabled, so the PC always starts with them off. Servers
  marked as filling the card turn the others like them off first.
- **Installed apps: more sources**. Games of Heroic (Epic, GOG, Amazon lists), Lutris (its
  database, read-only through sqlite3), Hydra (its LevelDB library, read by a small read-only reader
  while Hydra runs; only games on the disk, not those it imported from Steam/Epic), Quiver Launcher
  (4.x `.quiver-version` folders and the 3.x `apps.json`) and Bottles (one row per bottle, with its
  programs), removed in the launcher itself; `uv tool` and `pip --user` tools; podman/docker/distrobox containers
  (numapilot's lab and AI server ones refused, wizard boxes through `numapilot box remove`) and
  programs exported from distrobox (removal takes the shortcut away with `distrobox-export
  --delete`); AppImages anywhere in the home folder (4 levels, hidden and heavy folders skipped)
  and /opt. Upkeep: Flatpak runtimes no installed app uses (`flatpak uninstall --unused`, which
  lists and asks; `numapilot apps upkeep runtimes`).
- **Installed apps tab** (`src/installed.rs`, `numapilot apps`, ideas from Linux Toys 7.12, no code
  copied): everything installed from every source (menu entries of packages, AUR, Flatpak, Snap
  and AppImages; Steam games; packages installed on purpose, npm, pipx, cargo and community
  programs with no menu entry) under the **menu name** in the system language, one row per app
  even when it comes from two sources, search over names (both languages), descriptions, keywords,
  packages and ids, filter per source, sort by size. The last scan is cached in
  `~/.cache/numapilot/installed.json` and shows at once; a new one runs in the background.
  **Remove…** goes through the source that owns it (`origin::uninstall_plan`, now also Snap and
  Steam). The **Programs tab** shows running programs by their menu name too.
- **Provider protection**: `flatpak` cannot be removed while Flatpak apps are installed, `snapd`
  while snaps are, nor the only AUR helper (paru/yay) while there are AUR packages.
- **Upkeep** (`src/upkeep.rs`, panel in the new tab, `numapilot apps upkeep`, `doctor`): stale
  pacman lock (checked again before removing it), pending reboot after a kernel update, packages
  nothing uses (`pacman -Rns` in a terminal, pacman asks), Flatpak update per installation with
  explicit refs, menu shortcuts of removed programs (`apps orphans`; AppImages renamed by an update
  are kept) and data of uninstalled Flatpak apps in `~/.var/app` (`apps leftovers`).
- Data science: **Spyder opens as a native Wayland client** on Wayland desktops. Through Xwayland
  (no shared memory with the host, no GPU) every redraw went over the X socket and KWin's main
  thread stalled with it ("main thread was hanging"), freezing the mouse. The container now gets
  the session's Wayland socket (read-only) and conda-forge's `qt-wayland`; Spyder runs with
  `QT_QPA_PLATFORM=wayland;xcb` (X11 still the fallback). The container label changed, so an
  existing container is recreated once (folder and conda environments are kept).
- **Container apps open through Wayland** too: containers made by the "New container" wizard get
  the Wayland socket, and apps from "tools…" start with `QT_QPA_PLATFORM=wayland;xcb`,
  `GDK_BACKEND=wayland,x11`, `SDL_VIDEODRIVER=wayland,x11`, `MOZ_ENABLE_WAYLAND=1` and
  `ELECTRON_OZONE_PLATFORM_HINT=auto`. Toolkits without Wayland in the image (and Java apps such as
  PyCharm) still use X11. Older containers keep X11 until they are created again.
- Data science: **Spyder on the PC removed** (`src/dsenv.rs`, `datasci pc-spyder|pc-open-spyder|env-file`,
  the "Spyder on the PC" row): Spyder now lives only in the data science container, with its own
  menu shortcut.
- **Container programs** (`src/ctapps.rs`): "tools…" lists the .desktop apps inside any container
  (started for the reading if it was off); each can be marked as a "numapilot AI" menu shortcut
  (`ct-CONTAINER-APP`) and/or a button in the Lab and AI server tabs
  (`~/.config/numapilot/container-apps.tsv`). They open on this screen through X11 (shared cookie)
  or `distrobox enter`, sharing the container's on/off with its other shortcuts. **Terminal**
  button per container (`--open term:NAME`). Wizard containers with a non-root user now mount
  `/tmp/.X11-unix`. CLI `numapilot box tools|pin|unpin|pinned|pycharm`.
- **PyCharm Community in a container** (`datasci pycharm`, `box pycharm NAME`): latest release from
  JetBrains' release list (Community, else the unified PyCharm), SHA-256 checked, cached once,
  unpacked to `~/.local/share/numapilot-pycharm` inside the container with its own .desktop entry,
  plus the Java runtime's X libraries; pinned to the menu and the tabs.
- **Shortcuts tab**: all of numapilot's menu shortcuts (saved choices, AI tools, my containers,
  container programs, Spyder on the PC) with Open, remove and search.
- **New container wizard** (`src/boxes.rs`, `newbox.rs` in the GUI, `numapilot box
  templates|list|new|remove`): "My containers" in the Lab tab lists the containers it made
  (labels `numapilot.app*`) with Open, Turn on/off, copy password and Remove (optionally with the
  data volume). "New container…" walks through a short guide, a template (JupyterLab Python/R/
  PyTorch CPU, code-server, Open WebUI pointed at the AI server, PostgreSQL 17, Ubuntu/Fedora
  distrobox), nickname, real name, folder and the exact command. Containers bind to 127.0.0.1 on
  the next free port, keep the user's uid for the shared folder, get a generated password
  (`~/.config/numapilot/box-secrets.env`, 0600) and a menu shortcut (`box-NAME`) that starts,
  opens (page window, psql or `distrobox enter`) and stops them. Existing menu shortcuts are
  refreshed after create/remove; the nickname editor lists these containers too.
- **Menu shortcuts** for the AI and lab tools (`src/launchers.rs`, `numapilot shortcuts
  create|remove|list|names|name KEY [NAME]`, button in the Lab and AI server tabs): a "numapilot AI"
  submenu (XDG `applications-merged` menu) with one shortcut per tool created on this PC. Each runs
  `numapilot-gui --open TOOL` (`launch.rs`): turns the container (or CPU model) on when off, opens
  the tool in its own window (Chromium `--app` or Firefox with its own profile; else the default
  browser and 10 min without connections), waits for it to close and turns the container off again
  if a shortcut turned it on and no other shortcut uses it. Names show the container between
  parentheses; nicknames given in "Container nicknames" (`~/.config/numapilot/container-names.env`) rename
  the shortcuts already made (the containers themselves keep their names).
- Data science: **Spyder in the container**, next to JupyterLab (`numapilot datasci spyder`, Spyder
  button). Installed with the Qt libraries when the container is created (or on first use); opens on
  this screen through X11/Xwayland with a wildcard copy of the session's X cookie. The container now
  mounts `/tmp/.X11-unix`, so older ones are recreated once (folder and conda environments kept).
  The PC-side environment moved to `datasci pc-spyder` / `pc-open-spyder`.
- Steam game mode (a gamescope session, e.g. CachyOS Handheld): the presentation block no longer
  vanishes silently. Inside the session's gamescope `run` keeps what runs inside the game (lsfg-vk,
  MAKO and afmf-linux generation, MangoHud measurement logging only, so Steam's overlay stays) and
  warns what needs numapilot's own gamescope (FSR 1/NIS, the upscaling layer, `lsfg-out`,
  `blockmatch`). New profile option **"Steam game mode: open the nested gamescope anyway"**
  (`present.nested`, experimental) opens it as a window inside the session's with `--backend sdl`.
  The doctor lists, on machines with a game mode session, the profiles that lose something there.
- Data science: **Spyder on the PC** (`src/dsenv.rs`). "Prepare Spyder" / `numapilot datasci
  spyder` creates or updates the conda environment `ds` from `~/.config/numapilot/datasci-env.yml`
  (Python 3.12, Spyder, ipykernel, JupyterLab, pandas, NumPy, SciPy, scikit-learn, statsmodels,
  matplotlib, seaborn, plotly, openpyxl...; conda-forge only) with micromamba, mamba or conda, in
  that order; without any it downloads the static micromamba to `~/.local/bin`. Writes a "Spyder
  (ds)" menu shortcut that opens in the course folder. A new data science container prepares it
  too (checkbox "prepare with a new container", `SPYDER=0` in `datasci.env` turns it off).
  `numapilot datasci env-file` prints the environment file for other PCs; `open-spyder` opens it.
- Lab and containers tab: **Automation: n8n + Nod**. "Create and turn on" starts n8n (container
  `numapilot-n8n`, data in the `numapilot-n8n` volume, port 5678 on 127.0.0.1) and Nod, n8n's
  open-source AI agent (cloned to `~/.local/share/numapilot/comunidade/nod` and started with its
  own Docker Compose stack, port 4310); then "Open: n8n / Nod" (Nod's button copies its access
  token). Nothing starts at boot: n8n has `--restart no` and Nod gets `numapilot.override.yaml`
  with `restart: "no"` on every service. Nod needs Docker Engine 25+ with Compose v2 (without it
  only n8n starts and the tab says why); with both on Docker, n8n joins Nod's network as `n8n`.
  Without Docker, "Install Docker" opens a terminal that installs `docker`, `docker-compose` and
  `docker-buildx`, enables `docker.socket` (Docker starts only when used) and adds the user to the
  `docker` group. CLI: `numapilot automation up|down|update|status|token|install-docker`.
- ANR tab: installing ANR FG in a game that has numapilot's FSR 4 OptiScaler now removes that
  first and puts ANR's in its place (it used to refuse the folder). `run` says so when the
  profile still asks for FSR 4 INT8.
- Lab and containers tab: **Data science (Jupyter + conda)**, a light alternative to installing
  Anaconda. "Create and turn on" runs `quay.io/jupyter/datascience-notebook` as
  `numapilot-datasci` (Podman or Docker, `--restart no`, JupyterLab on `127.0.0.1:8890` with a
  token saved in `~/.config/numapilot/datasci.env`). The chosen folder (default `~/datasci`) is
  mounted as `work`; the container's home is the `numapilot-datasci-home` volume and new conda
  environments go to `~/.conda/envs` there, so they survive "Update". Podman maps the user to
  jovyan (`--userns keep-id:uid=1000,gid=100`); Docker uses `NB_UID`/`NB_GID` when the user is not
  1000. Buttons: Open JupyterLab, Copy server address, Terminal. CLI:
  `numapilot datasci up [--dir FOLDER]|down|update|status|url` (alias `ciencia-dados`).
- ANR FG (Apex Neural Rendering) frame generation: new **ANR** tab and `numapilot anr`. It lists
  the games ANR FG is installed in (with their Steam launch line, "Put in Steam", Reinstall and
  Remove); **+** asks for the game's `.exe` and installs it there. numapilot downloads ANR's
  `full` package (V.B20, Apex's OptiScaler build + ANR FG) from Apex's GitHub release, checks its
  SHA-256, picks `winmm.dll` for Vulkan-only games like ANR's installer, keeps `nr_fg.ini` on a
  reinstall and refuses folders with another OptiScaler (numapilot's FSR 4 one has no custom
  frame generation slot). `anr check` says per card whether ANR supports it: RX 9060 XT yes,
  MI50 and BC-250 "should run" (not in Apex's list, untested), RX 470 no.
- gfx906-rocm (AI server, lab, `container run`): with cards chosen by numapilot, a ROCm container
  now gets every render node plus `ROCR_VISIBLE_DEVICES` for the chosen ones. Passing only the
  chosen render nodes made ROCr 10.1 see no card at all on the server (the RX 470 is in the KFD
  topology), so llama.cpp silently ran on the CPU at ~5 tok/s.
- AI server tab: each model has one button. ▶ starts it and stays grey while the model loads
  (GPU: until llama.cpp answers; CPU: until its port opens), then turns into a red ■ that stops
  and unloads it. The saved models' "edit" and "delete" come right after the name and the row
  scrolls sideways (they were cut off on a Full HD screen).
- AI server, saved models: the model loaded now shows a ⏹ button that stops the server, and the
  ▶ of another saved model works while the server runs (stops the current one, starts that one).
- Presentation block: two more frame generators, the ones GOverlay offers, inside the game on its
  card: "mako" (MAKO Renderer's open MAKO FG, 2–5×, through `mako-launch` with
  `MAKO_ENV=1`, MangoHud counting only the game's frames) and "afmf" (afmf-linux, 2×,
  `AFMF_GAMESCOPE=1`, the block's minimum base FPS as `AFMF_MIN_FPS`). Both keep lsfg-vk out of
  the game. Found by their Vulkan layer manifests (`vklayers`); `upscale check` lists them.
  Tested on the server (MI50 gfx906-0 game, gamescope on gfx906-1): both generate.
- AI programs: a card holding a ROCm compute process's model (256 MiB or more of its VRAM,
  read from /sys/class/kfd) is taken back from a "low" level set by another tool within 5 s,
  like the cards of profiled programs. LACT puts "low" back on both MI50s at every DRM event,
  and llama.cpp split across them keeps each card busy only half the time, so it decoded at
  859 MHz core / 350 MHz memory.
- FSR 4 on wave64 cards (MI50/Vega) now installs AMD's FSR 4.0.2 INT8 build by default (pinned
  copy kept by fsr4-gfx803, SHA-256 checked); `upscale install … --fsr4 --dll vega|fork` picks
  the 4.1.1 rebuilds instead. Each DLL is cached in its own folder.
- The Steam launch line numapilot writes (`steam command`, the profile panel) forces graphics with
  the card (`--gpu CARD --use graphics`), and `numapilot run` turns Proton's xalia off for Steam
  games (`PROTON_USE_XALIA=0`, unless already set): it also reads the controller and Spider-Man
  lost D-pad and trigger input on the server.
- Small screens: the side menu, the top cards, the Streaming tab and the windows that had none
  now scroll, and scroll bars are always shown (egui hid them until the mouse was over them).
  The theme row stays at the bottom of the menu when it fits.
- Programs: a Steam game is named after Steam's own game name, and never after one of Wine's
  helpers (Spider-Man showed up as `xalia.exe`).
- AI server tab scrolls: with several saved and CPU models the bottom of the tab was out of
  reach.
- FSR 4 INT8 is no longer suggested for Vega 20 (MI50): tested in Spider-Man at 1440p it looked
  worse than native. It can still be chosen and installed.
- AI server tab: **CPU models** (`src/aiapps.rs`, `packaging/ai-apps/server.py`). Indra OCR
  (photos/PDFs to text), Parakeet Redux (speech to text), EmbeddingGemma 2 (OpenAI-compatible
  embeddings) and Pocket TTS (text to speech, Portuguese voice) get an Install button (Python
  venv in `~/.local/share/numapilot/ai-apps/`, CPU-only PyTorch, model download) and a start
  button that runs a small local server with a test page as a transient `systemd-run --user`
  unit: socket (`NUMAMask`), physical cores and hyper-threading (`CPUAffinity`, thread
  variables) and priority (`Nice`) per model, saved in `~/.config/gfx906-lab/ai-apps.toml`.
  Nothing is enabled, so none of them starts at login. Tested on the server pinned to socket 1
  (4 cores; 2 for TTS): OCR 0.2 s per image, speech to text ~11x real time, embeddings 0.09 s,
  Portuguese speech at ~2x real time.
- Hot GPU warning (tray, phone notification, web panel, Graphics cards tab colours): each sensor
  (edge, junction/hotspot, memory) is compared with its own critical temperature from the driver
  (`tempN_crit`) minus 10 °C, and the text names the sensor ("junction 95 °C (critical 105 °C)").
  Before, the tray used a fixed 90 °C on the junction, which warned at normal load on the MI50
  (critical 105 °C) while other programs showed the lower edge reading, and the HBM2 memory
  (critical 94 °C on the MI50) was never checked. The configured limit now applies only to
  sensors without a critical value (NVIDIA, APUs).
- AI server tab: **saved models**. "Save as a saved model" keeps the chosen model, cards, context,
  extra arguments and container image (`~/.config/gfx906-lab/llm-presets.toml`); each one gets a
  button that starts llama.cpp with it, plus edit/delete. New setting `LLM_AUTOSTART` ("After a
  reboot" in the tab): `0` starts the container with `--restart no`, so the server only runs when
  started by hand; the default `1` keeps the old behaviour. The image field (`LLM_IMAGE`) is now
  in the tab too.
- `numapilot run` started by Steam (`SteamAppId`/`SteamGameId`) counts as graphics when nothing
  else says the use: `--gpu gfx906-0` from Steam's launch options only set ROCm variables, so the
  game rendered on the default card instead of the chosen MI50.
- `steam command APPID --gpu CARD` drops card variables set by hand before `%command%`
  (`DRI_PRIME`, `MESA_VK_DEVICE_SELECT`, DXVK/VKD3D filters) that would point at another card, and
  adds `WINEDLLOVERRIDES="dxgi=n,b"` when OptiScaler is installed in the game (seen with
  Spider-Man on the server).
- A card used by a program with a saved profile follows numapilot, not another tool: when LACT
  (or anything else) puts it in the "low" performance level, the daemon takes it back within 5 s
  (the profile's power profile with every clock level allowed, or "auto"), whatever the load.
  Before, it only reacted at 50% load or more, so light scenes such as Skyrim's menus stayed at
  860 MHz of 1700 on the MI50. Idle saving and the power-saving profile are left alone.
- OptiScaler / FSR 4 INT8 from Programs → Adjust… also for games outside Steam: the folder of the
  running game's `.exe` comes from its command line (Unix, `Z:` or working-folder path), and
  `numapilot upscale status|install|remove` takes that FOLDER instead of an appid. The panel says it
  takes effect on the next launch, the launch option to add, and to pick FSR 3.1 or XeSS when the
  game hides DLSS on AMD.
- FSR 4 INT8: the Steam Deck (Van Gogh, LCD and OLED) is recognised by PCI id without ROCm and
  takes the wave32 route.
- FSR 4 INT8: the FSR 4 and FSR frame generation watermarks are written as `false` in
  OptiScaler.ini instead of left on `auto`; `--watermark` turns both on.
- FSR 4 downloads no longer give up after 10 minutes (OptiScaler's 57 MB never finished on the
  BC-250's slow line): curl only stops when the transfer stalls, retries, and the next try resumes
  the partial file; the SHA-256 check still decides.
- `self-update`: a source folder left on a loose commit (detached HEAD, e.g. after testing a pull
  request) goes back to main before pulling when main already has that commit, and stops with
  what to do when it does not; the "new commits" check compares with origin/main there instead of
  failing ("could not query the repository", seen on the BC-250).
- **FSR 4 INT8 on the game's card** (upscale mode "fsr4-int8", `src/fsr4.rs`). FSR 4.1 runs
  inside the game on cards without RDNA 4: OptiScaler 10.0.0-pre1 as `dxgi.dll`, OptiPatcher,
  NVIDIA's signed `nvngx_dlss.dll` (only when the game has none) and the upscaler DLL made for the
  card: the BC250 FSR4 fork (RC12) on wave32 cards (BC-250, RDNA 2/3), its wave64 rebuild from
  fsr4-gfx803 on Vega 20 (MI50). OptiScaler is set to the FFX backend with the INT8 model and its
  own frame generation off. Everything is downloaded on the PC, checked by SHA-256 and listed in
  the game's manifest, so removing restores the folder (now also the empty folders it created).
  Polaris needs a patched RADV and is only explained. `numapilot upscale check` shows each card's
  route; `run` warns when the game moved to a card the installed DLL was not made for, about Mesa
  older than 26.2.3 with the BC250 DLL, and when the presentation block would upscale a second
  time. With two cards, lsfg-vk on the output card ("lsfg-out") generates the frames.
- Upscaling layer, frame generation: tested on the server on the output card's own 120 Hz
  monitor (30 → 60 and 60 → 120 FPS, one generated frame per real frame). On the BC-250 it
  sometimes faults the GPU at the first generated frames (compute ring reset, gamescope loses its
  device; cause not found yet). `NUMAPILOT_UPSCALE_FG_TEST` holds diagnostics switches for that
  (`noimage`, `nopass`, `noclear`, `fence`, `trace`, `lock`, `moreimages`, `nodcc`).
- Upscaling layer, temporal pass: the history is no longer copied every present (about 74 MB
  per frame at 720p → 1440p, not counted by `present-bench`); odd presents use descriptor sets
  with each kept buffer swapped with its source (ping-pong). On the BC-250 the temporal pass
  dropped gamescope from ~59 to ~46 FPS in bursts with the GPU half idle.
- Upscaling layer: fixed GPU page faults and device loss at gamescope start (BC-250, which then
  froze). The command pools were shared by every swapchain of a device and used without a lock
  while gamescope presented on a new swapchain and destroyed the old one from another thread,
  and swapchain destroy called vkDeviceWaitIdle. Each swapchain now has its own pools and waits
  on its own fences. It also passes through while Mesa (`vk_wsi_force_swapchain_to_current_extent`)
  would make the images a different size than asked. Retested on the BC-250: no fault in four
  runs; Anime4K M + temporal at ~57 FPS.

- **Own frame generation on the output card (engine "blockmatch").** With one of the layer's
  models and engine "numapilot: block matching" at 2× in Adjust → Presentation, the layer makes
  the frame halfway between each two from the temporal pass's motion (`shaders/temporal/fg.glsl`)
  and presents it before each real one, on the output card, like Lossless Scaling but in
  numapilot's own layer (`NUMAPILOT_UPSCALE_FG=2`). Needs a FIFO (vsync) swapchain. Unreliable
  motion falls back to the real frame there. `present-bench --compute` also measures
  `bilinear+temporal+fg` and `anime4k-m+temporal+fg`.
- **Temporal pass for the layer's models (M3, FSR 2 style with estimated motion).** New
  "Temporal" option under the upscaler in Adjust → Presentation (`Present.temporal`,
  `NUMAPILOT_UPSCALE_TEMPORAL=1`): block matching on the game's frame against the previous one,
  then the previous output moved along that motion, clamped to the 3×3 neighbourhood and blended
  with the current one (`shaders/temporal/temporal.glsl`). The layer and the runner keep the
  previous input and output between presents. Without the game's jitter it steadies the picture
  more than it adds detail. `present-bench --compute` also measures `bilinear+temporal` and
  `anime4k-m+temporal`.

- Upscaling layer: fixed the picture showing only its top-left quarter, 2× (server test).
  gamescope composes at the window's size whatever the surface reports, so the layer no longer
  shrinks the surface: gamescope runs with `-S integer -F nearest`, the layer reads one texel
  per block to get the game's frame back (`NUMAPILOT_UPSCALE_SRC`, the profile's game
  resolution) and writes the 2× result centered in the window. A window under 2× the game
  passes through.
- **More upscaling models: ArtCNN C4F16 / C4F32 and FSRCNNX.** ArtCNN (MIT, shipped in
  `shaders/artcnn`) are ESPCN-style luma doublers of 12 k and 48 k weights; FSRCNNX x2 8 and 16
  (LGPL 3, not shipped) are downloaded into `~/.local/share/numapilot/shaders` the first time a
  profile, `run` or `present-bench --compute` asks for them. Both are new options in Adjust →
  Presentation and models of the gamescope layer (`NUMAPILOT_UPSCALE_MODEL`, which also takes a
  path to any mpv user shader). The runner (`src/vkbench.rs`) now handles luma models (RGB →
  luma before, the doubled luma added onto bilinear RGB after), passes with no size or SAVE,
  `HOOKED`, and mpv compute hooks (`//!COMPUTE`, shared-memory tiles, `imageStore`). Checked on
  lavapipe against bilinear and by eye; not measured on the MI50 yet.
- Upscaling layer: 10-bit swapchains (A2B10G10R10 / A2R10G10B10) are upscaled too. On the
  server, gamescope with `--backend sdl` makes an A2B10G10R10 swapchain and the layer passed it
  through untouched. Tested with vkcube on a 30-bit X screen (lavapipe).
- **Own upscaler in gamescope (M1): Anime4K CNN 2× S/M/L as upscaling models of the presentation
  block.** New Vulkan layer `VK_LAYER_NUMAPILOT_upscale` (`layer/`, built with the rest and
  installed by install.sh / the PKGBUILD as an implicit layer that only turns on with
  `ENABLE_NUMAPILOT_UPSCALE=1`, and only acts in gamescope): gamescope sees a window half the size
  and composes the game there; at present the layer upscales each frame with Anime4K as Vulkan
  compute into the real swapchain. Choosing Anime4K in Adjust → Presentation starts gamescope
  with `--backend sdl` and the layer. Without the layer installed, the profile falls back to
  FSR 1 with a warning. Measured on the MI50 (M0b): 0.5–3 ms per frame. Tested on lavapipe;
  first test on the server pending. The old value `anime4k` means M.
- **Own upscaler, step M0b: `numapilot present-bench --gpu gfx906-1 --compute`.** Runs the
  upscaling models as Vulkan compute on the chosen card, offscreen and with no files or external
  tools, and reports the GPU time of each (median of `--runs`, slowest pass): bilinear 2× as the
  floor and Anime4K CNN x2 S/M/L (MIT, shipped in `shaders/anime4k`). `src/vkbench.rs` runs mpv
  user shaders (the format Anime4K ships in) as compute passes over storage buffers, with GLSL
  turned into SPIR-V by naga at run time and libvulkan loaded at run time (new dependencies:
  `ash`, `naga`). The same runner becomes the core of the gamescope layer (M1). It checks through
  VK_EXT_pci_bus_info that Vulkan opened the card that was asked for.
- docs/PRESENT-CHAIN.md: M0 result on the server (ncnn SRVGG 323 ms and RIFE 598 ms per frame,
  copy 0.62 ms) and the revised plan: frame generation stays with lsfg-vk on the output card, our
  own upscaling becomes tiny models (Anime4K CNN, FSRCNN, FSR 2 with estimated motion) run as
  Vulkan compute in a layer loaded only in gamescope.
- Presentation, lsfg-vk on the output card: numapilot's own lsfg-vk config now always has
  `version = 2`. Without a `conf.toml` of the user (server test) lsfg-vk refused the file
  ("Unsupported configuration version (must be 2)") and generated nothing.
- **Presentation: frame generation on the output card.** New frame generator "Lossless Scaling
  on the output card (lsfg-vk in gamescope)", next to "on the game's card". Tested on the server:
  official lsfg-vk loaded only in gamescope, with gamescope's SDL backend, generates where
  gamescope runs (gfx906-1) while the game stays on its card (gfx906-0); in the default nested
  mode the layer is not triggered. `run` adds `--backend sdl` and points gamescope at a config of
  numapilot's own (`lsfg-vk-output.toml` in the user state folder, rewritten at every start): the
  user's top-level keys and `[global]` (DLL path…) are kept, their profiles are left out (so the
  game does not generate as well) and one profile matches `gamescope`/`gamescope-wl` with the
  chosen multiplier and the other settings of the user's first profile. The user's
  `conf.toml` is never written.
- Removed the dual-GPU lsfg-vk fork choice: the "Lossless Scaling" card under Graphics card in
  Adjust and in the Programs tab, `LSFGVK_GPU`/`NUMAPILOT_FG_GPU` (official lsfg-vk ignores them)
  and the profile field `fg_gpu` (old profiles still load). `run --fg-gpu` is accepted with a
  warning and does nothing. The Profiles list shows the frame generation of the Presentation
  block instead.
- **Own upscaler on the second card, step M0.** `numapilot present-bench` measures on the card
  that would do the work (the output card) how long SRVGGNetCompact (`realesrgan-ncnn-vulkan`,
  `realesr-animevideov3` 2×) and RIFE v4 (`rife-ncnn-vulkan`) take per frame, calculates the
  copy of the game's image between the cards from the narrowest PCIe link up to the root port,
  and puts together the budget of one real frame (fits / does not fit, highest base FPS it
  holds). The card is chosen by PCI address like gamescope's output card, so the two MI50s are
  told apart; game captures can replace the test picture (`--pictures`). Results per card in
  `present-bench.json`; `--show` lists them. Plan of the whole chain (M0–M4) in
  `docs/PRESENT-CHAIN.md`.
- **Presentation: official lsfg-vk generates frames on the game's card.** Tested on the server:
  lsfg-vk 2.0 has no card setting and ignores `LSFGVK_GPU`, so with the game on gfx906-0 and the
  output on gfx906-1 the 2× generation ran on gfx906-0. `run` and the Adjust window now say so
  instead of promising the output card (which only a dual-GPU build of lsfg-vk uses); the output
  card still does the upscaling and shows the image.
- **Presentation: one card renders, the other upscales and generates frames.** The gamescope card
  choice now shows each card's socket, PCIe width, monitor and PCI address. With the presentation
  block on and lsfg-vk frame generation, the frame generation card is the output card (the
  separate "Lossless Scaling" card under Graphics card is greyed out, since the block sets it),
  and the block says so. Frame generation needs Lossless Scaling bought and installed through
  Steam ("lsfg-vk" branch): the block says it up front, and `run` turns generation off with a
  warning when lsfg-vk is there but the Lossless Scaling files are not.
- Settings: the lsfg-vk panel has its own section near the top ("Frame generation (Lossless
  Scaling)"), open, instead of the end of the page; it says when `lsfg-vk-ui` is missing.
- lsfg-vk panel and `numapilot lsfg`: say first that Lossless Scaling has to be installed through
  Steam (and on the `lsfg-vk` branch) before lsfg-vk; its buttons come before the AUR install.
- **lsfg-vk setup.** `numapilot lsfg` (status | install | healthcheck | config) and a panel in
  Adjust → Presentation (when frame generation uses lsfg-vk) and in Settings show what frame
  generation still needs: the lsfg-vk Vulkan layer (and its AUR package), Lossless Scaling in the
  Steam libraries with its DLL and Steam branch (`lsfg-vk`), the config file and the
  configurator. Buttons install lsfg-vk from the AUR in a terminal (`paru/yay -S lsfg-vk`), open
  Steam to install Lossless Scaling (app 993090), open `lsfg-vk-ui` or the config file and run
  `lsfg-vk-cli healthcheck`. Off Arch, they point to the official builds. numapilot never ships
  lsfg-vk itself (CC BY-NC-ND 4.0 since 2.0).
- **Presentation block in the profile ("render on one card, improve on the other").** Adjust →
  Presentation picks the upscaling model (FSR 1 or NIS through gamescope; Anime4K and
  SRVGGNetCompact listed as planned), frame generation (off/2×/3×/4×, lsfg-vk today; block
  matching and RIFE planned) and the minimum base FPS under which generation turns off. It runs on
  the gamescope block and its output card (`gamescope.output_gpu` / `--out-gpu`, below), and opens
  gamescope even without one in the profile. With "measure" on, MangoHud logs the game's frames
  (in the game only) and, when it closes, numapilot stores real FPS × shown FPS (calculated: the
  multiplier while the base FPS is above the minimum) and how many times generation turned off;
  the Adjust window shows the last session.
- **gamescope on another card than the game.** A profile's gamescope can run on its own card
  ("gamescope card" in the editor, `gamescope.output_gpu`, or `numapilot run --out-gpu`): the
  game keeps its card (DRI_PRIME and the rest, given back through `env` after gamescope's `--`)
  and gamescope gets `--prefer-vk-device` plus an environment that shows it only the output card.
  The two MI50s share vendor:device, so the card is picked by PCI address (DRI_PRIME +
  MESA_VK_DEVICE_SELECT_FORCE_DEFAULT_DEVICE); `--prefer-vk-device` alone would take the first.
  First step of the "render on one MI50, upscale on the other" plan; `run --dry-run` shows both
  environments.
- **Saving a choice adjusts the program's own shortcuts.** A choice that only reaches a program
  started through numapilot (graphics card, frame generation card, what it sees, gamescope,
  upscaler) now makes every menu and desktop shortcut of that program open it with
  `numapilot run`, found by the same key the service gives the running program (so launcher
  scripts count). The Longshot launcher kept opening on gfx906-0 (PCIe x8) from its own
  shortcuts. Menu shortcuts of the system get a copy in `~/.local/share/applications` (the
  original stays); the user's own and desktop icons are changed in place, keeping their
  permissions, with the original command kept to undo. A card shows which ones changed, with
  **Undo** (saving that program does not change them again until **Use in the menu** or
  `numapilot profile shortcuts KEY --apply`); a choice that goes back to automatic or is deleted
  puts them back. Steam games are left to their launch option. `numapilot profile shortcuts KEY`
  lists them; `profile set`/`rm` adjust them too.
- **Adjust warns when the program was opened directly.** The graphics card of a saved choice
  only reaches a program opened through numapilot (`numapilot run`, its menu shortcut, the Steam
  line). The Longshot launcher opened from its own shortcut always went to the boot card
  (gfx906-0, the MI50 at PCIe x8) whatever was chosen; the Adjust window now says so and points
  to the menu shortcut (or the Steam line).
- **The card list shows each card's PCIe width** (the slowest stretch to the processor), so the
  two MI50s on socket 0 can be told apart: gfx906-0 is at x8, gfx906-1 at x16.
- **AMD stuck-clock check by MHz.** The MI50 has two bottom levels (859 and 860 MHz); a card held
  low sitting on the second one was not seen as stuck. Now any current level within 5% of the
  lowest clock counts.
- **"The program sees" also limits memory.** With memory bound to one socket ("strict"), the
  program's scope gets a memory limit the size of that socket (unless the profile sets its own),
  so programs that size themselves by their control group (Java, .NET, Go, Node, some build
  tools) count 32 GB instead of 64 on the 2× Xeon server. The binding itself already worked
  (`Mems_allowed` = the socket); `/proc/meminfo`, which most programs read, still shows the whole
  machine: hiding it would need LXCFS and a mount namespace, left out on purpose.

## 0.5.7 — 2026-11-17

- **NVIDIA and Intel held at a low clock ceiling by another tool.** Like the AMD check: a
  card used by a program, busy and held below its top clock by a setting (NVIDIA: the
  "applications clocks setting" reason with no heat or power reason, as `nvidia-smi -lgc`,
  GreenWithEnvy or LACT leave it; Intel: running at a `gt_max_freq_mhz` under 90% of the
  factory one) goes back to its own clocks (`nvidia-smi -rgc`/`-rac`; the factory ceiling)
  after three checks in a row. Not when numapilot has its own ceiling for the card. NVIDIA is
  checked every 5 s and only while awake and used here; nvidia-smi is asked for the reasons
  only when the shared reading already shows it busy and below 80% of its top clock.
## 0.5.6 — 2026-11-17

- **AMD card stuck at its lowest clock in the "manual" level.** Setting a power profile (3D
  full screen…) needs the "manual" level, and in it the driver keeps the clock levels allowed
  before: a MI50 that LACT had put in "low" ran a Switch emulator at 72% with 859 MHz core and
  350 MHz memory. Now the profile change allows every core and memory level again
  (`gpuctl::open_dpm_levels`), and so does the return from "low" after the idle saving. The
  check for a busy card stuck at the lowest level (5 s at ≥ 50%) runs for every AMD card, not
  only those with idle saving on, and also catches "manual".
- `numapilot run`: the program is what comes after `env VAR=value…`. AppImage menu shortcuts
  start with `env DESKTOPINTEGRATION=1 …`, so `run` took `env` as the program, did not find the
  saved choice and opened the emulator on automatic, on another card.
- **Saved choices: Delete and Remove the menu shortcut.** "Back to automatic" became "Delete"
  (a second click confirms). A choice whose program file no longer exists (moved, renamed,
  uninstalled) says so, and a choice with a shortcut made by numapilot shows it, with a button
  that deletes only the shortcut. Deleting the choice also deletes the shortcut numapilot made
  for it (without the choice it would open the program on automatic).
- **Menu shortcut from the Adjust window.** For anything that is not a Steam game, "Create a
  menu shortcut" writes `~/.local/share/applications/numapilot-NAME.desktop`, which opens the
  program through `numapilot run`, so the graphics card and the rest of the adjustment apply
  from the start. Once it exists, the button becomes "Remove the menu shortcut". The command
  comes from the running program (an AppImage from its file, a script with its interpreter's
  command line) or, closed, from its file; the icon and categories from the program's own
  shortcut when it has one. The shortcut carries `X-Numapilot-Key=` to be found again.
- **AppImage programs show up by name and keep their settings.** A program running from an
  AppImage was listed as `AppRun` (the launcher inside every AppImage) with a key in a mount
  point that changes on every start (`/tmp/.mount_XXXX/…`), so a saved profile never applied
  again. Now the key is the `.AppImage` file (`$APPIMAGE`, the same key the "find installed
  app" window gives it) and the name is the file's (e.g. `lichii-linux-x86_64-pgo`).
  A process read in the middle of its exec(), before its environment exists, is read again on
  the next second (the first test caught `AppRun` that way and it lost its profile).
- **Programs lists every open program, idle ones too.** The service published a watched
  process only while it used ≥ 0.1 core or a card, so an emulator waiting in its menu vanished
  from the list and could not be adjusted. Idle ones are now published with `idle: true`;
  `numapilot status` and the web panel still leave them out.
- **Profiles survive updates that change the program's folder or file.** Keys drop the parts
  that change with each version: `Ryujinx-1.2.3` → `Ryujinx-*`, `RPCS3-v0.0.36-17920.AppImage`
  → `RPCS3-*.AppImage`, Snap revisions, Homebrew Cellar versions, build-hash folders
  (`claude-code/2.1.325/00b1b977bcc3`), `python3.12` → `python*`. Saved profiles and learned
  choices are converted when read, so nothing is lost.
- Program names cut by the kernel at 15 characters (`xdg-desktop-por`, `lichii-linux-x8`) show
  the executable's full name when it starts with them.
- **Lighter on small PCs (BC-250).** Measured on the server: the open window used ~20-35% of
  one core and now ~4%; the service reads much less each second.
  - Window: meters no longer slide to each new reading (each slide redrew the window at the
    screen's rate, 40-110 frames a second); per-process memory, GPU and disk are read only
    while the Programs tab or the Adjust window is open; the memory of each process (PSS) is
    read every 10 s instead of continuously; GPU use per process reads only the descriptors
    that point to `/dev/dri/` instead of every fdinfo.
  - Service: kernel threads are not read again every second; memory per socket of an idle
    process is read every 60 s (10 s while it works) and its cards every 15 s (5 s), spread
    over the seconds; the reserved sockets are computed once per second instead of once per
    process.
  - `NUMAPILOT_GUI_STATS=1` prints frames per second and the time of each part of the
    window every 10 s.

## 0.5.5 — 2026-11-17

- **Interface look, second pass.** Menu icons drawn with one line weight instead of the fonts'
  emoji. Status colors (fine, attention, problem) come from the theme everywhere, so the light
  theme keeps its contrast. Energy readings on the Machine tab are tiles and the health table
  has a header and status tags. The Adjust window is grouped (Processor, Memory, Priority and
  clock, Graphics card), with the processor limit next to the cores. History and fan-curve
  charts have their own background, a light grid and a filled area. Two long instruction
  paragraphs moved behind a "?" (Programs, Graphics cards).
- Screenshot switches: `NUMAPILOT_GUI_THEME=light|dark` and `NUMAPILOT_GUI_EDIT=KEY` (opens the
  Adjust window of a saved profile).
- **Interface look.** The strip of meters at the top shares one row between its cards (it used
  to wrap to a second row with fixed-width cards) and each card starts with what tells it apart
  (socket, card alias). The side menu is grouped (Programs, Hardware, Tools, System) and has a
  mark next to the name. Section titles have a rule under them. The readings of each graphics
  card (usage, VRAM, temperatures, fan, power / limit, clock) are tiles instead of a line of
  text. Small buttons keep a readable height.
- `NUMAPILOT_GUI_SHOT=file.ppm` (with `NUMAPILOT_GUI_SHOT_WAIT=seconds`): the interface saves
  its own picture and closes, without taking the place of the window already open. For
  screenshots without a screen grabber.
- `numapilot clock [PROGRAM] [--watch]`: the clock a program is really getting. CPU: the
  frequency of the CPUs its threads ran on during a short sample (not the average of every CPU
  it may use, most of them asleep), the governor and the CPUs allowed. GPU: the card it is
  really rendering on (DRM fdinfo), with clock, performance level, power profile, load, power
  and temperature. Without a name: the five programs using the most processor.
- Profile editor of a Steam game: **"Copy the line for Steam"** copies the launch options for
  that game with the card chosen in the profile (what the game already has is kept).
- **`bench-cores` measured the frequency governor, not the cores.** On the 2× Xeon server
  (schedutil + scx_lavd) each core was caught at 1.2 or at 2.2 GHz at random: the same core
  went from 23 to 42 ns between rounds, the "difference" was 50% and the order never repeated
  (27%), so the measurement was always rejected. The service now holds the performance governor
  on every CPU while measuring (new `full_clock` request, nothing saved, ends by itself after
  3 min if the measurement dies) and gives the previous one back; the warm-up is 30 ms and each
  round takes the best of 8 short passes. Same server: 16% between cores, noise 0.1%, order
  repeats 98–99%, so the core choice follows the measurement. The refusal message says which
  test failed (order did not repeat, or difference too small).
- `numapilot steam command GAME [--gpu CARD]`: prints the launch options to paste in Steam for
  one game (appid or part of the name), keeping what the game already has. `steam enable`
  only works with Steam closed; this is for when it is open. With `--gpu` the card is forced
  for that game; without it, the line that follows the saved profile and one per card.
- **A busy card forced to the lowest performance level goes back to auto.** On the server
  LACT had `performance_level: low` saved for both MI50: Elden Ring ran with the card at 99%
  and 859 MHz of 1700 (350 MHz memory clock), which is where its ~20 fps came from. With
  "idle saving" on, a card 5 s above 50% at level `low` that numapilot did not set itself is
  put back to `auto`; the doctor warns about a card forced low.
- **A Steam game with exclusive cores ran on every core except its own.** Skyrim on the
  server, 21 minutes played: 60 fps capped, but 85 stutters above 100 ms (up to 1.4 s). Steam
  moves the game to a control group of its own a moment after starting it; the exclusive
  cores were already reserved, so that group had all the cores but the game's, and the
  service, which trusted the affinity it saw, wrote that to the program's scopes (and then
  "reserved" all 88 CPUs, which reserves nothing). The service now keeps the cores `run`
  chose for every process of the launch and puts back in the scope a process that left it.
- **A game with a profile on the other socket did not open.** Skyrim on the server: Steam sits
  on socket 1, the profile sends the game to socket 0 (the card of the main monitor). `run`
  asked the service for the control group before taking its cores, the service made it with
  the cores the process still had (Steam's socket), and `run` then failed with
  `sched_setaffinity: Invalid argument`: Steam showed the game starting and closing. `run`
  now tells the service which cores it is taking, and if it still cannot take them it opens
  the program anyway and logs the reason.
- **A program opened while cores are reserved is no longer ignored.** With "exclusive cores"
  in use, anything opened meanwhile is born without those cores, and the service took that
  for an affinity chosen by another program (taskset) and left it alone for good: no profile,
  no placement. Seen on the server by reopening an exclusive program right after closing it:
  the second run stayed out of the table and did 211 M iterations/s per thread instead of
  ~400. The service now recognizes "everything (or one socket) minus the cores it reserved".
- A program with a processor limit opened while the machine mode was changing kept the whole
  socket: the mode restarts the sched_ext scheduler (2-3 s without it on the server) and the
  limit was planned as a quota that LAVD then does not enforce. The service chooses the cores
  again a few seconds after the scheduler changes.
- `profile rm` of a program with no saved profile says so instead of "profile deleted".
- `profile set` refuses a socket, a CPU or a card this PC does not have (it saved the profile,
  which then did nothing), and `vm check CARD` says when the card does not exist. Found by a
  sweep of 163 command lines, valid and invalid, on the server: no crash, no hang.
- **Low latency now also gives the full clock.** A program with "low latency" gets its cores
  (both threads of each) in the `performance` governor while it runs, like maximum turbo does
  for its socket. Measured on the 2× Xeon server (schedutil + scx_lavd), 6 s per case, a 0.5 ms
  sleep followed by a short burst of work (what a game frame looks like):

  | profile | wake-up delay p99 / max, idle | max with 40 busy threads around | burst of work |
  |---|---|---|---|
  | automatic | 120 µs / 49 ms | 15 ms | 1058 µs |
  | 8 cores, no HT, high priority | 120 µs / 148 µs | 130 ms | 1044 µs |
  | + low latency (before this change) | 107 µs / 119 µs | 162 µs | 1038 µs |
  | + exclusive cores + Game mode | 109 µs / 134 µs | 118 µs | 557 µs |
  | maximum turbo, 4 cores | 65 µs / 113 µs | 117 µs | 490 µs |

  Low latency and exclusive cores already removed the long delays; only the profiles that
  reached the `performance` governor (Game mode, maximum turbo) halved the burst.

  Measured again with this change installed: "+ low latency" does the burst in 536 µs (was
  1038) and 386-417 M iterations/s per thread (was ~210); maximum turbo reopened three times
  in a row keeps its 4 cores, the reserved socket and 413-444 M iterations/s.

- **Interface no longer freezes on the BC-250** (switching tabs took ~2 s, scrolling stuttered).
  Measured on the board: the voltage regulators (`bc250_vrm`) are read over I2C, 20-47 ms per
  file and ~0.3-0.5 s for all of them, and the interface read them on screen once a second,
  plus twice per frame on the GPU tab. Other readings done while drawing: the system services
  list (~0.8 s every 5 s), the startup list (~0.9 s every 5 s), the board's first setup
  (~0.15 s), systemctl for the clock governor, the EFI core unlock check and each process's
  memory (PSS, ~70 ms every second). All of them now run in threads and the screen shows the
  last result. The service and the command line reuse a VRM reading under 1 s old.
- The interface logs a frame that took more than 150 ms, with its tab (`numapilot log`).

- Service log: the automatic machine mode line is in English on every system (it came out as
  "regra automática" on a pt_BR one).

## 0.5.2 — 2026-11-15

- QA round on the Nitro 5 laptop:
  - **Core order: measured cache latency where it matters, the firmware's preferred cores where
    it does not.** When the cache measurement is reliable (the 2x Xeon's ring) it decides; when it
    is not (a single-CCX Ryzen, where every core sees the L3 the same) the firmware's ranking
    decides (`amd_pstate_prefcore_ranking`, or ACPI CPPC `highest_perf` on Intel Turbo Boost Max /
    hybrid); otherwise the system order. On the Nitro 5: 2 cores → CPUs 6, 10; 6 cores → without
    the two the firmware ranks last. `run --dry-run` and `bench-cores` say which order is in use.
  - **Cache order per core measured before it is needed.** A profile that picks some of the
    cores (a count, no hyper-threading, or a processor limit as cores) on a processor never
    measured: `numapilot run` measures first and then picks the cores (dry-run says it will);
    the interface measures before saving such a profile; the service measures as soon as the PC
    is idle and applies the order to the programs it placed. A measurement deleted with
    `bench-cores --clear` counts as a choice (system order) and is not redone.
  - **The order must repeat to be used.** On the Nitro 5 a measurement gave 8.8% between cores
    with 1.2% noise and was accepted, but the fastest core changed at every new measurement (the
    firmware's preferred-core ranking even put that "fastest" core last). The even and the odd
    rounds are now judged apart and must agree (rank correlation ≥ 0.8); 8 rounds instead of 4;
    automatic measurements are skipped while the PC is busy, and `bench-cores` warns about it.
  - **Processor limit works with sched_ext (LAVD).** The kernel ignored `cpu.max` (measured: a
    150% limit ran at 16 cores). Under a sched_ext scheduler the limit now becomes a number of
    physical cores, rounded up (150% → 2 cores; measured: 2 cores' worth), in `run`, in the
    service and in the interface, which says how it was applied.
  - **"N CPUs" and hyper-threading:** with HT on, 4 CPUs are 2 physical cores with both threads,
    half the speed of 4 cores (measured 27 k vs 51 k). Turning on "limit to" in the interface
    now starts with HT off and shows how many physical cores the number means; `run --dry-run`
    says it too. The meaning of HT on is unchanged (the maximum-turbo panel relies on it).
  - Exclusive cores reserve whole physical cores: nothing else runs on the other thread of a
    reserved core.
  - **Exclusive cores, maximum turbo and the per-program machine mode did nothing for programs
    opened by `numapilot run`** (which is how Steam games start with numapilot): the service
    marks them "manual (numapilot run)" and those features only looked at programs it had placed
    itself. Measured on the Nitro 5: opened directly, a profile with exclusive cores 0-3 moved
    the rest of the system to 4-15; through `run`, nothing. They now count both, like low latency
    already did.
  - A profile **without a CPU choice** (only the machine mode, for example) never took effect
    on a one-socket PC: the service only "places" a program when there is something to place,
    and those features waited for that. Profiles now take effect while the program is followed
    at all (placed or watched) or opened by `run`.
  - Saving a profile right after the program closed reported "1 process adjusted": the process
    was still in the service's table. Exited processes are skipped.
  - **The NVIDIA "off" mode hung the laptop card at login.** Right when the old KWin quit, the
    service saw the card free and removed it; the new KWin opened it during the removal and the
    driver waited for it until a reboot (it also froze the service's main loop). The removal now
    needs a running KWin started without the NVIDIA (the service reads its environment) and the
    card free for 6 s in a row, and it runs in its own thread. The login script also sets Mesa's
    EGL for the session: with `KWIN_DRM_DEVICES` alone KWin's EGL still loaded the NVIDIA driver.
  - **Desktop only on the integrated GPU** (KDE): Machine → Laptop or
    `numapilot hybrid desktop integrated|all`. KWin opens `/dev/nvidia0`, `nvidiactl`,
    `nvidia-modeset`, the render node and the card, so the NVIDIA never sleeps; with the numapilot
    service stopped and Dynamic Boost off it still stayed awake, and taking it off the PCI bus with
    KDE open hangs (NVRM waits for KWin forever). A Plasma env script now limits KWin to the
    integrated GPU at each login unless a screen is connected to an NVIDIA output (HDMI, or the
    laptop screen with the MUX on the NVIDIA). Cards are found by PCI address at login; turning it
    off also clears the variable from the systemd user manager (linger). The doctor points to it.
    The README no longer says KDE carries on after the card is removed with the desktop holding it.
  - **Laptop NVIDIA that never sleeps was reported as "nothing holding it".** KWin runs with
    `cap_sys_nice`, so its `/proc/PID/fd` is hidden from the user: doctor, selftest and
    `hybrid status` (run as the user) could not see that KWin keeps a context with VRAM on the
    NVIDIA (the card never suspended in 26 h). The service now publishes in `dgpu.json` who keeps
    the card awake, in every mode and on AC too; the user-side tools read it. The doctor shows
    "desktop holding the NVIDIA" with the `KWIN_DRM_DEVICES` fix and names the NVIDIA outputs
    that stop working with it (HDMI on the Nitro 5); a warning on battery. `hybrid status` shows
    the card's state and holders, and no longer says Xwayland "does not hold the NVIDIA".
  - The doctor said "acer_wmi predator_v4: on" because of a `modprobe.d` line, even with
    acer_wmi blacklisted and not loaded. It now reads what the kernel loaded: acer_wmi and its
    parameter, linuwu_sense, its model parameter and whether it exposed anything, the blacklist,
    and whether any power profile exists. When linuwu_sense is loaded but did not recognize the
    laptop it says so and gives the `nitro_v4=1`/`predator_v4=1` option for the model.
  - "Other controllers running" now knows DAMX (Div Acer Manager Max, which reloads
    linuwu_sense by itself) and LACT, and gives the `systemctl disable --now` for their service.
  - Rules no longer match words that ordinary commands name (`man make`, `nvim steam`,
    `which blender`): the first arguments only count as the program after a launcher or
    interpreter (`python`, `env`, `flatpak run`, `gamemoderun`, `bash script`...).

- **Laptop with NVIDIA: `run --gpu nvidia-0` opened Vulkan programs on the integrated card.**
  The NVIDIA branch set `MESA_VK_DEVICE_SELECT*`/`DRI_PRIME` and also listed them to be removed;
  `run` removed after setting, so Mesa's device-select layer left the Radeon first and programs
  that take Vulkan device 0 (native games, vkmark) ran on it. `gpu-test` applied the lists in the
  opposite order and reported "right". A variable is now either set or removed, both apply the
  lists in the same order, and tests check the final environment on a Radeon + NVIDIA laptop.

- QA round on the BC-250:
  - A profile saved with an exact CPU list (`profile set KEY --cpu cpus:4-7`) got the whole
    socket: the service turned the list into its node. It now keeps the list.
  - Machine modes on a PC without cpufreq (BC-250) no longer log 16 governor errors and a turbo
    warning: each setting is only applied where the system exposes it.
  - `run --cpu cpus:0-99` on a 16-thread PC is cut to the CPUs that exist (and fails when none do).
  - `run --compute` on a PC with no ROCm card and a single GPU uses that GPU, as `--gpu compute`
    already did.
  - Tools that only name a game (`pgrep -f Game.exe`, `pkill`, `strace`...) no longer match the
    games rule through its `*.exe` glob.
  - Free RAM in the web panel and in the automatic node choice counts the file cache as free
    (the panel showed "1 of 15 GB free" with 10 GB available).
  - `profile list` shows cores, exclusive, limits, priority and mode; `vm check` suggests a card
    of this PC (it named the server's `rx470-0` everywhere) and nothing when there is only one.

- **Maximum turbo now delivers the clock.** While a program with this profile runs, its socket
  goes to the `performance` governor (and back afterwards). Measured on the 2× Xeon server
  (schedutil + scx_lavd), the same 4 reserved cores did 256 M iterations/s per thread before
  and 419 with `performance`.
- A program with exclusive cores or maximum turbo **reopened right after closing** (or started
  while another one held the cores) lost its profile: the kernel refused the affinity while the
  process was still in the rest of the system's control group, and the service gave up. It now
  goes into its own group first.
- **Awake-core count (Turbo line, `numapilot turbo`)**: a core that slept through the whole
  interval was counted as awake (a socket with 4 busy cores and 18 asleep read "21 awake"),
  because the kernel only credits idle time when the core wakes up.
- Profiles with **exclusive cores, maximum turbo or a machine mode** now need the same
  permission as changing the machine (`admin_groups`): they affect every user of the PC.
- Adjust…: the **processor limit** warns when a sched_ext scheduler is running; with scx_lavd
  the kernel did not enforce it (`cpu.max` at 25%, program at 400%, never throttled).
- `profile rm` answers "profile deleted" (it said "saved"); `web --bind 127.0.0.1 --url` gives a
  link with that address, not the LAN one; the last Portuguese words left `startup --help`.
- **Automatic mode expands to both sockets on time.** Each program's CPU usage is now divided
  by its own sampling interval. Before, every ~10 samples the reading swung by ±17% (70 then 50
  cores for a steady 60-core load), which reset the saturation counter: on the 2× Xeon server a
  program at 99% of a socket took 47 s to expand instead of the configured 10.
- **Lab → apps inside the container now open.** Terminal apps (htop, nvtop, vim, python) open in
  a terminal on the PC, and the lab's JupyterLab/Jupyter Notebook shortcuts open the server that
  is already running in the browser; before, they were started detached and showed nothing.
- `gfx906-rocm llm update`: the validation accepts the cards by their commercial name ("AMD
  Radeon Pro VII"), which is how llama.cpp lists the MI50s; it failed with "listed no gfx906".
- `doctor` and `selftest` agree on cards whose driver gives no clock/voltage table with OverDrive
  already on (MI50): no more advice to turn OverDrive on.
- `boot status` says when its file was not created yet and which other file sets OverDrive.
- `selftest`: core and CU unlock checks only on boards that have them (BC-250), not on MI50s.
- Lab: when the image has no PyCharm the button is **PyCharm (install)**: it saves
  `LAB_PYCHARM=1` and rebuilds the image, instead of running a command that could only fail.
- Interface: links and programs it opens no longer stay behind as zombie processes.
- Installer: the final diagnosis waits for the service that has just restarted (it could report
  one failure in its first seconds) and shows the failed lines, which the 25-line tail hid.
- Service: no more empty "GPU …:" log lines; it exits right after restoring everything (it
  once stayed alive until systemd killed it 10 s later).
- **English is now the project's language**, to make collaboration easier. The code's texts, the
  command line, `--help`, logs and reports are in English; the interface (and the messages it
  shows) is available in English and Portuguese (Settings → Language, or `NUMAPILOT_LANG=pt`;
  without a choice, Portuguese only on a `pt_*` system). `README.md` is English and
  `README.pt-BR.md` is the Portuguese version.
- **Command names in English**: `startup` (was `inicio`), `services` (`servicos`), `selftest`
  (`autoteste`), options `--user`, `--running`, `--failed`, `--lines`, `--delay`, `--yes`,
  `--out`, `--quick`, `--show`, `--clear`, and values `machine mode game|ai|quiet`,
  `hybrid hybrid|integrated|leave`, `gpu-memory default`. The old names still work.
- Log levels are now `ERROR`/`WARN`; self-test statuses are `WARN`/`FAILED`/`SKIPPED`.
- The community recipes (`recipes/default.toml`) are in English; their Portuguese texts moved
  to the translation table. The file format version is now 2.
- Code comments, internal names and the installer (`install.sh`, `uninstall.sh`) are in English.
- **Latência do cache por núcleo** (`numapilot bench-cores` e botão "Medir núcleos" no Mapa):
  mede o acesso ao cache L3 a partir de cada núcleo e, quando a diferença é maior que o ruído da
  medição, a escolha de núcleos (perfis com número de núcleos e o turbo máximo) passa a preferir
  os mais rápidos, em ordem. Vale também em PCs de um processador. Se a diferença for pequena,
  nada muda. `--mostrar` exibe a última medição e `--apagar` volta à ordem do sistema.
- **Turbo máximo** (perfil pronto e opção no Ajustar…, só com 2 processadores): o programa fica
  em poucos núcleos e o resto do sistema sai do socket inteiro, para o clock subir ao degrau mais
  alto do turbo. Com a opção marcada, o Ajustar… deixa escolher 2 a 16 núcleos e mostra o clock
  máximo de cada escolha pela tabela do processador.
- **Limite de processador** por programa em % de um núcleo (`CPUQuota`), e perfis prontos novos:
  Edição de vídeo e Segundo plano.
- **Histórico por programa**: o serviço guarda um ponto por minuto (6 h) de processador e memória;
  o Ajustar… mostra média, pico e um gráfico, para escolher limites com dados.
- **Conferência de memória** (Máquina → Saúde): pentes, velocidade em uso contra a suportada,
  pentes diferentes e desequilíbrio entre os processadores.
- **Exportar/Importar escolhas**: aba Escolhas salvas e `numapilot profile export|import`; ao
  importar de outro PC, núcleos e placas que não existem aqui voltam para o automático.
- **Idioma**: Configurações → Português / English (parcial: menu, títulos e barra da aba
  Programas; `src/bin/numapilot-gui/i18n.rs`).
- **Turbo por núcleos acordados** (Intel): o Mapa mostra, por processador, quantos núcleos estão
  acordados e até que clock o turbo vai com isso; passe o mouse para ver a tabela inteira. Avisa
  quando os estados profundos (C3/C6) estão desligados. Também em `numapilot turbo`.
- **Buscar app instalado…** (aba Programas): lista atalhos do menu, Flatpak, Snap, jogos da Steam e
  AppImages, com busca, e abre o Ajustar… sem o programa estar aberto. A escolha fica salva para a
  próxima abertura (`src/apps.rs`).
- **Conferir a escolha de placa**: `numapilot gpu-test [APELIDO]` e o botão "Testar a escolha desta
  placa" rodam vulkaninfo e glxinfo como um jogo rodaria e mostram qual placa respondeu. A aba
  Programas avisa quando o programa está numa placa diferente da escolhida.
- **DirectX**: reserva pelo filtro do DXVK/VKD3D (`DXVK_FILTER_DEVICE_NAME`,
  `VKD3D_FILTER_DEVICE_NAME`) com o nome Vulkan confirmado da placa, quando o modelo é único no PC.
  `NUMAPILOT_NO_DX_FILTER=1` desliga.
- **Grupo de controle desde o início**: o `numapilot run` manda a chave do programa ao pedir os
  limites, e o programa já nasce dentro do grupo certo (antes o pedido usava o perfil do próprio
  numapilot).
- **Permissões do serviço**: mudar a máquina inteira (modos, ventoinhas, clock/voltagem, avisos)
  só para root ou grupos de `daemon.admin_groups` (padrão `wheel`, `sudo`, `numapilot`; `["*"]`
  libera). Escolhas por programa continuam por usuário. Painel web: token criado já com 0600 e
  espera de 2 s depois de 10 tokens errados seguidos.
- **Desinstalar…** mostra sempre os caminhos que serão apagados, os pacotes que saem junto
  (`pacman -Rns`) e os comandos exatos, e grava tudo no registro.
- **Abas do menu**: Configurações → desmarcar as que este PC não usa.
- **BC-250, primeira configuração**: passos em ordem (pronto / falta / opcional) na aba Placas e em
  `numapilot board setup`.
- **Desinstalar…** nunca apaga pastas de ferramentas ou de trabalho como "pasta do programa"
  (`~/go`, `~/.cargo`, `~/.conda`, `~/.dotnet`, `~/flutter`, `~/Projetos/...`, `~/Downloads`...).
- Inicialização e Serviços: acesso remoto (`sshd`, Tailscale, ZeroTier), bluetooth, contas e rtkit
  entram nos protegidos (desligar o ssh num PC sem tela tranca você fora).
- Cartão de VRAM das integradas mostra "0.4 / 0.5 GB" em vez de "/ 0 GB".
- README com capturas novas (tema atual), selos, galeria e `tools/capturas` para refazê-las
  (`NUMAPILOT_GUI_TAB`, `NUMAPILOT_GUI_SIZE`, `NUMAPILOT_PROC_STAT`, `NUMAPILOT_MEMINFO`).

## 0.5.1 — 2026-11-09

- Inicialização: **Detalhes** mostra de onde cada item vem (arquivo de inicialização e pacote dono,
  programa de verdade mesmo atrás de `node`/`python`/`sh -c`, origem: repositório, AUR, Flatpak,
  npm, pipx, cargo, comunidade, AppImage ou instalado à mão; tamanho, pasta e configurações; abrir
  pasta, ver na aba Programas, log) e **Desinstalar…** remove do jeito certo para a origem, parando
  o serviço e apagando a inicialização que ficaria para trás (opcionalmente as configurações e a
  pasta). Também `numapilot inicio origem|desinstalar ID`.

## 0.5.0 — 2026-11-09

- Aba **Inicialização** (e `numapilot inicio`): tudo que abre quando o sistema liga, como no
  Windows: programas do login (autostart do usuário e do sistema, restauração de sessão do KDE),
  serviços do usuário e do sistema, componentes da sessão; com o que está rodando e a memória.
  Ligar/desligar (reversível, só vale para o próximo login/boot), remover o que você criou e
  adicionar programa instalado, aberto agora, arquivo (AppImage, .sh, binário) ou comando, com
  espera opcional. Essenciais protegidos.
- Aba Programas: **Abrir ao iniciar** em cada programa.
- Aba **Serviços** (e `numapilot servicos`): todos os serviços do sistema e do usuário com estado,
  se abrem no boot e memória; filtros (rodando, parados, com falha); Iniciar, Parar, Reiniciar e
  Log (journal). Serviços do sistema pedem a senha; os essenciais não podem ser parados.
- **Disco e rede**: coluna Disco (leitura + escrita por programa) na aba Programas, com o total no
  cabeçalho; seção "Discos e rede" no Mapa com leitura, escrita e % ativo de cada disco e
  download/upload de cada placa de rede, com o último minuto.
- README reescrito: o que faz, PCs testados, instalar e atualizar, cada aba da interface com
  capturas novas, linha de comando, guias por hardware (servidor, IA, notebook, BC-250), jogos.
- BC-250: o botão do BC250 Control Center diz o que faz ("Gerenciar núcleos, CUs, frequências e
  voltagens" / "Instalar o BC250 Control Center").

## 0.4.0 — 2026-11-09

### BC-250 (com ideias do [BC250 Control Center](https://github.com/movacx/bc250-control-center), MIT)
- Telemetria embaralhada com 8 núcleos: a dica de correção agora depende do kernel em uso
  (tabela de 8 núcleos → ligar o "SMU Reporting Patch"; `cs_legacy_8core_metrics=1` → tirar,
  porque saiu do kernel; kernel comum → desligar o patch ou usar o linux-cachyos-bc250).
- CUs liberados pelo próprio kernel (`amdgpu.bc250_cc_write_mode=3`) aparecem no doctor,
  no autoteste e na aba Placas, com o aviso para não usar o desbloqueio ao vivo junto.
- 8 núcleos: diz se o desbloqueio fica ao desligar da tomada (biosmod ou EFI shim) ou não
  (bc250-core-unlock); detecta o bc250-efi-core-unlock.
- Clock da GPU acima de 3000 MHz é descartado na BC-250 (leitura da tabela errada).
- Mais programas da comunidade na aba Placas: bc250-core-unlock, bc250-efi-core-unlock,
  bc250-cu-live-manager, BC250-Telemetry e bc250-memory-temperature.

- Aba Placas da BC-250: resumo **agora** com núcleos e clock da CPU, CUs e clock da GPU. Os CUs
  vêm da leitura ao vivo do BC250 Control Center quando existe (antes era só o que o driver
  contou no boot, que não muda com o desbloqueio ao vivo).
- Programas da comunidade com **Instalar/Atualizar** na versão mais nova: BC250 Control Center
  em destaque (pacote `bc250-control-center-git`; o nome antigo na receita não existia no AUR),
  `umr-git`, e por git (com `git pull` para atualizar) o bc250-cu-live-manager, bc250-core-unlock,
  bc250-core-cu-unlock, bc250_smu_oc (pipx) e BC250-Telemetry.

### Correções
- O serviço gravava "modo da máquina: ... (0 erro(s))" como ERRO.

## 0.3.0 — 2026-11-09

Primeira versão com release no GitHub (a 0.2.0 ficou sem tag). Junta tudo desde a 0.2.0:

### Vários PCs
- Suporte além do servidor: NVIDIA (driver oficial, sensores, PRIME, limites, deslocamento de
  clock), notebook, Intel, AMD de qualquer geração e placas da comunidade (BC-250, BC-160).
- Painel com todos os PCs, Wake-on-LAN, perfis compartilhados, backup diário de todos no PC
  principal, versão de cada PC no painel e atualização pela interface.
- `numapilot self-update` mostra o commit instalado e avisa quando a pasta ou o GitHub têm
  versão mais nova; fluxo "Vários PCs no mesmo código" no README.

### Interface
- Visual novo: menu lateral, cartões de medida, tema claro e escuro.
- **Programas** em tabela, no estilo de um monitor do sistema: colunas ordenáveis (nome, PID, CPU,
  memória, GPU, memória da GPU, placa) com totais, seções Aplicativos e Sessão e sistema, linha
  que abre com os processos, busca, e botões **Encerrar** e **Forçar parada** protegidos (nunca
  o kernel, o sistema, outros usuários, a sessão gráfica nem o próprio numapilot).
- Mapa com o último minuto por thread e a temperatura do processador.
- Aba **Testes** com o roteiro desta máquina e relatório.

### Placas de vídeo
- Undervolt automático com teste de carga (NVIDIA, RDNA2+, Vega20/RDNA1).
- OverDrive sem editar o kernel (`numapilot boot overdrive on`).
- RDNA3/RDNA4 (RX 7000/9000): ventoinha pela curva do firmware; o doctor explica quando falta
  ligar o OverDrive.
- Upscaling por jogo (FSR 4, DLSS e XeSS pelo Proton, OptiScaler).
- Memória da GPU integrada para IA (`ttm.pages_limit`).

### Máquina
- Modos (Jogo, IA, Silencioso) automáticos por programa e por horário; energia em kWh e R$.
- CPU por socket, uncore, RAPL, sched_ext, ventoinhas da placa-mãe, mitigações e parâmetros do
  kernel.
- Saúde do hardware (SMART, ECC, RAS das MI50, bateria).
- Notebook: ryzenadj, Acer, NVIDIA só quando precisar (desliga sozinha), programas do login na
  integrada.
- Máquina virtual Windows com placa própria (VFIO).

### IA, laboratório e streaming
- Otimizador do servidor de IA (`gfx906-rocm llm tune`), computação por arquitetura (gfx906,
  ROCm oficial, CUDA, Vulkan).
- Avisos no celular (ntfy), `/metrics`, Sunshine pelo painel (codificação por software na BC-250).

### Diagnóstico e instalação
- `numapilot autoteste`, registros em arquivo (`numapilot log`) e `numapilot doctor` mais completo.
- Instalador confere e instala o que falta (pacman e AUR), backup e restauração.

### Testado em
- Notebook Acer Nitro 5 (Ryzen 7 6800H + RTX 3070 Ti), BC-250, PC CC150 + RX 9060 XT.

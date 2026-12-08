<#
  OceanBay launcher: a window to pick the game folder and the options, then
  start the layer. Settings are kept in launcher.ini beside this script.

  From Clancy's launcher (by ka1qux, GPL-3.0-or-later), changed for this
  layer's commands and settings; where it is from is in CREDITS.txt.

  Layout it looks for (the folder tools\package.ps1 makes):
    <root>\OceanBay.cmd, launcher.ps1, launcher.ini
    <root>\bin\ocean-bay.exe, bin\D3D12\ (Agility SDK), bin\shader-replace\,
    <root>\bin\fsr\ (optional, AMD FidelityFX DLLs)
    <root>\data\ (saves, settings), cache\, logs\
  Run from a clone of the repository instead, it uses target\release\ocean-bay.exe
  and target\shader-replace, and keeps data, cache and logs in %LOCALAPPDATA%\ocean-bay.

  -DryRun prints what would be started instead of starting it.
  -PlayNow starts the game at once with the settings saved last, without the window.
  -Screenshot <folder> saves a picture of each tab there and closes (docs).
  Windows PowerShell 5.1: this file is UTF-8 with a byte order mark (its
  Portuguese text), which 5.1 needs to read it as UTF-8.
#>
param([switch]$DryRun, [switch]$PlayNow, [string]$Screenshot, [string]$Lang)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$ini = Join-Path $root 'launcher.ini'
$repoUrl = 'https://github.com/JulioCacko/OceanBay'
# The latest release, asked of GitHub's API (no sign-in; nothing of the PC is sent but the request itself).
$releaseApi = 'https://api.github.com/repos/JulioCacko/OceanBay/releases/latest'
# This copy's version: VERSION beside the launcher (a release folder) or at the source tree's root.
$version = '0.0.0'
foreach ($vf in (Join-Path $root 'VERSION'), (Join-Path (Split-Path -Parent $root) 'VERSION')) {
    if (Test-Path -LiteralPath $vf) { $version = (Get-Content -LiteralPath $vf -TotalCount 1).Trim(); break }
}
$agilityUrl = 'https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.621.0'
$fsrUrl = 'https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/tree/main/Kits/FidelityFX/signedbin'

# --- the launcher's own text, in English and Portuguese -------------------------------
# v_* are the names shown for a choice's values; the values written stay the same.
$texts = @{
    en = @{
        subtitle = 'Xbox Series compatibility layer for Windows (Direct3D 12)'
        ready = 'Ready to play'; missing = 'Something is missing: see Game'; missing_tip = 'Click to see the Status list on the Game page'
        tab_game = 'Game'; tab_display = 'Display'; tab_quality = 'Quality'; tab_controls = 'Controls'; tab_advanced = 'Advanced'; tab_tools = 'Tools'; tab_ach = 'Achievements'
        tab_menu = 'Game menu'; grp_m_picture = 'Picture'; grp_m_start = 'At the next start'; grp_m_untested = 'Untested'
        menu_page_note = 'Every option of the F10 menu the other pages do not have, as the menu lists them. A change is written at once; F10 in the game still changes them.'
        menu_page_none = 'Choose the game folder (Game page) to see these options.'; m_menu_set = 'Not written:`n`n{0}'
        grp_m_presets = 'Presets'; preset_low = 'Low'; preset_medium = 'Medium'; preset_high = 'High'
        preset_tip = 'Shadows, lighting, reflections, water, trees and particles at {0}, ray tracing {1}, texture detail (Quality page) {2}; also render scale 1/1, motion blur off, gamma 30.'
        grp_game = 'Game'; grp_status = 'Status'; grp_window = 'Window and picture'; grp_frame = 'Frames and light'
        grp_aa = 'Anti-aliasing and upscaling'; grp_memory = 'Card memory'; grp_input = 'Input'; grp_mouse = 'Mouse'; grp_pad = 'Gamepad'
        grp_debug = 'Diagnostics'; grp_pipelines = 'Shaders and pipelines'; grp_extra = 'More variables'
        grp_files = 'Logs and files'; grp_launcher = 'This launcher'
        game_folder = 'Game folder'; browse = 'Browse...'; browse_desc = 'The folder with game_scarlett_master.exe (your own copy of the game)'
        console = 'Console'; console_note = 'Series S: less memory, lower settings'
        game_language = 'Menu language'; game_language_note = 'The layer''s menus and overlay (F10)'
        prompts = 'Button icons'; prompts_note = 'The buttons the game shows, chosen once at the start'
        skip_intro = 'Skip the intro movie'; skip_intro_note = 'Straight to the menu'
        st_layer = 'Layer (ocean-bay.exe)'; st_agility = 'Direct3D 12 Agility SDK'; st_fsr = 'AMD FidelityFX (FSR), optional'; st_dlss = 'NVIDIA DLSS, optional'; st_game = 'Game folder'; st_cache = 'Shader cache'
        found = 'found'; not_found = 'not found'; agility_missing = 'missing (required)'; fsr_missing = 'not there: the game''s own AA'
        game_ok = 'game_scarlett_master.exe found'; game_wrong = 'no game_scarlett_master.exe'; game_none = 'not chosen'
        game_empty = 'game_scarlett_master.exe is {0}: an incomplete copy of the game'; game_cloud = 'game_scarlett_master.exe is in the cloud, not on this PC'
        m_game_empty = 'game_scarlett_master.exe in this folder is {0}: the game was not copied whole (a copy or an extraction cut short). Copy the game folder again.'
        reco = 'Recommended settings'; reco_wait = 'Reading this PC...'; b_reco = 'See suggestion'
        reco_note = 'For {0} ({1} GB), a {2}x{3} screen at {4} Hz and {5} GB of RAM'
        m_reco = 'For this PC ({0}):`n`n{1}`n`nApply these? (A starting point by the card''s memory and the screen; change anything afterwards.)'
        m_reco_same = 'Your settings already match the suggestion for this PC ({0}).'
        m_reco_first = 'OceanBay can set its options for this PC ({0}):`n`n{1}`n`nApply them now? (The Game page keeps the suggestion: Recommended settings.)'
        reco_ram = 'Under 16 GB of RAM: close other programs while playing.'
        t_update = 'Updates'; b_check = 'Check now'; b_update = 'Update to v{0}'
        upd_current = 'Installed: v{0}. '; upd_latest = 'This is the newest version.'; upd_new = 'v{0} is out: Update downloads it from GitHub, checks it and installs it over this folder (your saves, settings, cache and the DLLs stay).'
        upd_checking = 'Looking for a newer version...'; upd_failed = 'Could not reach GitHub ({0}).'; upd_dev = 'Updates install into a release folder (from the zip); this one runs from a source tree.'
        upd_banner = 'v{0} is out: Tools > Updates'
        home_upd = 'New version: v{0}'; home_upd_note = 'Update downloads it from GitHub, checks it and installs it over this folder; your saves, settings and cache stay'
        m_update = 'Update OceanBay from v{0} to v{1}?`n`nThe zip (about {2} MB) comes from this project''s GitHub Releases and is checked against its published SHA-256 before anything is replaced. Your saves, settings, shader cache and the DirectX/FSR DLLs stay.'
        m_update_done = 'OceanBay is now v{0}. The launcher opens again.'; m_update_bad = 'The update was not installed: {0}'
        m_nv_heap = 'Your NVIDIA card keeps compiled shaders in a heap of 512 MB by default, too small for this game: it can crash with "Device Lost" (0x887A0005) after a while.`n`nOceanBay will raise it in the NVIDIA driver, for ocean-bay.exe only (a driver profile named "OceanBay (shader heap)"). Windows asks for administrator permission once.`n`nSet it now?'
        m_nv_heap_failed = 'The NVIDIA setting was not changed ({0}). The game starts anyway; you can set it later from an administrator PowerShell in the bin folder: .\ocean-bay.exe nvprofile'
        m_memory = 'Windows can give programs at most about {0:N0} GB of memory on this PC ({1:N0} GB of RAM and the page file{2}). The game commits up to about 30 GB, and Windows and other programs need their share: when it runs out, the game closes (often with "Failed to allocate").`n`nFix: {3}, then restart Windows.`n`nPlay anyway?'
        m_memory_fixed = 'Start, type "View advanced system settings", Performance: Settings, Advanced, Virtual memory: Change; set a page file with a maximum of at least {0:N0} MB (or tick "Automatically manage")'
        m_memory_disk = 'free at least {0:N0} GB on {1}, where Windows grows the page file, or move the page file to a drive with more space (Start, type "View advanced system settings", Performance: Settings, Advanced, Virtual memory: Change)'
        m_memory_now = ', which can grow to {0:N0} GB'
        m_game_cloud = 'game_scarlett_master.exe in this folder is a cloud file (OneDrive or similar) that is not on this PC. Right-click the game folder > Always keep on this device, or copy it to a folder outside the cloud.'
        cache_mb = '{0} MB (later starts are quick)'; cache_empty = 'empty (the first start compiles)'; get_it = 'Get it'; get_it_tip = 'Downloads it from the official source (Microsoft, AMD) and checks its signature'
        window = 'Window mode'; window_note = 'Alt+Enter switches while playing'
        resolution = 'Render resolution'; resolution_note = 'Default: the game''s own'
        screen = 'Picture at the size of the screen'; screen_note = 'Sharper below 4K'
        rate = 'Frame rate cap'; rate_note = 'The console''s own steps'
        hdr = 'HDR10 output'; hdr_note = 'Rec.2100 PQ; needs HDR on in Windows. Off: SDR, gamma 2.4'
        exposure = 'Exposure (EV)'; exposure_note = 'Brighter or darker picture; double-click: back to 0'
        live_note = 'These are written into the game''s settings: F10 in the game still changes them; F9 shows the performance panel.'
        presets = 'Presets'; pre_best = 'Best picture'; pre_balanced = 'Balanced'; pre_fps = 'Most FPS'
        pre_tip = 'Sets {0}, the newest FSR and FSR''s default sharpening. Frame generation is left as it is.'
        upscaler = 'Anti-aliasing / upscaler'; upscaler_note = 'Native: anti-aliasing only. %: the render size per side'
        fsr_version = 'FSR version'; fsr_version_note = 'Newest: FSR 4 where the card has it'
        sharpening = 'Sharpening'; sharpening_note = 'FSR''s own'
        framegen = 'Frame generation'; framegen_note = 'Smoother, a little more latency. MVFG: the layer''s own, any card'
        texture = 'Texture detail'; texture_note = 'Lower: for cards of 8-10 GB'
        budget = 'Streaming budget'; budget_note = 'Lower: for small cards'
        no_fsr = 'No FSR DLLs in bin\fsr: the game''s own anti-aliasing is used (see Game).'
        upscaling_note = 'Upscaling renders below the output size: faster, a little softer.'
        input = 'Input'; input_note = 'Automatic: mouse and keyboard until a pad is used'
        first_person = 'First-person view at the start'; first_person_note = 'F7 switches while playing'
        mouse_camera = 'Mouse camera 1:1'; mouse_camera_note = 'F6 lets the mouse go; [ and ] change the sensitivity'
        sens = 'Mouse sensitivity'; invert = 'Invert the vertical axis'; invert_note = 'Moving the mouse up looks down'
        triggers = 'DualSense adaptive triggers'; triggers_note = 'Only with a DualSense (PlayStation 5) pad'
        pad_note = 'Close Steam and DS4Windows so they do not take a PlayStation pad.'
        perf = 'Performance panel from the start'; perf_note = 'F9 toggles it while playing'
        metrics = 'Record frame times and memory'; metrics_note = 'Into logs\metrics-<time>.csv'
        all_pipes = 'Make every known pipeline at the start'; all_pipes_note = 'Fewer hitches; a slower start and more memory'
        wait = 'Pipeline wait per frame'; wait_note = 'A new pipeline may show a frame late'
        extra_title = 'Environment variables'; extra = 'OCEAN_BAY_NAME=value; separated by ;  (docs\environment-variables.md)'
        t_logs = 'Logs'; t_logs_note = 'play.log is the last run''s log'
        t_zip = 'Logs for a bug report'; t_zip_note = 'A zip of the logs; your Windows user name is taken out'
        t_export = 'Export the save'; t_export_note = 'A zip of your save, into the Saves folder beside the game'; b_export = 'Export'
        t_import = 'Import a save'; t_import_note = 'A zip from Saves replaces the save at the next start (the one it replaces is zipped first)'; b_import = 'Import...'
        ach_count = '{0} of {1} unlocked'; ach_locked = 'Locked'; ach_unlocked = 'Unlocked'; ach_more = '+{0} not named yet'
        ach_note = 'Recorded on this PC as you play; nothing is sent anywhere.'; help_now = 'Options'
        m_need_game = 'Choose the game folder first (Game page).'; m_save_failed = 'The save command failed:`n`n{0}'
        t_saves = 'Saves and settings'; t_saves_note = 'The game''s saves and settings.ini'
        t_cache = 'Shader cache'; t_cache_note = 'Clear it only after an update that breaks it'
        t_page = 'Project page'; t_page_note = 'Source, issues, documentation'
        t_reset = 'Default options'; t_reset_note = 'Every option back to its default; the game folder and the language stay'
        b_open = 'Open'; b_zip = 'Make zip'; b_clear = 'Clear...'; b_reset = 'Reset...'
        close_on_play = 'Close this window when the game starts'; play = 'PLAY'; play_tip = 'Start the game (Enter)'
        lang_tip = 'Language of this window'; nav_tip = 'Ctrl+{0}  (Ctrl+PgUp / Ctrl+PgDn: the one before / after)'
        on = 'On'; off = 'Off'
        v_series_x = 'Xbox Series X'; v_series_s = 'Xbox Series S'; v_auto = 'Automatic'; v_lang_auto = 'Automatic (Windows'' language)'
        v_xbox = 'Xbox (the game''s own)'; v_prompts_auto = 'Automatic (by the pad in use)'; v_playstation = 'PlayStation'; v_keys = 'Keyboard keys'
        v_borderless = 'Borderless'; v_fullscreen = 'Fullscreen'; v_windowed = 'Windowed'; v_res_default = 'Game default'
        v_fsr_native = 'FSR native (anti-aliasing only)'; v_fsr_quality = 'FSR Quality (67%)'; v_fsr_balanced = 'FSR Balanced (58%)'
        v_fsr_performance = 'FSR Performance (50%)'; v_game_taa = 'The game''s own TAA'
        v_dlss_native = 'DLSS native (DLAA)'; v_dlss_quality = 'DLSS Quality (67%)'; v_dlss_balanced = 'DLSS Balanced (58%)'; v_dlss_performance = 'DLSS Performance (50%)'
        v_dlss_ultra = 'DLSS Ultra Performance (33%)'; v_fsr_ultra = 'FSR Ultra Performance (33%)'
        dlss_missing = 'not there: Get it, or the FSR choices'
        v_newest = 'Newest'; v_sharp_default = 'FSR default'; v_off = 'Off'; v_off_f = 'Off'; v_max = 'strongest'
        v_full = 'Full'; v_1down = '1 level lower'; v_2down = '2 levels lower'; v_default = 'Default'; v_sens_default = 'default'
        v_mnk = 'Mouse and keyboard'; v_pad = 'Gamepad'
        m_no_layer = 'ocean-bay.exe was not found.'; m_no_zip = 'No zip was made (no logs yet?).'
        m_close_game = 'Close the game first.'
        m_clear = 'Delete the shader cache ({0} MB)? The next start compiles every shader again (10 minutes or more).'
        m_folder = 'Choose the folder of your copy of the game (the one with game_scarlett_master.exe).'
        m_agility = 'bin\D3D12 has no D3D12Core.dll: no device can be made. Start anyway?'
        m_running = 'The game is already running. Start another?'; m_failed = 'Could not start: {0}'
        m_reset = 'Put every option back to its default? The game folder and the language are kept.'
    }
    pt = @{
        subtitle = 'Camada de compatibilidade Xbox Series para Windows (Direct3D 12)'
        ready = 'Pronto para jogar'; missing = 'Falta algo: veja Jogo'; missing_tip = 'Clique para ver a lista de Status na página Jogo'
        tab_game = 'Jogo'; tab_display = 'Tela'; tab_quality = 'Qualidade'; tab_controls = 'Controles'; tab_advanced = 'Avançado'; tab_tools = 'Ferramentas'; tab_ach = 'Conquistas'
        tab_menu = 'Menu do jogo'; grp_m_picture = 'Imagem'; grp_m_start = 'Na próxima abertura'; grp_m_untested = 'Não testados'
        menu_page_note = 'Todas as opções do menu F10 que as outras páginas não têm, como o menu as lista. Uma mudança é gravada na hora; no jogo, o F10 ainda as muda.'
        menu_page_none = 'Escolha a pasta do jogo (página Jogo) para ver estas opções.'; m_menu_set = 'Não gravado:`n`n{0}'
        grp_m_presets = 'Predefinições'; preset_low = 'Baixo'; preset_medium = 'Médio'; preset_high = 'Alto'
        preset_tip = 'Sombras, iluminação, reflexos, água, árvores e partículas em {0}, ray tracing {1}, detalhe de texturas (página Qualidade) {2}; também escala de renderização 1/1, desfoque de movimento desligado, gama 30.'
        grp_game = 'Jogo'; grp_status = 'Status'; grp_window = 'Janela e imagem'; grp_frame = 'Quadros e luz'
        grp_aa = 'Antialiasing e upscaling'; grp_memory = 'Memória da placa'; grp_input = 'Entrada'; grp_mouse = 'Mouse'; grp_pad = 'Controle'
        grp_debug = 'Diagnóstico'; grp_pipelines = 'Shaders e pipelines'; grp_extra = 'Mais variáveis'
        grp_files = 'Logs e arquivos'; grp_launcher = 'Este launcher'
        game_folder = 'Pasta do jogo'; browse = 'Procurar...'; browse_desc = 'A pasta com o game_scarlett_master.exe (a sua cópia do jogo)'
        console = 'Console'; console_note = 'Series S: menos memória, ajustes menores'
        game_language = 'Idioma dos menus'; game_language_note = 'Menus e overlay da camada (F10)'
        prompts = 'Ícones dos botões'; prompts_note = 'Os botões que o jogo mostra, escolhidos uma vez ao abrir'
        skip_intro = 'Pular o vídeo de abertura'; skip_intro_note = 'Direto para o menu'
        st_layer = 'Camada (ocean-bay.exe)'; st_agility = 'Direct3D 12 Agility SDK'; st_fsr = 'AMD FidelityFX (FSR), opcional'; st_dlss = 'NVIDIA DLSS, opcional'; st_game = 'Pasta do jogo'; st_cache = 'Cache de shaders'
        found = 'encontrado'; not_found = 'não encontrado'; agility_missing = 'faltando (obrigatório)'; fsr_missing = 'ausente: AA do próprio jogo'
        game_ok = 'game_scarlett_master.exe encontrado'; game_wrong = 'sem game_scarlett_master.exe'; game_none = 'não escolhida'
        game_empty = 'game_scarlett_master.exe tem {0}: cópia incompleta do jogo'; game_cloud = 'game_scarlett_master.exe está na nuvem, não neste PC'
        m_game_empty = 'O game_scarlett_master.exe desta pasta tem {0}: o jogo não foi copiado inteiro (uma cópia ou extração interrompida). Copie a pasta do jogo de novo.'
        reco = 'Configurações recomendadas'; reco_wait = 'Lendo este PC...'; b_reco = 'Ver sugestão'
        reco_note = 'Para {0} ({1} GB), tela de {2}x{3} a {4} Hz e {5} GB de RAM'
        m_reco = 'Para este PC ({0}):`n`n{1}`n`nAplicar? (Um ponto de partida pela memória da placa e pela tela; dá para mudar qualquer coisa depois.)'
        m_reco_same = 'As suas configurações já são as sugeridas para este PC ({0}).'
        m_reco_first = 'O OceanBay pode ajustar as opções para este PC ({0}):`n`n{1}`n`nAplicar agora? (A sugestão fica na página Jogo: Configurações recomendadas.)'
        reco_ram = 'Menos de 16 GB de RAM: feche outros programas enquanto joga.'
        t_update = 'Atualizações'; b_check = 'Procurar agora'; b_update = 'Atualizar para v{0}'
        upd_current = 'Instalada: v{0}. '; upd_latest = 'Esta é a versão mais nova.'; upd_new = 'Saiu a v{0}: Atualizar baixa do GitHub, confere e instala por cima desta pasta (os saves, as configurações, o cache e as DLLs ficam).'
        upd_checking = 'Procurando uma versão mais nova...'; upd_failed = 'Não foi possível acessar o GitHub ({0}).'; upd_dev = 'As atualizações se instalam numa pasta de release (do zip); esta roda a partir do código-fonte.'
        upd_banner = 'Saiu a v{0}: Ferramentas > Atualizações'
        home_upd = 'Nova versão disponível: v{0}'; home_upd_note = 'Atualizar baixa do GitHub, confere e instala por cima desta pasta; os saves, as configurações e o cache ficam'
        m_update = 'Atualizar o OceanBay da v{0} para a v{1}?`n`nO zip (uns {2} MB) vem das Releases deste projeto no GitHub e é conferido pelo SHA-256 publicado antes de qualquer arquivo ser trocado. Os seus saves, configurações, cache de shaders e as DLLs do DirectX/FSR ficam.'
        m_update_done = 'O OceanBay agora está na v{0}. O launcher vai abrir de novo.'; m_update_bad = 'A atualização não foi instalada: {0}'
        m_nv_heap = 'A sua placa NVIDIA guarda os shaders compilados num espaço de 512 MB por padrão, pequeno demais para este jogo: ele pode fechar com "Device Lost" (0x887A0005) depois de um tempo.`n`nO OceanBay vai aumentar esse espaço no driver da NVIDIA, só para o ocean-bay.exe (um perfil do driver chamado "OceanBay (shader heap)"). O Windows pede permissão de administrador uma vez.`n`nAjustar agora?'
        m_nv_heap_failed = 'O ajuste da NVIDIA não foi feito ({0}). O jogo abre mesmo assim; dá para ajustar depois num PowerShell de administrador, na pasta bin: .\ocean-bay.exe nvprofile'
        m_memory = 'O Windows pode dar aos programas no máximo uns {0:N0} GB de memória neste PC ({1:N0} GB de RAM e o arquivo de paginação{2}). O jogo usa até uns 30 GB, e o Windows e os outros programas precisam da parte deles: quando acaba, o jogo fecha (muitas vezes com "Failed to allocate").`n`nComo resolver: {3}, depois reinicie o Windows.`n`nJogar mesmo assim?'
        m_memory_fixed = 'Iniciar, digite "Exibir configurações avançadas do sistema", Desempenho: Configurações, Avançado, Memória virtual: Alterar; defina um arquivo de paginação com máximo de pelo menos {0:N0} MB (ou marque "Gerenciar automaticamente")'
        m_memory_disk = 'libere pelo menos {0:N0} GB em {1}, onde o Windows aumenta o arquivo de paginação, ou mude o arquivo de paginação para um disco com mais espaço (Iniciar, digite "Exibir configurações avançadas do sistema", Desempenho: Configurações, Avançado, Memória virtual: Alterar)'
        m_memory_now = ', que pode crescer até {0:N0} GB'
        m_game_cloud = 'O game_scarlett_master.exe desta pasta é um arquivo da nuvem (OneDrive ou parecido) que não está neste PC. Clique com o botão direito na pasta do jogo > Sempre manter neste dispositivo, ou copie-a para uma pasta fora da nuvem.'
        cache_mb = '{0} MB (as próximas aberturas são rápidas)'; cache_empty = 'vazio (a primeira abertura compila)'; get_it = 'Baixar'; get_it_tip = 'Baixa da fonte oficial (Microsoft, AMD) e confere a assinatura'
        window = 'Modo de janela'; window_note = 'Alt+Enter alterna durante o jogo'
        resolution = 'Resolução de render'; resolution_note = 'Padrão: a do próprio jogo'
        screen = 'Imagem no tamanho da tela'; screen_note = 'Mais nítida abaixo de 4K'
        rate = 'Limite de FPS'; rate_note = 'Os passos do próprio console'
        hdr = 'Saída HDR10'; hdr_note = 'Rec.2100 PQ; precisa do HDR ligado no Windows. Desligado: SDR, gama 2,4'
        exposure = 'Exposição (EV)'; exposure_note = 'Imagem mais clara ou mais escura; clique duplo: volta a 0'
        live_note = 'Estes vão para os ajustes do jogo: no jogo, o F10 ainda os muda; o F9 mostra o painel de desempenho.'
        presets = 'Predefinições'; pre_best = 'Melhor imagem'; pre_balanced = 'Equilibrado'; pre_fps = 'Mais FPS'
        pre_tip = 'Usa {0}, o FSR mais novo e a nitidez padrão do FSR. A frame generation fica como está.'
        upscaler = 'Antialiasing / upscaler'; upscaler_note = 'Nativo: só antialiasing. %: o tamanho do render por lado'
        fsr_version = 'Versão do FSR'; fsr_version_note = 'Mais nova: FSR 4 onde a placa tem'
        sharpening = 'Nitidez'; sharpening_note = 'A do próprio FSR'
        framegen = 'Frame generation'; framegen_note = 'Mais fluido, um pouco mais de atraso. MVFG: o da camada, qualquer placa'
        texture = 'Detalhe de textura'; texture_note = 'Menor: para placas de 8-10 GB'
        budget = 'Orçamento de streaming'; budget_note = 'Menor: para placas pequenas'
        no_fsr = 'Sem as DLLs do FSR em bin\fsr: usa o antialiasing do próprio jogo (veja Jogo).'
        upscaling_note = 'O upscaling renderiza abaixo da saída: mais rápido, um pouco mais suave.'
        input = 'Entrada'; input_note = 'Automático: mouse e teclado até um controle ser usado'
        first_person = 'Primeira pessoa ao abrir'; first_person_note = 'F7 alterna durante o jogo'
        mouse_camera = 'Câmera 1:1 com o mouse'; mouse_camera_note = 'F6 solta o mouse; [ e ] mudam a sensibilidade'
        sens = 'Sensibilidade do mouse'; invert = 'Inverter o eixo vertical'; invert_note = 'Mover o mouse para cima olha para baixo'
        triggers = 'Gatilhos adaptativos do DualSense'; triggers_note = 'Só com um controle DualSense (PlayStation 5)'
        pad_note = 'Feche o Steam e o DS4Windows para não pegarem o controle de PlayStation.'
        perf = 'Painel de desempenho desde o início'; perf_note = 'F9 alterna durante o jogo'
        metrics = 'Gravar tempos de frame e memória'; metrics_note = 'Em logs\metrics-<hora>.csv'
        all_pipes = 'Criar todos os pipelines conhecidos na abertura'; all_pipes_note = 'Menos engasgos; abre mais devagar e usa mais memória'
        wait = 'Espera por pipeline por frame'; wait_note = 'Um pipeline novo pode aparecer um frame depois'
        extra_title = 'Variáveis de ambiente'; extra = 'OCEAN_BAY_NOME=valor; separados por ;  (docs\environment-variables.md)'
        t_logs = 'Logs'; t_logs_note = 'play.log é o log da última sessão'
        t_zip = 'Logs para relatar um bug'; t_zip_note = 'Um zip dos logs; o seu usuário do Windows é removido'
        t_export = 'Exportar o save'; t_export_note = 'Um zip do seu save, na pasta Saves ao lado do jogo'; b_export = 'Exportar'
        t_import = 'Importar um save'; t_import_note = 'Um zip da pasta Saves substitui o save na próxima abertura (o save substituído é zipado antes)'; b_import = 'Importar...'
        ach_count = '{0} de {1} desbloqueadas'; ach_locked = 'Bloqueada'; ach_unlocked = 'Desbloqueada'; ach_more = '+{0} ainda sem nome'
        ach_note = 'Registradas neste PC enquanto você joga; nada é enviado a lugar nenhum.'; help_now = 'Opções'
        m_need_game = 'Escolha a pasta do jogo primeiro (página Jogo).'; m_save_failed = 'O comando do save falhou:`n`n{0}'
        t_saves = 'Saves e ajustes'; t_saves_note = 'Os saves do jogo e o settings.ini'
        t_cache = 'Cache de shaders'; t_cache_note = 'Limpe só depois de uma atualização que o quebre'
        t_page = 'Página do projeto'; t_page_note = 'Código, issues, documentação'
        t_reset = 'Opções padrão'; t_reset_note = 'Todas as opções voltam ao padrão; a pasta do jogo e o idioma ficam'
        b_open = 'Abrir'; b_zip = 'Gerar zip'; b_clear = 'Limpar...'; b_reset = 'Restaurar...'
        close_on_play = 'Fechar esta janela quando o jogo abrir'; play = 'JOGAR'; play_tip = 'Abrir o jogo (Enter)'
        lang_tip = 'Idioma desta janela'; nav_tip = 'Ctrl+{0}  (Ctrl+PgUp / Ctrl+PgDn: a anterior / a seguinte)'
        on = 'Ligado'; off = 'Desligado'
        v_series_x = 'Xbox Series X'; v_series_s = 'Xbox Series S'; v_auto = 'Automático'; v_lang_auto = 'Automático (idioma do Windows)'
        v_xbox = 'Xbox (os do próprio jogo)'; v_prompts_auto = 'Automático (pelo controle em uso)'; v_playstation = 'PlayStation'; v_keys = 'Teclas do teclado'
        v_borderless = 'Sem bordas'; v_fullscreen = 'Tela cheia'; v_windowed = 'Em janela'; v_res_default = 'Padrão do jogo'
        v_fsr_native = 'FSR nativo (só antialiasing)'; v_fsr_quality = 'FSR Qualidade (67%)'; v_fsr_balanced = 'FSR Equilibrado (58%)'
        v_fsr_performance = 'FSR Desempenho (50%)'; v_game_taa = 'TAA do próprio jogo'
        v_dlss_native = 'DLSS nativo (DLAA)'; v_dlss_quality = 'DLSS Qualidade (67%)'; v_dlss_balanced = 'DLSS Equilibrado (58%)'; v_dlss_performance = 'DLSS Desempenho (50%)'
        v_dlss_ultra = 'DLSS Ultra Desempenho (33%)'; v_fsr_ultra = 'FSR Ultra Desempenho (33%)'
        dlss_missing = 'ausente: Baixar, ou as opções de FSR'
        v_newest = 'Mais nova'; v_sharp_default = 'Padrão do FSR'; v_off = 'Desligado'; v_off_f = 'Desligada'; v_max = 'máxima'
        v_full = 'Completo'; v_1down = '1 nível abaixo'; v_2down = '2 níveis abaixo'; v_default = 'Padrão'; v_sens_default = 'padrão'
        v_mnk = 'Mouse e teclado'; v_pad = 'Controle'
        m_no_layer = 'O ocean-bay.exe não foi encontrado.'; m_no_zip = 'Nenhum zip foi gerado (ainda não há logs?).'
        m_close_game = 'Feche o jogo primeiro.'
        m_clear = 'Apagar o cache de shaders ({0} MB)? A próxima abertura compila todos os shaders de novo (10 minutos ou mais).'
        m_folder = 'Escolha a pasta da sua cópia do jogo (a que tem o game_scarlett_master.exe).'
        m_agility = 'bin\D3D12 não tem o D3D12Core.dll: nenhum dispositivo pode ser criado. Abrir mesmo assim?'
        m_running = 'O jogo já está aberto. Abrir outro?'; m_failed = 'Não foi possível abrir: {0}'
        m_reset = 'Voltar todas as opções ao padrão? A pasta do jogo e o idioma são mantidos.'
    }
}

# --- where the layer is -----------------------------------------------------------------
function Find-Layer {
    $packaged = Join-Path $root 'bin\ocean-bay.exe'
    if (Test-Path -LiteralPath $packaged) {
        return @{ Exe = $packaged; Bin = (Join-Path $root 'bin'); Replace = $null; Home = $root }
    }
    $repo = Split-Path -Parent $root
    $built = Join-Path $repo 'target\release\ocean-bay.exe'
    if (Test-Path -LiteralPath $built) {
        return @{
            Exe = $built
            Bin = (Join-Path $repo 'target\release')
            Replace = (Join-Path $repo 'target\shader-replace')
            # (Not in the repository: the layer refuses to keep game-derived data inside its
            # source tree. This is the folder it uses by itself.)
            Home = (Join-Path $env:LOCALAPPDATA 'ocean-bay')
        }
    }
    return $null
}

# --- settings -----------------------------------------------------------------------------
$defaults = [ordered]@{
    ui_language = ''
    game_dir = ''
    console = 'series-x'
    language = 'auto'
    skip_intro = 'on'
    window_mode = 'borderless'
    resolution = 'default'
    frame_rate = '30'
    hdr = 'off'
    exposure = '0'
    upscaler = 'game taa'
    fsr_version = 'newest'
    sharpening = 'default'
    frame_generation = 'off'
    texture_detail = 'full'
    stream_budget = 'default'
    input = 'auto'
    mouse_sens = '1.0'
    invert_y = 'off'
    prompts = 'xbox'
    ds_triggers = 'off'
    first_person = 'off'
    perf_panel = 'off'
    metrics = 'off'
    pipeline_wait = 'off'
    extra = ''
    close_on_play = 'on'
    last_tab = 'game'
    # The NVIDIA shader heap (Set-NvShaderHeap): ask, done, or declined (not asked again).
    nv_heap = 'ask'
    # Look for a newer release when the launcher opens (Tools > Updates).
    update_check = 'off'
}
function Read-Settings {
    $s = [ordered]@{}
    foreach ($k in $defaults.Keys) { $s[$k] = $defaults[$k] }
    if (Test-Path -LiteralPath $ini) {
        foreach ($line in Get-Content -LiteralPath $ini -Encoding UTF8) {
            if ($line -match '^\s*([a-z_]+)\s*=\s*(.*?)\s*$' -and $s.Contains($Matches[1])) {
                $s[$Matches[1]] = $Matches[2]
            }
        }
    }
    return $s
}
function Write-Settings($s) {
    $lines = @('; OceanBay launcher settings (written by launcher.ps1)')
    foreach ($k in $s.Keys) { $lines += "$k = $($s[$k])" }
    [IO.File]::WriteAllLines($ini, $lines, [Text.UTF8Encoding]::new($false))
}

# The game's executable in $dir: 'ok', 'missing', 'cloud' (a cloud placeholder not on this PC) or
# 'empty' (under 1 MB: the real one is over 100 MB; a copy or an extraction cut short leaves 0 bytes,
# and ocean-bay.exe then stops at once). With the size, for the message.
function Get-GameExe([string]$dir) {
    # A path Windows refuses (a typed < > | " or a control character) is not a game folder, not an error.
    try {
        if (-not $dir) { return @{ State = 'missing'; Bytes = 0 } }
        $exe = Join-Path $dir 'game_scarlett_master.exe'
        if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { return @{ State = 'missing'; Bytes = 0 } }
        $f = Get-Item -LiteralPath $exe -Force
        # FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.
        if (([int64]$f.Attributes -band (0x1000 -bor 0x40000 -bor 0x400000)) -ne 0) { return @{ State = 'cloud'; Bytes = $f.Length } }
        if ($f.Length -lt 1MB) { return @{ State = 'empty'; Bytes = $f.Length } }
        return @{ State = 'ok'; Bytes = $f.Length }
    } catch { return @{ State = 'missing'; Bytes = 0 } }
}
# The most memory Windows can commit for programs on this PC, against what a run needs: $null when
# there is room, else the warning's text. RAM plus page files: a file of a fixed size counts at its
# maximum; one whose size Windows manages grows only as far as the drive's free space and Windows' own
# cap for it (three times the RAM, at least 4 GB, at most an eighth of the drive) let it. A PC whose
# page file cannot grow stops the game when the world loads. (The idea, from Ocean Drive's launcher,
# GPL-3.0-or-later; written here anew.) The game committed up to 29.4 GB in our runs; 40 GB leaves
# Windows and other programs their share.
function Get-MemoryWarning {
    $needGb = 40
    try {
        $ramGb = (Get-CimInstance Win32_ComputerSystem -ErrorAction Stop).TotalPhysicalMemory / 1GB
        $files = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management' -ErrorAction Stop).PagingFiles
    } catch { return $null }
    $fixedGb = 0.0; $managed = @()
    foreach ($f in @($files)) {
        $p = "$f".Trim() -split '\s+'
        if (-not $p[0]) { continue }
        $min = 0; $max = 0
        $isManaged = $p[0].StartsWith('?') -or $p.Count -lt 3 -or (([int64]::TryParse($p[1], [ref]$min)) -and ([int64]::TryParse($p[2], [ref]$max)) -and $min -eq 0 -and $max -eq 0)
        if ($isManaged) {
            $drive = if ($p[0].StartsWith('?')) { $env:SystemDrive } else { $p[0].Substring(0, 2) }
            if ($managed -notcontains $drive.ToUpper()) { $managed += $drive.ToUpper() }
        } else {
            $fixedGb += $max / 1024
        }
    }
    if ($managed.Count -gt 0) {
        # Mixed with fixed files, or a drive that cannot be read: not judged.
        if ($fixedGb -gt 0) { return $null }
        try { $nowGb = [Math]::Max(0, ((Get-CimInstance Win32_OperatingSystem -ErrorAction Stop).SizeStoredInPagingFiles * 1KB) / 1GB) } catch { return $null }
        $free = 0.0; $cap = 0.0
        foreach ($d in $managed) {
            try { $di = [IO.DriveInfo]::new($d) } catch { return $null }
            $free += $di.AvailableFreeSpace / 1GB
            $cap += [Math]::Min([Math]::Max(3 * $ramGb, 4), $di.TotalSize / 1GB / 8)
        }
        $reach = $ramGb + [Math]::Min($nowGb + $free, $cap)
        if ($reach -ge $needGb) { return $null }
        $byDisk = ($nowGb + $free -lt $cap) -and ($ramGb + $cap -ge $needGb)
        $fix = if ($byDisk) { $T.m_memory_disk -f [Math]::Ceiling($needGb - $reach), ($managed -join ', ') } else { $T.m_memory_fixed -f ([Math]::Ceiling($needGb - $ramGb) * 1024) }
        return $T.m_memory -f $reach, $ramGb, ($T.m_memory_now -f [Math]::Min($nowGb + $free, $cap)), $fix
    }
    $reach = $ramGb + $fixedGb
    if ($reach -ge $needGb) { return $null }
    return $T.m_memory -f $reach, $ramGb, ($T.m_memory_now -f $fixedGb), ($T.m_memory_fixed -f ([Math]::Ceiling($needGb - $ramGb) * 1024))
}
# The NVIDIA driver's shader heap for ocean-bay.exe: the driver's default is too small for the game
# (Device Lost, 0x887A0005). `ocean-bay.exe nvprofile` sets it in a driver profile: exit code 0 set,
# 1 failed, 2 needs administrator rights, 3 nothing to do (no NVIDIA card, or set already). On 2,
# once: says why, then runs it as administrator (Windows' own prompt). Nothing once done or
# declined (launcher.ini nv_heap). The game starts whatever the answer.
function Set-NvShaderHeap($layer) {
    if ($settings.nv_heap -ne 'ask' -or -not $layer) { return }
    try { $p = Start-Process -FilePath $layer.Exe -ArgumentList 'nvprofile' -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop } catch { return }
    if ($p.ExitCode -eq 0 -or $p.ExitCode -eq 3) { $settings.nv_heap = 'done'; return }
    if ($p.ExitCode -ne 2) { return }
    if ([Windows.Forms.MessageBox]::Show($T.m_nv_heap.Replace('`n', "`n"), 'OceanBay', 'YesNo', 'Information') -ne 'Yes') {
        $settings.nv_heap = 'declined'
        return
    }
    try {
        $p = Start-Process -FilePath $layer.Exe -ArgumentList 'nvprofile' -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop
        if ($p.ExitCode -eq 0 -or $p.ExitCode -eq 3) { $settings.nv_heap = 'done' } else { throw "exit code $($p.ExitCode)" }
    } catch {
        # Windows' prompt refused, or the driver did not save.
        $settings.nv_heap = 'declined'
        [void][Windows.Forms.MessageBox]::Show(($T.m_nv_heap_failed -f $_.Exception.Message), 'OceanBay', 'OK', 'Warning')
    }
}
# This PC, as a suggestion reads it: the graphics card the layer runs on (`ocean-bay.exe adapter`, its
# own choice: the high-performance card on a PC with an integrated one too, whose shared memory
# the registry may count larger), else the card with the most memory of its own by the registry
# (qwMemorySize, which counts past 4 GB; the WMI size where it is missing); the primary screen's
# size in pixels and the card's refresh rate; the RAM. Nothing vendor-specific.
function Get-Hardware {
    $hw = @{ Gpu = '?'; VramGb = 0.0; ScreenW = 1920; ScreenH = 1080; Hz = 60; RamGb = 0.0 }
    if ($layer) {
        try {
            $said = & $layer.Exe 'adapter' 2>$null | Select-Object -Last 1
            if ($LASTEXITCODE -eq 0 -and "$said" -match '^(.+)\t(\d+)\t') {
                $hw.Gpu = $Matches[1].Trim(); $hw.VramGb = [double]$Matches[2] / 1024
            }
        } catch { }
    }
    if ($hw.VramGb -eq 0) { try {
        $best = 0
        # (Each adapter's key alone: the class also holds keys a user may not read, Properties.)
        foreach ($k in Get-ChildItem 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}' -ErrorAction SilentlyContinue) {
            if ($k.PSChildName -notmatch '^\d{4}$') { continue }
            $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
            $bytes = [int64]($p.'HardwareInformation.qwMemorySize' -as [int64])
            if ($bytes -gt $best) { $best = $bytes; $hw.Gpu = [string]$p.DriverDesc }
        }
        if ($best -gt 0) { $hw.VramGb = $best / 1GB }
    } catch { } }
    try {
        $vc = @(Get-CimInstance Win32_VideoController -ErrorAction Stop)
        if ($hw.VramGb -eq 0) {
            $big = $vc | Sort-Object { [int64]$_.AdapterRAM } -Descending | Select-Object -First 1
            if ($big) { $hw.Gpu = $big.Name; $hw.VramGb = [int64]$big.AdapterRAM / 1GB }
        }
        $mine = $vc | Where-Object { $_.Name -eq $hw.Gpu -and $_.CurrentRefreshRate } | Select-Object -First 1
        if (-not $mine) { $mine = $vc | Where-Object { $_.CurrentRefreshRate } | Sort-Object CurrentRefreshRate -Descending | Select-Object -First 1 }
        if ($mine) { $hw.Hz = [int]$mine.CurrentRefreshRate }
        $hw.RamGb = (Get-CimInstance Win32_ComputerSystem -ErrorAction Stop).TotalPhysicalMemory / 1GB
    } catch { }
    $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds
    if ($b.Width -gt 0) { $hw.ScreenW = $b.Width; $hw.ScreenH = $b.Height }
    return $hw
}

# The suggestion for $hw, by our own rules: the largest output that fits the screen; the FSR mode
# by the card's memory and that output (a 16 GB card held about 10 GB at 1440p native in our runs);
# the frame-rate cap the screen can show; streamed textures one level down on cards of 8 GB or less
# (an RX 6600 of 8 GB, a budget of 7.2 GB, stood at 99% of it before a GPU hang; issue #3).
function Get-Recommendation($hw) {
    $r = [ordered]@{}
    $screen = '{0}x{1}' -f $hw.ScreenW, $hw.ScreenH
    $sizes = @('3840x2160', '2560x1440', '1920x1080', '1664x936', '1600x900', '1280x720',
        '5120x2160', '3840x1600', '3440x1440', '2560x1080', '5120x1440', '3840x1080')
    $res = $null
    if ($sizes -contains $screen) { $res = $screen }
    else {
        $aspect = $hw.ScreenW / [double]$hw.ScreenH
        $fit = $sizes | ForEach-Object { $w, $h = $_ -split 'x' | ForEach-Object { [int]$_ }; [pscustomobject]@{ S = $_; W = $w; H = $h } } |
            Where-Object { $_.W -le $hw.ScreenW -and $_.H -le $hw.ScreenH }
        $same = $fit | Where-Object { [math]::Abs($_.W / [double]$_.H - $aspect) -lt 0.05 } | Sort-Object { $_.W * $_.H } -Descending | Select-Object -First 1
        $wide = $fit | Where-Object { [math]::Abs($_.W / [double]$_.H - 16 / 9.0) -lt 0.05 } | Sort-Object { $_.W * $_.H } -Descending | Select-Object -First 1
        if ($same) { $res = $same.S } elseif ($wide) { $res = $wide.S } else { $res = '1280x720' }
    }
    $r.resolution = $res
    $h = [int](($res -split 'x')[1])
    $v = $hw.VramGb
    $r.upscaler = if ($v -ge 15) { if ($h -le 1440) { 'fsr native' } else { 'fsr quality' } }
        elseif ($v -ge 11) { if ($h -le 1080) { 'fsr native' } elseif ($h -le 1440) { 'fsr quality' } else { 'fsr balanced' } }
        elseif ($v -ge 7) { if ($h -le 1080) { 'fsr quality' } elseif ($h -le 1440) { 'fsr balanced' } else { 'fsr performance' } }
        else { 'fsr performance' }
    if ($hw.Gpu -match 'NVIDIA' -and $hw.Gpu -match 'RTX') { $r.upscaler = $r.upscaler -replace '^fsr ', 'dlss ' }
    $r.frame_rate = if ($hw.Hz -ge 59) { '60' } elseif ($hw.Hz -ge 40) { '40' } else { '30' }
    $r.texture_detail = if ($v -gt 0 -and $v -lt 9) { '1 level down' } else { 'full' }
    return $r
}

# Shows the suggestion against the choices now and applies it if the player says so; $first: the
# folder's first open (asked once, and only when something would change).
function Show-Recommendation([bool]$first = $false) {
    $hw = Get-Hardware
    $r = Get-Recommendation $hw
    $pickers = [ordered]@{ resolution = @($cRes, $T.resolution); upscaler = @($cUp, $T.upscaler); frame_rate = @($cRate, $T.rate); texture_detail = @($cTex, $T.texture) }
    $lines = @(); $changes = @{}
    foreach ($k in $r.Keys) {
        $picker, $name = $pickers[$k]
        $now = Get-Pick $picker
        if ($now -ne $r[$k]) {
            $label = $r[$k]
            for ($i = 0; $i -lt $picker.Tag.Values.Count; $i++) { if ($picker.Tag.Values[$i] -eq $r[$k]) { $label = $picker.Tag.Labels[$i] } }
            $lines += ('{0}: {1}  ->  {2}' -f $name, $picker.Text, $label)
            $changes[$k] = $r[$k]
        }
    }
    if ($hw.RamGb -gt 0 -and $hw.RamGb -lt 15.5) { $lines += $T.reco_ram }
    $pc = '{0}, {1:N0} GB' -f $hw.Gpu, $hw.VramGb
    if ($changes.Count -eq 0) {
        if (-not $first) { [void][Windows.Forms.MessageBox]::Show(($T.m_reco_same -f $pc), 'OceanBay', 'OK', 'Information') }
        return
    }
    $text = if ($first) { $T.m_reco_first } else { $T.m_reco }
    if ([Windows.Forms.MessageBox]::Show(($text -f $pc, ($lines -join "`n")).Replace('`n', "`n"), 'OceanBay', 'YesNo', 'Question') -ne 'Yes') { return }
    foreach ($k in $changes.Keys) { Set-Pick $pickers[$k][0] $changes[$k] }
    Update-Quality
}
# A release tag as a version: 'v1.2.3' or '1.2.3'; $null for any other (the date tags before 1.1.0).
function ConvertTo-ReleaseVersion([string]$tag) {
    if ($tag -match '^v?(\d{1,3})\.(\d{1,3})\.(\d{1,4})$') { return [version]("{0}.{1}.{2}" -f $Matches[1], $Matches[2], $Matches[3]) }
    return $null
}
# The latest release's tag, zip and checksum assets, or $null with $script:updateError said.
function Read-LatestRelease([string]$json) {
    $r = $json | ConvertFrom-Json
    $v = ConvertTo-ReleaseVersion $r.tag_name
    if (-not $v) { return $null }
    $zip = $r.assets | Where-Object { $_.name -like 'OceanBay-*.zip' } | Select-Object -First 1
    $sum = $r.assets | Where-Object { $_.name -like 'OceanBay-*.zip.sha256' } | Select-Object -First 1
    if (-not $zip -or -not $sum) { return $null }
    return @{ Version = $v; Tag = $r.tag_name; Zip = $zip.browser_download_url; Bytes = [int64]$zip.size; Sum = $sum.browser_download_url; Name = $zip.name }
}
function New-WebClient {
    [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
    $w = New-Object Net.WebClient
    $w.Headers['User-Agent'] = 'OceanBay-launcher'
    return $w
}
# Downloads, checks and installs $release over this folder; $null when done, else why not.
function Install-Update($release) {
    if (Get-Process ocean-bay -ErrorAction SilentlyContinue) { return $T.m_close_game }
    $work = Join-Path $env:TEMP ('ocean-bay-update-' + $release.Version)
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $work | Out-Null
    try {
        $w = New-WebClient
        $zip = Join-Path $work $release.Name
        $w.DownloadFile($release.Zip, $zip)
        $want = ($w.DownloadString($release.Sum).Trim() -split '\s+')[0].ToUpperInvariant()
        $got = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToUpperInvariant()
        if ($want -notmatch '^[0-9A-F]{64}$' -or $got -ne $want) { return "SHA-256 $got, expected $want" }
        $x = Join-Path $work 'x'
        Expand-Archive -LiteralPath $zip -DestinationPath $x -Force
        $newVersion = Join-Path $x 'VERSION'
        if (-not (Test-Path -LiteralPath (Join-Path $x 'bin\ocean-bay.exe')) -or -not (Test-Path -LiteralPath $newVersion)) { return 'the zip is not a OceanBay release folder' }
        if ((Get-Content -LiteralPath $newVersion -TotalCount 1).Trim() -ne $release.Version.ToString()) { return 'the zip''s VERSION is not the release''s' }
        # The replacement shaders as the release has them (a shader dropped there must go);
        # the rest copied over, adding and replacing only: data, cache, logs, launcher.ini and
        # the downloaded DLLs are not in the zip and stay.
        $null = & robocopy (Join-Path $x 'bin\shader-replace') (Join-Path $root 'bin\shader-replace') /MIR /NFL /NDL /NJH /NJS /NP
        if ($LASTEXITCODE -ge 8) { return "robocopy $LASTEXITCODE (shader-replace)" }
        $null = & robocopy $x $root /E /XD (Join-Path $x 'bin\shader-replace') /NFL /NDL /NJH /NJS /NP
        if ($LASTEXITCODE -ge 8) { return "robocopy $LASTEXITCODE" }
        return $null
    } catch {
        return $_.Exception.Message
    } finally {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
}
function Format-Bytes([int64]$n) {
    if ($n -lt 1KB) { return "$n bytes" }
    return ('{0:N0} KB' -f ($n / 1KB))
}
function Test-GameDir([string]$dir) {
    return (Get-GameExe $dir).State -eq 'ok'
}
# NVIDIA DLSS's model, from install-deps (bin\dlss, which ocean-bay.exe looks in by itself).
function Test-Dlss($layer) {
    return $layer -and (Test-Path -LiteralPath (Join-Path $layer.Bin 'dlss\nvngx_dlss.dll'))
}
function Test-Fsr($layer) {
    return $layer -and (Test-Path -LiteralPath (Join-Path $layer.Bin 'fsr\amd_fidelityfx_loader_dx12.dll'))
}
function Test-Agility($layer) {
    return $layer -and (Test-Path -LiteralPath (Join-Path $layer.Bin 'D3D12\D3D12Core.dll'))
}
function Get-FolderMb([string]$dir) {
    if (-not (Test-Path -LiteralPath $dir)) { return 0 }
    $sum = (Get-ChildItem -LiteralPath $dir -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    if (-not $sum) { return 0 }
    return [math]::Round($sum / 1MB)
}

# --- what a choice sets -----------------------------------------------------------------------
# A choice the F10 menu also offers is written into the title's own files
# (settings.ini and menu_style.ini under data\<title id>), so the menu can
# still change it while playing; a variable would lock it there. The rest
# are variables.
function Get-TitleId([string]$gameDir) {
    $config = Join-Path $gameDir 'MicrosoftGame.config'
    if (-not (Test-Path -LiteralPath $config)) { return $null }
    $m = [regex]::Match((Get-Content -LiteralPath $config -Raw), '<TitleId>\s*([0-9A-Fa-f]{8})\s*</TitleId>')
    if ($m.Success) { return $m.Groups[1].Value.ToUpperInvariant() }
    return $null
}

function Get-MenuChoices($s, $layer) {
    $file = [ordered]@{}
    $menu = [ordered]@{}
    if ($s.language -eq 'auto') { $file.language = 'default' } else { $file.language = $s.language }
    $file.resolution = $s.resolution
    $file.frame_rate = $s.frame_rate
    # The upscaler's choice is '<upscaler> <mode>' (dlss, dlss-rr or fsr), frame generation's
    # '<generator> <count>x'. A DLSS choice with no DLSS here (the DLL not fetched, or another card now):
    # the same mode by FSR.
    $up = $s.upscaler
    if ($up -match '^dlss(-rr)? (.+)$' -and -not (Test-Dlss $layer)) { $up = 'fsr ' + $Matches[2] }
    if ($up -match '^(dlss|dlss-rr|fsr) (native|quality|balanced|performance|ultra performance)$' -and ($Matches[1] -ne 'fsr' -or (Test-Fsr $layer))) {
        $file.upscaler = $Matches[1]
        $file.upscaler_mode = $Matches[2]
        $file.upscaler_sharpening = $s.sharpening
        if ($s.frame_generation -match '^(dlss|fsr|mvfg|skodar) ([2-6]x)$') { $file.frame_generator = $Matches[1]; $file.frame_generation = $Matches[2] }
        else { $file.frame_generation = 'off' }
    } else {
        $file.upscaler = 'off'
        $file.frame_generation = 'off'
    }
    # The menu's exposure steps; the slider's value goes to the nearest.
    $steps = @(-2.0, -1.5, -1.0, -0.75, -0.5, -0.25, 0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0)
    $ev = [double]::Parse($s.exposure, [Globalization.CultureInfo]::InvariantCulture)
    $near = $steps | Sort-Object { [math]::Abs($_ - $ev) } | Select-Object -First 1
    if ($near -eq 0) { $file.exposure = 'default' } else { $file.exposure = $near.ToString('+0.0#;-0.0#', [Globalization.CultureInfo]::InvariantCulture) }
    $file.texture_detail = $s.texture_detail
    $file.first_person = $s.first_person

    # (This layer's window is borderless over its monitor, or a window: settings.ini's fullscreen.)
    if ($s.window_mode -eq 'windowed') { $file.fullscreen = 'off' } else { $file.fullscreen = 'on' }
    $menu.prompts = $s.prompts
    $menu.controls = $s.input
    if ($s.ds_triggers -eq 'on') { $menu.ds_triggers = '1' } else { $menu.ds_triggers = '0' }
    if ($s.perf_panel -eq 'on') { $menu.perf_overlay = '1' } else { $menu.perf_overlay = '0' }
    return @{ File = $file; Menu = $menu }
}

# Sets key = value lines in an ini file, keeping every other line.
function Set-IniValues([string]$path, $values) {
    $lines = New-Object Collections.Generic.List[string]
    if (Test-Path -LiteralPath $path) { foreach ($l in [IO.File]::ReadAllLines($path)) { $lines.Add($l) } }
    foreach ($k in $values.Keys) {
        $line = '{0} = {1}' -f $k, $values[$k]
        $at = -1
        for ($i = 0; $i -lt $lines.Count; $i++) { if ($lines[$i] -match ('^\s*' + [regex]::Escape($k) + '\s*=')) { $at = $i } }
        if ($at -ge 0) { $lines[$at] = $line } else { $lines.Add($line) }
    }
    New-Item -ItemType Directory -Force (Split-Path -Parent $path) | Out-Null
    [IO.File]::WriteAllLines($path, $lines, [Text.UTF8Encoding]::new($false))
}

function Get-Environment($s, $layer, [bool]$filesWritten) {
    $e = [ordered]@{}
    $e.OCEAN_BAY_GAME_DIR = $s.game_dir
    $e.OCEAN_BAY_DATA_DIR = Join-Path $layer.Home 'data'
    $e.OCEAN_BAY_CACHE_DIR = Join-Path $layer.Home 'cache'
    if ($layer.Replace) { $e.OCEAN_BAY_SHADER_REPLACE = $layer.Replace }
    if ($s.hdr -eq 'on') { $e.OCEAN_BAY_HDR = '1' }
    if (Test-Dlss $layer) { $e.OCEAN_BAY_DLSS_PATH = Join-Path $layer.Bin 'dlss' }
    if (Test-Fsr $layer) {
        $e.OCEAN_BAY_FSR_PATH = Join-Path $layer.Bin 'fsr'
        if ($s.fsr_version -eq '3.1') { $e.OCEAN_BAY_FSR_VERSION = '3' }
    }
    # No upscaler: the variable, which leaves the title rendering at the output size with its own
    # anti-aliasing (the menu's "off" is the title's own upscaler, at two thirds of the output).
    if ((Get-MenuChoices $s $layer).File.upscaler -eq 'off') { $e.OCEAN_BAY_UPSCALER = 'off' }
    if (-not $filesWritten) {
        # No title id (no MicrosoftGame.config): the menu's choices as variables.
        $c = Get-MenuChoices $s $layer
        $names = @{ language = 'OCEAN_BAY_LANGUAGE'; resolution = 'OCEAN_BAY_RESOLUTION'; upscaler = 'OCEAN_BAY_UPSCALER'; frame_rate = 'OCEAN_BAY_FRAME_RATE'; fullscreen = 'OCEAN_BAY_FULLSCREEN'
            upscaler_sharpening = 'OCEAN_BAY_SHARPENING'; exposure = 'OCEAN_BAY_EXPOSURE'; frame_generation = 'OCEAN_BAY_FRAME_GENERATION'
            frame_generator = 'OCEAN_BAY_FRAME_GENERATOR'; texture_detail = 'OCEAN_BAY_TEXTURE_DETAIL'; first_person = 'OCEAN_BAY_FIRST_PERSON'
            prompts = 'OCEAN_BAY_PROMPTS'; controls = 'OCEAN_BAY_CONTROLS'
            ds_triggers = 'OCEAN_BAY_DS_TRIGGERS'; perf_overlay = 'OCEAN_BAY_PERF_OVERLAY' }
        $scales = @{ native = '1'; quality = '0.667'; balanced = '0.58'; performance = '0.5'; 'ultra performance' = '0.333' }
        foreach ($pair in @($c.File.GetEnumerator()) + @($c.Menu.GetEnumerator())) {
            if ($pair.Key -eq 'upscaler_mode') { $e.OCEAN_BAY_UPSCALER_SCALE = $scales[$pair.Value]; continue }
            if ($pair.Value -ne 'default' -and $names.ContainsKey($pair.Key)) { $e[$names[$pair.Key]] = $pair.Value }
        }
    }

    if ($s.mouse_sens -ne '1.0') { $e.OCEAN_BAY_MOUSE_SENS = $s.mouse_sens }
    if ($s.invert_y -eq 'on') { $e.OCEAN_BAY_MOUSE_INVERT_Y = '1' }

    if ($s.metrics -eq 'on') {
        $e.OCEAN_BAY_FRAME_CSV = Join-Path $layer.Home ('logs\frames-{0}.csv' -f (Get-Date -Format 'yyyyMMdd-HHmmss'))
    }
    if ($s.pipeline_wait -ne 'off') { $e.OCEAN_BAY_PIPELINE_WAIT_MS = $s.pipeline_wait }
    foreach ($pair in ($s.extra -split ';')) {
        if ($pair -match '^\s*(OCEAN_BAY_[A-Z0-9_]+)\s*=\s*(.*?)\s*$') { $e[$Matches[1]] = $Matches[2] }
    }
    return $e
}

# A package keeps its data in its own folder, which starts empty. At its first start, what a
# clone's launcher or another build left in %LOCALAPPDATA%\ocean-bay comes in: the save, the
# settings, the shader and pipeline caches. Copy only; a file this folder already has is left
# as it is. Once per folder (imported.txt says what was taken).
# shortcut: the copy runs before the game starts with no progress shown; give it a window if
# people report the wait on slow drives.
function Import-OldHome($layer) {
    $old = Join-Path $env:LOCALAPPDATA 'ocean-bay'
    $done = Join-Path $layer.Home 'imported.txt'
    if ($layer.Home -eq $old -or (Test-Path -LiteralPath $done) -or -not (Test-Path -LiteralPath (Join-Path $old 'data'))) { return }
    $took = @()
    foreach ($d in 'data', 'cache') {
        $from = Join-Path $old $d
        if (-not (Test-Path -LiteralPath $from)) { continue }
        # (The caches can be several GB: left out when the drive lacks their size and 2 GB more.)
        if ($d -eq 'cache' -and (Get-Item -LiteralPath $layer.Home).PSDrive.Free -lt ((Get-FolderMb $from) + 2048) * 1MB) {
            $took += "${d}: not copied, the drive lacks the room"
            continue
        }
        if ($DryRun) { "import: $from -> $(Join-Path $layer.Home $d)"; continue }
        robocopy $from (Join-Path $layer.Home $d) /E /XC /XN /XO /MT:16 /R:1 /W:1 /NFL /NDL /NP /NJH /NJS | Out-Null
        $took += "${d}: from $from"
    }
    if (-not $DryRun) {
        Set-Content -LiteralPath $done -Encoding UTF8 -Value (@("Copied in on $(Get-Date -Format s), only the files this folder lacked:") + $took)
    }
}

function Start-Layer($s, $layer) {
    foreach ($d in 'data', 'cache', 'logs') { New-Item -ItemType Directory -Force (Join-Path $layer.Home $d) | Out-Null }
    Import-OldHome $layer
    Get-ChildItem Env:OCEAN_BAY_* | ForEach-Object { Remove-Item "Env:$($_.Name)" }
    $id = Get-TitleId $s.game_dir
    $c = Get-MenuChoices $s $layer
    if ($id) {
        $folder = Join-Path (Join-Path $layer.Home 'data') $id
        $files = @(@((Join-Path $folder 'settings.ini'), $c.File), @((Join-Path $folder 'menu_style.ini'), $c.Menu))
        foreach ($f in $files) {
            if ($DryRun) { foreach ($k in $f[1].Keys) { "{0}: {1} = {2}" -f $f[0], $k, $f[1][$k] } }
            else { Set-IniValues $f[0] $f[1] }
        }
    }
    $e = Get-Environment $s $layer ([bool]$id)
    foreach ($k in $e.Keys) { Set-Item "Env:$k" $e[$k] }
    $arguments = @('run', ('"{0}"' -f (Join-Path $s.game_dir 'game_scarlett_master.exe')), '--execute', '--console', $s.console)
    if ($s.stream_budget -ne 'default') { $arguments += @('--stream-budget', $s.stream_budget) }
    # (The title's own arguments come last, after `--`.)
    if ($s.skip_intro -eq 'on') { $arguments += @('--', '-skipToIIS') }
    $log = Join-Path $layer.Home 'logs\play.log'
    if ($DryRun) {
        foreach ($k in $e.Keys) { "{0}={1}" -f $k, $e[$k] }
        "{0} {1}" -f $layer.Exe, ($arguments -join ' ')
        "log: $log"
        return
    }
    Start-Process -FilePath $layer.Exe -ArgumentList $arguments -WorkingDirectory $layer.Home `
        -RedirectStandardError $log -RedirectStandardOutput (Join-Path $layer.Home 'logs\play-out.log') | Out-Null
}

$firstOpen = -not (Test-Path -LiteralPath $ini)
$settings = Read-Settings
$layer = Find-Layer
$hasNvidia = $false
try { $hasNvidia = [bool](Get-CimInstance Win32_VideoController -ErrorAction Stop | Where-Object { $_.Name -match 'NVIDIA' -or $_.AdapterCompatibility -match 'NVIDIA' }) } catch { }
# (For testing the NVIDIA-only parts on another card.)
if ($env:OCEAN_BAY_LAUNCHER_NVIDIA -eq '1') { $hasNvidia = $true }

if ($DryRun -or $PlayNow) {
    if (-not $layer) { 'ocean-bay.exe not found (bin\ocean-bay.exe or ..\target\release\ocean-bay.exe)'; exit 1 }
    if (-not (Test-GameDir $settings.game_dir)) { "game folder not set or wrong in $ini"; exit 1 }
    Start-Layer $settings $layer
    exit 0
}

# The launcher's language: -Lang, else launcher.ini, else Windows' own.
if ($Lang) { $settings.ui_language = $Lang }
if (-not $texts.ContainsKey($settings.ui_language)) {
    if ([Globalization.CultureInfo]::CurrentUICulture.TwoLetterISOLanguageName -eq 'pt') { $settings.ui_language = 'pt' } else { $settings.ui_language = 'en' }
}
$T = $texts[$settings.ui_language]

# --- the window -----------------------------------------------------------------------------------
Add-Type -AssemblyName System.Windows.Forms, System.Drawing

# Two Windows calls, declared with Reflection.Emit (no compiler, so no start-up cost): sharp
# text at 125-200 % scaling instead of a stretched picture, and a dark title bar.
$native = $null
try {
    $nb = [AppDomain]::CurrentDomain.DefineDynamicAssembly((New-Object Reflection.AssemblyName('OceanBayLauncherNative')), 'Run')
    $nt = $nb.DefineDynamicModule('OceanBayLauncherNative').DefineType('OceanBayLauncherNative', 'Public, Class, Abstract, Sealed')
    $nm = $nt.DefinePInvokeMethod('SetProcessDPIAware', 'user32.dll', 'Public, Static, PinvokeImpl', 'Standard', [bool], [Type[]]@(), 'Winapi', 'Auto')
    $nm.SetImplementationFlags('PreserveSig')
    $nm = $nt.DefinePInvokeMethod('DwmSetWindowAttribute', 'dwmapi.dll', 'Public, Static, PinvokeImpl', 'Standard', [int],
        [Type[]]@([IntPtr], [int], [int].MakeByRefType(), [int]), 'Winapi', 'Auto')
    $nm.SetImplementationFlags('PreserveSig')
    $native = $nt.CreateType()
    [void]$native::SetProcessDPIAware()
} catch { $native = $null }
[Windows.Forms.Application]::EnableVisualStyles()

# Everything is laid out in pixels at 96 DPI and multiplied by the screen's scale.
$g0 = [Drawing.Graphics]::FromHwnd([IntPtr]::Zero); $uiScale = $g0.DpiX / 96.0; $g0.Dispose()
function Px([double]$v) { return [int][math]::Round($v * $uiScale) }

# Dark theme: near-black surfaces, off-white text, one deep red accent; yellow only warns.
function Rgb([int]$r, [int]$g, [int]$b) { return [Drawing.Color]::FromArgb(255, $r, $g, $b) }
# The colours of the menu over the game (ocean-bay-hle, settings/look.rs): its plum ground, white
# text, ivory to lilac under what is picked (with ink text), pink for what is on.
$UI = @{
    Base = (Rgb 52 26 66); Side = (Rgb 62 31 76); Page = (Rgb 74 38 88); Card = (Rgb 92 53 104); CardLine = (Rgb 116 80 128)
    Field = (Rgb 110 72 122); FieldHover = (Rgb 128 90 140); FieldDown = (Rgb 96 60 108); FieldLine = (Rgb 154 124 164); FieldOff = (Rgb 84 48 96)
    Text = (Rgb 255 255 255); Sub = (Rgb 216 196 220); Dim = (Rgb 184 156 192); White = (Rgb 255 255 255)
    Accent = (Rgb 253 116 175); AccentHover = (Rgb 255 146 194); AccentDown = (Rgb 224 92 150); Focus = (Rgb 251 243 237)
    Good = (Rgb 142 224 160); Warn = (Rgb 255 216 107); Bad = (Rgb 255 122 138)
    NavHover = (Rgb 78 42 94); NavSel = (Rgb 251 243 237); Line = (Rgb 104 68 116); Off = (Rgb 143 123 150)
    Ink = (Rgb 36 0 56); Ivory = (Rgb 251 243 237); Lilac = (Rgb 213 162 212)
}
function Test-Family([string]$name) { $f = New-Object Drawing.Font($name, 10); $ok = $f.Name -eq $name; $f.Dispose(); return $ok }
$famCond = 'Segoe UI Semibold'; if (Test-Family 'Bahnschrift SemiBold Condensed') { $famCond = 'Bahnschrift SemiBold Condensed' }
$famHead = 'Segoe UI Semibold'; if (Test-Family 'Bahnschrift SemiBold') { $famHead = 'Bahnschrift SemiBold' }
# (The menu's body face.)
$famBody = 'Segoe UI'; if (Test-Family 'Verdana') { $famBody = 'Verdana' }
$famIcon = $null; if (Test-Family 'Segoe MDL2 Assets') { $famIcon = 'Segoe MDL2 Assets' }
function New-UiFont([string]$family, [double]$size) { return New-Object Drawing.Font($family, [single]$size) }
$FT = @{
    Body = (New-UiFont $famBody 9); Title = (New-UiFont $famBody 9.25); Desc = (New-UiFont $famBody 8.25); Small = (New-UiFont $famBody 7.5)
    Strong = (New-UiFont 'Segoe UI Semibold' 9); Brand = (New-UiFont $famCond 25); Section = (New-UiFont $famCond 11.5)
    Nav = (New-UiFont $famHead 10.5); Play = (New-UiFont $famCond 17); Tile = (New-UiFont $famHead 10); Help = (New-UiFont $famCond 16)
}
if ($famIcon) { $FT.Icon = (New-UiFont $famIcon 13); $FT.Glyph = (New-UiFont $famIcon 8.5); $FT.Mark = (New-UiFont $famIcon 11) }

$tfWrap = [Windows.Forms.TextFormatFlags]'WordBreak, TextBoxControl'
$tfLine = [Windows.Forms.TextFormatFlags]'SingleLine, VerticalCenter, EndEllipsis, NoPrefix'
$tfCenter = [Windows.Forms.TextFormatFlags]'SingleLine, VerticalCenter, HorizontalCenter, NoPrefix'
$tfRight = [Windows.Forms.TextFormatFlags]'SingleLine, VerticalCenter, Right, NoPrefix'
function Measure-Height([string]$text, $font, [int]$width) {
    if (-not $text) { return 0 }
    return [Windows.Forms.TextRenderer]::MeasureText($text, $font, (New-Object Drawing.Size($width, 100000)), $tfWrap).Height
}
function Measure-Width([string]$text, $font) {
    return [Windows.Forms.TextRenderer]::MeasureText($text, $font, (New-Object Drawing.Size(100000, 1000)), [Windows.Forms.TextFormatFlags]'SingleLine, NoPrefix').Width
}
function Draw-Text($g, [string]$text, $font, [int]$x, [int]$y, [int]$w, [int]$h, [Drawing.Color]$color, $flags) {
    [Windows.Forms.TextRenderer]::DrawText($g, $text, $font, (New-Object Drawing.Rectangle($x, $y, $w, $h)), $color, $flags)
}
function New-RoundPath([double]$x, [double]$y, [double]$w, [double]$h, [double]$r) {
    $p = New-Object Drawing.Drawing2D.GraphicsPath
    $d = [single][math]::Min($r * 2, [math]::Min($w, $h))
    if ($d -le 0) { $p.AddRectangle((New-Object Drawing.RectangleF([single]$x, [single]$y, [single]$w, [single]$h))); return $p }
    $p.AddArc([single]$x, [single]$y, $d, $d, 180, 90)
    $p.AddArc([single]($x + $w - $d), [single]$y, $d, $d, 270, 90)
    $p.AddArc([single]($x + $w - $d), [single]($y + $h - $d), $d, $d, 0, 90)
    $p.AddArc([single]$x, [single]($y + $h - $d), $d, $d, 90, 90)
    $p.CloseFigure()
    return $p
}
# A rounded box: $fill and/or $line (Color.Empty: none), $lw the line's width.
function Draw-Round($g, [Drawing.Color]$fill, [Drawing.Color]$line, [double]$x, [double]$y, [double]$w, [double]$h, [double]$r, [double]$lw = 1) {
    $g.SmoothingMode = 'AntiAlias'
    if (-not $fill.IsEmpty) {
        $p = New-RoundPath $x $y $w $h $r; $br = New-Object Drawing.SolidBrush($fill); $g.FillPath($br, $p); $br.Dispose(); $p.Dispose()
    }
    if (-not $line.IsEmpty) {
        $i = $lw / 2; $p = New-RoundPath ($x + $i) ($y + $i) ($w - $lw) ($h - $lw) ([math]::Max(0, $r - $i))
        $pen = New-Object Drawing.Pen($line, [single]$lw); $g.DrawPath($pen, $p); $pen.Dispose(); $p.Dispose()
    }
}
function Fill-Dot($g, [Drawing.Color]$color, [double]$x, [double]$y, [double]$d) {
    $g.SmoothingMode = 'AntiAlias'
    $br = New-Object Drawing.SolidBrush($color); $g.FillEllipse($br, [single]$x, [single]$y, [single]$d, [single]$d); $br.Dispose()
}
$noColor = [Drawing.Color]::Empty
$dbProp = [Windows.Forms.Control].GetProperty('DoubleBuffered', [Reflection.BindingFlags]'NonPublic, Instance')
function Set-Buffered($c) { $dbProp.SetValue($c, $true, $null) }

# Focus rings show once the keyboard has moved the focus (as Windows does), not after a click.
$script:keyboardCues = $false
$script:shown = $false
function Note-Focus($c) {
    if ($script:shown -and [Windows.Forms.Control]::MouseButtons -eq 'None') { $script:keyboardCues = $true }
    $c.Invalidate()
}
function Show-Ring($c) { return $c.Focused -and $script:keyboardCues }

$tip = New-Object Windows.Forms.ToolTip
$tip.OwnerDraw = $true; $tip.BackColor = $UI.Base; $tip.ForeColor = $UI.Text
$tip.InitialDelay = 450; $tip.AutoPopDelay = 20000; $tip.ReshowDelay = 100
$tip.Add_Draw({ $_.DrawBackground(); $_.DrawBorder(); $_.DrawText() })

# --- owner-drawn controls (all are plain WinForms controls underneath: focus, keys, screen readers)
# Event handlers made once and shared by all the controls (a script block made into a handler
# for every control would cost most of the window's start-up time).
$onEnter = [EventHandler]{ param($s, $e) $s.Tag.Hover = $true; $s.Invalidate() }
$onLeave = [EventHandler]{ param($s, $e) $s.Tag.Hover = $false; $s.Tag.Down = $false; $s.Invalidate() }
$onDown = [Windows.Forms.MouseEventHandler]{ param($s, $e) if ($e.Button -eq 'Left') { $s.Tag.Down = $true; $s.Invalidate() } }
$onUp = [Windows.Forms.MouseEventHandler]{ param($s, $e) $s.Tag.Down = $false; $s.Invalidate() }
$onFocus = [EventHandler]{ param($s, $e) Note-Focus $s }
$onRepaint = [EventHandler]{ param($s, $e) $s.Invalidate() }
$onPaintOwner = [Windows.Forms.PaintEventHandler]{ param($s, $e) Paint-Owner $s $e }
$onPaintToggle = [Windows.Forms.PaintEventHandler]{ param($s, $e) Paint-Toggle $s $e }
$onArrowKeys = [Windows.Forms.PreviewKeyDownEventHandler]{ param($s, $e) if (@('Up', 'Down', 'Left', 'Right') -contains [string]$e.KeyCode) { $e.IsInputKey = $true } }
function New-OwnerButton([string]$kind, [string]$text = '') {
    $b = New-Object Windows.Forms.Button
    $b.FlatStyle = 'Flat'; $b.FlatAppearance.BorderSize = 0; $b.UseVisualStyleBackColor = $false
    $b.Text = $text; $b.Font = $FT.Body; $b.UseMnemonic = $false; $b.Cursor = [Windows.Forms.Cursors]::Hand
    $b.Tag = @{ Kind = $kind; Hover = $false; Down = $false; Selected = $false }
    Set-Buffered $b
    $b.add_MouseEnter($onEnter); $b.add_MouseLeave($onLeave); $b.add_MouseDown($onDown); $b.add_MouseUp($onUp)
    $b.add_GotFocus($onFocus); $b.add_LostFocus($onRepaint); $b.add_EnabledChanged($onRepaint)
    $b.add_Paint($onPaintOwner)
    return $b
}
function Paint-Owner($b, $e) {
    $g = $e.Graphics; $tg = $b.Tag; $w = $b.Width; $h = $b.Height
    $g.Clear($b.Parent.BackColor)
    $ring = Show-Ring $b
    switch ($tg.Kind) {
        'primary' {
            $fill = $UI.Accent
            if (-not $b.Enabled) { $fill = $UI.Off } elseif ($tg.Down) { $fill = $UI.AccentDown } elseif ($tg.Hover -or $ring) { $fill = $UI.AccentHover }
            Draw-Round $g $fill $noColor 0 0 $w $h (Px 6)
            if ($ring) { Draw-Round $g $noColor $UI.White (Px 3) (Px 3) ($w - (Px 6)) ($h - (Px 6)) (Px 4) ([math]::Max(1, (Px 1.5))) }
            $fg = $UI.Ink; if (-not $b.Enabled) { $fg = $UI.Dim }
            $tw = Measure-Width $b.Text $b.Font
            $iw = Px 13; $gap = Px 12; $x = [int](($w - $iw - $gap - $tw) / 2); $cy = $h / 2.0
            $pts = [Drawing.PointF[]]@((New-Object Drawing.PointF([single]$x, [single]($cy - $iw * 0.58))),
                (New-Object Drawing.PointF([single]$x, [single]($cy + $iw * 0.58))), (New-Object Drawing.PointF([single]($x + $iw), [single]$cy)))
            $br = New-Object Drawing.SolidBrush($fg); $g.FillPolygon($br, $pts); $br.Dispose()
            Draw-Text $g $b.Text $b.Font ($x + $iw + $gap) 0 ($tw + (Px 4)) $h $fg ([Windows.Forms.TextFormatFlags]'SingleLine, VerticalCenter, Left, NoPrefix')
        }
        'secondary' {
            $fill = $UI.Field; $line = $UI.FieldLine
            if (-not $b.Enabled) { $fill = $UI.FieldOff } elseif ($tg.Down) { $fill = $UI.FieldDown } elseif ($tg.Hover) { $fill = $UI.FieldHover }
            if ($ring) { $line = $UI.Focus }
            Draw-Round $g $fill $line 0 0 $w $h (Px 5)
            $fg = $UI.Text; if (-not $b.Enabled) { $fg = $UI.Dim }
            Draw-Text $g $b.Text $b.Font 0 0 $w $h $fg $tfCenter
        }
        'nav' {
            $sl = Px 10
            $pts = [Drawing.PointF[]]@((New-Object Drawing.PointF([single]$sl, [single]0)), (New-Object Drawing.PointF([single]$w, [single]0)),
                (New-Object Drawing.PointF([single]($w - $sl), [single]$h)), (New-Object Drawing.PointF([single]0, [single]$h)))
            $fill = [Drawing.Color]::FromArgb(41, 255, 255, 255)
            if ($tg.Selected) { $fill = $UI.White } elseif ($tg.Hover) { $fill = [Drawing.Color]::FromArgb(82, 255, 255, 255) }
            $g.SmoothingMode = 'AntiAlias'
            $br = New-Object Drawing.SolidBrush($fill); $g.FillPolygon($br, $pts); $br.Dispose()
            if ($ring) { $pen = New-Object Drawing.Pen($UI.Accent, [single][math]::Max(1, (Px 1.5))); $g.DrawPolygon($pen, $pts); $pen.Dispose() }
            $fg = $UI.Text; if ($tg.Selected) { $fg = $UI.Ink }
            Draw-Text $g $b.Text.ToUpperInvariant() $FT.Nav 0 0 $w $h $fg $tfCenter
        }
        'picker' {
            $fill = $UI.Field; $line = $UI.FieldLine
            if (-not $b.Enabled) { $fill = $UI.FieldOff; $line = $UI.CardLine } elseif ($tg.Down) { $fill = $UI.FieldDown } elseif ($tg.Hover) { $fill = $UI.FieldHover }
            if ($b.Focused -and $b.Enabled) { $line = $UI.Focus }
            Draw-Round $g $fill $line 0 0 $w $h (Px 5)
            $fg = $UI.Text; if (-not $b.Enabled) { $fg = $UI.Dim }
            $x = Px 11
            if ($tg.Icon -and $FT.Mark) { Draw-Text $g ([string]$tg.Icon) $FT.Mark $x 0 (Px 18) $h $UI.Sub $tfCenter; $x += Px 24 }
            Draw-Text $g $b.Text $b.Font $x 0 ($w - $x - (Px 30)) $h $fg $tfLine
            if ($FT.Glyph) { Draw-Text $g ([string][char]0xE70D) $FT.Glyph ($w - (Px 30)) 0 (Px 20) $h $UI.Sub $tfCenter }
            else { Draw-Text $g 'v' $b.Font ($w - (Px 30)) 0 (Px 20) $h $UI.Sub $tfCenter }
        }
        'tile' {
            $fill = $UI.Field; $line = $UI.FieldLine; $fg = $UI.Sub; $lw = 1
            if (-not $b.Enabled) { $fill = $UI.FieldOff; $line = $UI.CardLine; $fg = $UI.Dim }
            else {
                if ($tg.Down) { $fill = $UI.FieldDown } elseif ($tg.Hover) { $fill = $UI.FieldHover; $fg = $UI.Text }
                if ($tg.Selected) { $fill = $UI.White; $line = $UI.White; $fg = $UI.Ink }
                if ($ring) { $line = $UI.Text; $lw = [math]::Max(1, (Px 1.5)) }
            }
            Draw-Round $g $fill $line 0 0 $w $h (Px 5) $lw
            Draw-Text $g $b.Text $FT.Tile 0 0 $w $h $fg $tfCenter
        }
        'slider' {
            $x0 = Px 10; $len = $w - 2 * $x0; $cy = [int]($h / 2)
            $th = [math]::Max(2, (Px 4))
            Draw-Round $g $UI.FieldLine $noColor $x0 ($cy - $th / 2) $len $th ($th / 2)
            $zx = Get-SliderX $b 0; $vx = Get-SliderX $b $tg.Value
            $on = $UI.Accent; $knob = $UI.Text
            if (-not $b.Enabled) { $on = $UI.Off; $knob = $UI.Dim }
            $br = New-Object Drawing.SolidBrush($on); $g.FillRectangle($br, [single][math]::Min($zx, $vx), [single]($cy - $th / 2), [single][math]::Abs($vx - $zx), [single]$th); $br.Dispose()
            $pen = New-Object Drawing.Pen($UI.Sub, [single][math]::Max(1, (Px 1)))
            $g.DrawLine($pen, [single]$zx, [single]($cy - (Px 9)), [single]$zx, [single]($cy - (Px 5))); $g.DrawLine($pen, [single]$zx, [single]($cy + (Px 5)), [single]$zx, [single]($cy + (Px 9))); $pen.Dispose()
            $d = Px 16
            if ($ring) { Fill-Dot $g $UI.Focus ($vx - $d / 2 - (Px 3)) ($cy - $d / 2 - (Px 3)) ($d + (Px 6)) }
            if ($tg.Hover -or $tg.Drag) { $d = Px 18 }
            Fill-Dot $g $knob ($vx - $d / 2) ($cy - $d / 2) $d
        }
        'pill' {
            if ($tg.State -eq 'ok') { Draw-Round $g $UI.Card $UI.CardLine 0 0 $w $h ($h / 2); $dot = $UI.Good; $fg = $UI.Text }
            else {
                $fill = $UI.Accent; if ($tg.Hover) { $fill = $UI.AccentHover }
                Draw-Round $g $fill $noColor 0 0 $w $h ($h / 2); $dot = $UI.Ink; $fg = $UI.Ink
            }
            $d = Px 8; Fill-Dot $g $dot (Px 13) (($h - $d) / 2) $d
            Draw-Text $g $b.Text $FT.Strong (Px 28) 0 ($w - (Px 38)) $h $fg $tfLine
        }
    }
}

# A choice: a button showing the chosen value's name; a click (or Enter, Space, F4, Alt+Down)
# opens the list, Up and Down step through it. $values are written, $labels are shown.
function New-Picker([string[]]$values, [string[]]$labels, [string]$value, [int]$width = 250) {
    $b = New-OwnerButton 'picker'
    $b.Size = New-Object Drawing.Size((Px $width), (Px 32))
    $b.Tag.Values = $values; $b.Tag.Labels = $labels; $b.Tag.OnChange = $null; $b.Tag.Icon = $null; $b.Tag.Index = -1; $b.Tag.Name = ''
    $b.AccessibleRole = 'ComboBox'
    Set-Pick $b $value
    $b.add_Click($onPickClick); $b.add_PreviewKeyDown($onArrowKeys); $b.add_KeyDown($onPickKey)
    return $b
}
$onPickClick = [EventHandler]{ param($s, $e) Open-Picker $s }
$onPickKey = [Windows.Forms.KeyEventHandler]{
    param($s, $e)
    $k = [string]$e.KeyCode
    if (($k -eq 'Down' -and $e.Alt) -or $k -eq 'F4') { $e.Handled = $true; Open-Picker $s; return }
    $i = $s.Tag.Index; $n = $s.Tag.Values.Count
    if ($k -eq 'Up' -or $k -eq 'Left') { $i-- }
    elseif ($k -eq 'Down' -or $k -eq 'Right') { $i++ }
    elseif ($k -eq 'Home') { $i = 0 }
    elseif ($k -eq 'End') { $i = $n - 1 }
    else { return }
    $e.Handled = $true
    Set-PickIndex $s ([math]::Max(0, [math]::Min($i, $n - 1))) $true
}
function Set-PickIndex($b, [int]$i, [bool]$fire) {
    if ($i -lt 0 -or $i -ge $b.Tag.Values.Count) { return }
    $changed = $b.Tag.Index -ne $i
    $b.Tag.Index = $i; $b.Text = $b.Tag.Labels[$i]
    if ($b.Tag.Name) { $b.AccessibleName = '{0}: {1}' -f $b.Tag.Name, $b.Text }
    $b.Invalidate()
    if ($help) { $help.Invalidate() }
    if ($fire -and $changed -and $b.Tag.OnChange) { & $b.Tag.OnChange $b }
}
# The value's place in the list (an unknown value: the first, as before).
function Set-Pick($b, [string]$value) {
    $i = 0
    for ($k = 0; $k -lt $b.Tag.Values.Count; $k++) { if ($b.Tag.Values[$k] -eq $value) { $i = $k; break } }
    Set-PickIndex $b $i $false
}
function Get-Pick($b) { return [string]$b.Tag.Values[$b.Tag.Index] }
# Numbers shown with the launcher language's decimal mark (the values written keep the point).
function Format-Num([string]$v) { if ($settings.ui_language -eq 'pt') { return $v.Replace('.', ',') } return $v }
function Open-Picker($b) {
    if (-not $b.Enabled) { return }
    $tg = $b.Tag
    $lb = New-Object Windows.Forms.ListBox
    $lb.DrawMode = 'OwnerDrawFixed'; $lb.ItemHeight = Px 30; $lb.BorderStyle = 'None'; $lb.IntegralHeight = $false
    $lb.BackColor = $UI.Field; $lb.ForeColor = $UI.Text; $lb.Font = $FT.Body
    [void]$lb.Items.AddRange([object[]]$tg.Labels)
    $w = $b.Width
    foreach ($s in $tg.Labels) { $w = [math]::Max($w, (Measure-Width $s $FT.Body) + (Px 36)) }
    $lb.Size = New-Object Drawing.Size($w, ($lb.ItemHeight * $tg.Labels.Count))
    $lb.Tag = $b
    $lb.SelectedIndex = $tg.Index
    $lb.Add_DrawItem({
        param($s, $e)
        if ($e.Index -lt 0) { return }
        $g = $e.Graphics; $r = $e.Bounds
        $back = $UI.Field; if (($e.State -band [Windows.Forms.DrawItemState]::Selected) -ne 0) { $back = $UI.FieldHover }
        $br = New-Object Drawing.SolidBrush($back); $g.FillRectangle($br, $r); $br.Dispose()
        if ($e.Index -eq $s.Tag.Tag.Index) { $br = New-Object Drawing.SolidBrush($UI.Accent); $g.FillRectangle($br, $r.X, ($r.Y + (Px 7)), (Px 3), ($r.Height - (Px 14))); $br.Dispose() }
        Draw-Text $g ([string]$s.Items[$e.Index]) $s.Font ($r.X + (Px 12)) $r.Y ($r.Width - (Px 16)) $r.Height $UI.Text $tfLine
    })
    $lb.Add_MouseMove({ $i = $this.IndexFromPoint($_.Location); if ($i -ge 0 -and $i -ne $this.SelectedIndex) { $this.SelectedIndex = $i } })
    $lb.Add_MouseClick({ Close-Picker $this $true })
    $lb.Add_PreviewKeyDown({ if ($_.KeyCode -eq 'Return' -or $_.KeyCode -eq 'Space') { $_.IsInputKey = $true } })
    $lb.Add_KeyDown({ if ($_.KeyCode -eq 'Return' -or $_.KeyCode -eq 'Space') { $_.Handled = $true; Close-Picker $this $true } })
    $item = New-Object Windows.Forms.ToolStripControlHost($lb)
    $item.Margin = [Windows.Forms.Padding]::Empty; $item.Padding = [Windows.Forms.Padding]::Empty; $item.AutoSize = $false; $item.Size = $lb.Size
    $dd = New-Object Windows.Forms.ToolStripDropDown
    $dd.Padding = New-Object Windows.Forms.Padding(1); $dd.BackColor = $UI.FieldLine
    [void]$dd.Items.Add($item)
    if ($script:openList) { $script:openList.Dispose() }
    $script:openList = $dd
    $dd.Show($b, (New-Object Drawing.Point(0, ($b.Height + (Px 2)))))
    [void]$lb.Focus()
}
function Close-Picker($lb, [bool]$take) {
    if ($take -and $lb.SelectedIndex -ge 0) { Set-PickIndex $lb.Tag $lb.SelectedIndex $true }
    if ($script:openList -and -not $script:openList.IsDisposed) { $script:openList.Close() }
}

# An on/off switch (a CheckBox drawn as a switch). With $caption the text is beside it.
$toggleWordW = [math]::Max((Measure-Width $T.on $FT.Body), (Measure-Width $T.off $FT.Body))
function New-Toggle([string]$value, [string]$caption = '') {
    $c = New-Object Windows.Forms.CheckBox
    $c.AutoSize = $false; $c.UseMnemonic = $false; $c.Font = $FT.Body; $c.Cursor = [Windows.Forms.Cursors]::Hand
    $c.Checked = $value -eq 'on'; $c.Text = $caption
    $c.Tag = @{ Kind = 'toggle'; Hover = $false; Caption = $caption }
    Set-Buffered $c
    if ($caption) { $tw = Measure-Width $caption $FT.Body } else { $tw = $toggleWordW }
    $c.Size = New-Object Drawing.Size(((Px 44) + (Px 12) + $tw + (Px 4)), (Px 30))
    $c.add_MouseEnter($onEnter); $c.add_MouseLeave($onLeave); $c.add_GotFocus($onFocus)
    $c.add_LostFocus($onRepaint); $c.add_CheckedChanged($onRepaint); $c.add_EnabledChanged($onRepaint)
    $c.add_Paint($onPaintToggle)
    return $c
}
function Paint-Toggle($c, $e) {
    $g = $e.Graphics; $g.Clear($c.Parent.BackColor)
    $picked = $script:hot -and $c.Parent -eq $script:hot
    $sw = Px 42; $sh = Px 22; $sy = [int](($c.Height - $sh) / 2)
    if ($c.Tag.Caption) {
        $sx = Px 3
        Draw-Text $g $c.Tag.Caption $c.Font ($sx + $sw + (Px 12)) 0 ($c.Width - $sw - (Px 12)) $c.Height $UI.Text $tfLine
    } else {
        $sx = $c.Width - $sw - (Px 3)
        $word = $T.off; $wc = $UI.Sub; if ($c.Checked) { $word = $T.on; $wc = $UI.Text }
        if (-not $c.Enabled) { $wc = $UI.Dim }
        if ($picked) { $wc = $UI.Ink }
        Draw-Text $g $word $c.Font 0 0 ($sx - (Px 12)) $c.Height $wc $tfRight
    }
    if (-not $c.Enabled) { $track = $UI.FieldOff; $line = $UI.CardLine; $knob = $UI.Dim }
    elseif ($c.Checked) { $track = $UI.Accent; $line = $noColor; $knob = $UI.White; if ($c.Tag.Hover) { $track = $UI.AccentHover } }
    else { $track = $noColor; $line = $UI.Sub; $knob = $UI.Sub; if ($c.Tag.Hover) { $line = $UI.Text; $knob = $UI.Text }; if ($picked) { $line = $UI.Ink; $knob = $UI.Ink } }
    Draw-Round $g $track $line $sx $sy $sw $sh ($sh / 2) ([math]::Max(1, (Px 1.5)))
    $d = $sh - (Px 10); $kx = $sx + (Px 5); if ($c.Checked) { $kx = $sx + $sw - (Px 5) - $d }
    Fill-Dot $g $knob $kx ($sy + (Px 5)) $d
    if (Show-Ring $c) { Draw-Round $g $noColor $UI.Focus ($sx - (Px 3)) ($sy - (Px 3)) ($sw + (Px 6)) ($sh + (Px 6)) (($sh + (Px 6)) / 2) ([math]::Max(1, (Px 1.5))) }
}

# Exposure: a slider from $min to $max (tenths of EV). Arrows step 0.1, PgUp/PgDn 0.5,
# Home/End the ends, 0 or Delete or a double-click back to 0.
function New-Slider([int]$min, [int]$max, [int]$value) {
    $b = New-OwnerButton 'slider'
    $b.Cursor = [Windows.Forms.Cursors]::Default
    $b.Tag.Min = $min; $b.Tag.Max = $max; $b.Tag.Value = [math]::Max($min, [math]::Min($max, $value)); $b.Tag.Drag = $false; $b.Tag.OnChange = $null; $b.Tag.Last = 0
    $b.AccessibleRole = 'Slider'
    $b.Add_MouseDown({
        if ($_.Button -ne 'Left') { return }
        $now = [Environment]::TickCount
        if (($now - $this.Tag.Last) -le [Windows.Forms.SystemInformation]::DoubleClickTime) { $this.Tag.Last = 0; Set-SliderValue $this 0; return }
        $this.Tag.Last = $now; $this.Tag.Drag = $true; Set-SliderFromX $this $_.X
    })
    $b.Add_MouseMove({ if ($this.Tag.Drag) { Set-SliderFromX $this $_.X } })
    $b.Add_MouseUp({ $this.Tag.Drag = $false; $this.Invalidate() })
    $b.Add_PreviewKeyDown({ if (@('Up', 'Down', 'Left', 'Right') -contains [string]$_.KeyCode) { $_.IsInputKey = $true } })
    $b.Add_KeyDown({
        $v = $this.Tag.Value
        switch ([string]$_.KeyCode) {
            'Left' { $v -= 1 } 'Down' { $v -= 1 } 'Right' { $v += 1 } 'Up' { $v += 1 }
            'PageDown' { $v -= 5 } 'Next' { $v -= 5 } 'PageUp' { $v += 5 } 'Prior' { $v += 5 }
            'Home' { $v = $this.Tag.Min } 'End' { $v = $this.Tag.Max }
            'D0' { $v = 0 } 'NumPad0' { $v = 0 } 'Delete' { $v = 0 }
            default { return }
        }
        $_.Handled = $true
        Set-SliderValue $this $v
    })
    return $b
}
function Get-SliderX($b, [int]$v) {
    $x0 = Px 10; $len = $b.Width - 2 * $x0
    return $x0 + ($v - $b.Tag.Min) * $len / ($b.Tag.Max - $b.Tag.Min)
}
function Set-SliderFromX($b, [int]$x) {
    $x0 = Px 10; $len = $b.Width - 2 * $x0
    Set-SliderValue $b ([int][math]::Round(($x - $x0) / [double]$len * ($b.Tag.Max - $b.Tag.Min) + $b.Tag.Min))
}
function Set-SliderValue($b, [int]$v) {
    $v = [math]::Max($b.Tag.Min, [math]::Min($b.Tag.Max, $v))
    $b.Tag.Value = $v; $b.Invalidate()
    if ($b.Tag.OnChange) { & $b.Tag.OnChange $b }
}

# A text box on the dark field (Windows' own border would be light).
function New-Field([string]$text) {
    $h = New-Object Windows.Forms.Panel
    $h.BackColor = $UI.Field; $h.Height = Px 32; $h.Cursor = [Windows.Forms.Cursors]::IBeam
    Set-Buffered $h
    $tb = New-Object Windows.Forms.TextBox
    $tb.BorderStyle = 'None'; $tb.BackColor = $UI.Field; $tb.ForeColor = $UI.Text; $tb.Font = $FT.Body; $tb.Text = $text
    $h.Controls.Add($tb); $h.Tag = $tb; $tb.Tag = $h
    $h.Add_Paint({
        param($s, $e)
        $line = $UI.FieldLine; if ($s.Tag.Focused) { $line = $UI.Focus }
        $e.Graphics.Clear($s.Parent.BackColor)
        Draw-Round $e.Graphics $UI.Field $line 0 0 $s.Width $s.Height (Px 5)
    })
    $h.Add_Resize({ $x = $this.Tag; $x.SetBounds((Px 10), [int](($this.Height - $x.Height) / 2), ($this.Width - (Px 20)), $x.Height) })
    $h.Add_MouseDown({ [void]$this.Tag.Focus() })
    $tb.Add_GotFocus({ Note-Focus $this.Tag })
    $tb.Add_LostFocus({ $this.Tag.Invalidate() })
    return $h
}

# --- pages: a column of section heads, cards (name and a line of help on the left, the
# control on the right; the text wraps, so long translations are never cut) and notes. --------
$pages = New-Object Collections.Generic.List[object]
$script:pageIndex = 0
$script:inLayout = $false
$help = $null
# The rows (a row's panel to its item) and the one picked: the one the pointer or the keyboard
# is on, as the menu over the game always has one. Its help shows in the panel on the right.
$script:rowOf = New-Object Collections.Hashtable
$script:foreOf = New-Object Collections.Hashtable
$script:hot = $null
function Set-RowLook($p, [bool]$on) {
    if ($on) { $p.BackColor = $UI.Lilac } else { $p.BackColor = $UI.Page }
    foreach ($c in $p.Controls) {
        if ($c -isnot [Windows.Forms.Label]) { continue }
        if (-not $script:foreOf.ContainsKey($c)) { $script:foreOf[$c] = $c.ForeColor }
        if ($on) { $c.BackColor = [Drawing.Color]::Transparent; $c.ForeColor = $UI.Ink }
        else { $c.BackColor = $UI.Page; $c.ForeColor = $script:foreOf[$c] }
    }
    $p.Invalidate($true)
}
function Set-Hot($p) {
    if ($script:hot -eq $p) { return }
    $old = $script:hot; $script:hot = $p
    if ($old) { Set-RowLook $old $false }
    if ($p) { Set-RowLook $p $true }
    if ($help) { $help.Invalidate() }
}
$onRowEnter = [EventHandler]{
    param($s, $e)
    $c = $s
    while ($c -and -not $script:rowOf.ContainsKey($c)) { $c = $c.Parent }
    if ($c) { Set-Hot $c }
}
function Hook-Row($c) { $c.add_MouseEnter($onRowEnter); foreach ($k in $c.Controls) { Hook-Row $k } }
$onRowChild = [Windows.Forms.ControlEventHandler]{ param($s, $e) Hook-Row $e.Control }

function New-Text($parent, [string]$text, $font, [Drawing.Color]$color) {
    $l = New-Object Windows.Forms.Label
    $l.AutoSize = $false; $l.UseMnemonic = $false; $l.UseCompatibleTextRendering = $false
    $l.Text = $text; $l.Font = $font; $l.ForeColor = $color; $l.BackColor = $parent.BackColor
    $parent.Controls.Add($l)
    return $l
}
function New-Card($pg) {
    $p = New-Object Windows.Forms.Panel
    $p.BackColor = $UI.Card
    Set-Buffered $p
    $p.SuspendLayout()
    $p.add_Paint($onPaintCard)
    $pg.Panel.Controls.Add($p)
    return $p
}
$onPaintCard = [Windows.Forms.PaintEventHandler]{
    param($s, $e)
    $g = $e.Graphics
    if (-not $script:rowOf.ContainsKey($s)) { $g.Clear($UI.Page); Draw-Round $g $UI.Card $UI.CardLine 0 0 $s.Width $s.Height (Px 6); return }
    if ($script:hot -and $s -eq $script:hot) {
        # Ivory to lilac up to the row's control, which stands on plain lilac.
        $g.Clear($UI.Lilac)
        $gx = $s.Width
        foreach ($c in $s.Controls) { if ($c.Visible -and $c -isnot [Windows.Forms.Label]) { $gx = [math]::Min($gx, $c.Left) } }
        if ($gx -gt (Px 40)) {
            $r = New-Object Drawing.Rectangle(0, 0, $gx, $s.Height)
            $br = New-Object Drawing.Drawing2D.LinearGradientBrush($r, $UI.Ivory, $UI.Lilac, [single]0)
            $br.WrapMode = 'TileFlipX'
            $g.FillRectangle($br, $r); $br.Dispose()
        }
        Fill-Dot $g $UI.Accent (Px 4) (($s.Height - (Px 6)) / 2) (Px 6)
    } else {
        $g.Clear($UI.Page)
        $pen = New-Object Drawing.Pen($UI.CardLine); $g.DrawLine($pen, 0, ($s.Height - 1), $s.Width, ($s.Height - 1)); $pen.Dispose()
    }
}
# A click anywhere on a switch's card flips the switch.
$onCardClick = [EventHandler]{
    param($s, $e)
    $card = $s; if ($card -is [Windows.Forms.Label]) { $card = $card.Parent }
    if ($card.Tag.Enabled) { $card.Tag.Checked = -not $card.Tag.Checked }
}
function Add-Head($pg, [string]$text, $right = $null) {
    $l = New-Object Windows.Forms.Label
    $l.AutoSize = $true; $l.UseMnemonic = $false; $l.UseCompatibleTextRendering = $false
    $l.Text = $text.ToUpperInvariant(); $l.Font = $FT.Section; $l.ForeColor = $UI.Sub; $l.BackColor = $UI.Page
    $pg.Panel.Controls.Add($l)
    if ($right) { $pg.Panel.Controls.Add($right) }
    $it = @{ K = 'head'; Label = $l; Right = $right; Hidden = $false }
    $pg.Items.Add($it)
    return $it
}
function Add-Card($pg, [string]$title, [string]$desc, $ctl) {
    $p = New-Card $pg
    $tl = New-Text $p $title $FT.Title $UI.Text
    # (The row's help shows in the panel on the right while the row is picked, not in the row.)
    $dl = $null
    if ($ctl) {
        $p.Controls.Add($ctl)
        $ctl.AccessibleName = $title
        if ($desc) { $ctl.AccessibleDescription = $desc }
        if ($ctl.Tag -is [hashtable] -and $ctl.Tag.Kind -eq 'picker') { $ctl.Tag.Name = $title; Set-PickIndex $ctl $ctl.Tag.Index $false }
        if ($ctl -is [Windows.Forms.CheckBox]) {
            $p.Tag = $ctl
            foreach ($x in @($p, $tl)) { if ($x) { $x.Cursor = [Windows.Forms.Cursors]::Hand; $x.add_Click($onCardClick) } }
        }
    }
    $it = @{ K = 'card'; Panel = $p; Title = $tl; Desc = $dl; Help = $desc; Ctl = $ctl; Wide = $false; Arrange = $null; Hidden = $false }
    $pg.Items.Add($it)
    $script:rowOf[$p] = $it
    Set-RowLook $p $false
    $p.add_MouseEnter($onRowEnter); $p.add_Enter($onRowEnter); $p.add_ControlAdded($onRowChild)
    foreach ($c in $p.Controls) { Hook-Row $c }
    return $it
}
function Add-Banner($pg, [string]$text, [bool]$warn = $false) {
    $p = New-Object Windows.Forms.Panel
    $p.BackColor = $UI.Card
    Set-Buffered $p
    $l = New-Text $p $text $FT.Desc $UI.Sub
    $it = @{ K = 'banner'; Panel = $p; Text = $l; Warn = $warn; Hidden = $false }
    $p.Tag = $it
    $p.Add_Paint({
        param($s, $e)
        $g = $e.Graphics; $g.Clear($UI.Page)
        $mark = $UI.Sub; $glyph = [char]0xE946
        if ($s.Tag.Warn) { $mark = $UI.Warn; $glyph = [char]0xE7BA }
        Draw-Round $g $UI.Card $noColor 0 0 $s.Width $s.Height (Px 6)
        $br = New-Object Drawing.SolidBrush($mark); $g.FillRectangle($br, 0, (Px 6), (Px 3), ($s.Height - (Px 12))); $br.Dispose()
        if ($FT.Mark) { Draw-Text $g ([string]$glyph) $FT.Mark (Px 14) 0 (Px 20) $s.Height $mark $tfCenter }
    })
    $pg.Panel.Controls.Add($p)
    $pg.Items.Add($it)
    return $it
}
# Up and down only: the cards always take the page's width.
function Reset-Scroll($p) {
    $p.AutoScroll = $false
    $p.HorizontalScroll.Maximum = 0; $p.HorizontalScroll.Enabled = $false; $p.HorizontalScroll.Visible = $false
    $p.AutoScroll = $true
}
function New-Page([string]$id, [string]$name, [int]$icon) {
    $p = New-Object Windows.Forms.Panel
    $p.Dock = 'Fill'; $p.BackColor = $UI.Page; $p.Visible = $false
    Reset-Scroll $p
    Set-Buffered $p
    $p.SuspendLayout()
    $content.Controls.Add($p)
    $pg = @{ Id = $id; Name = $name; Icon = [char]$icon; Panel = $p; Items = (New-Object Collections.Generic.List[object]); Nav = $null }
    $p.Tag = $pg
    $p.add_Resize($onPageResize)
    $pages.Add($pg)
    return $pg
}

$onPageResize = [EventHandler]{ param($s, $e) if ($s.Visible) { Layout-Page $s.Tag } }
function Layout-Card($it, [int]$w) {
    $px = Px 16; $py = Px 10
    if ($it.Wide) { $tw = $w - 2 * $px } else { $tw = $w - 2 * $px - $it.Ctl.Width - (Px 24) }
    $tw = [math]::Max($tw, (Px 80))
    $h1 = Measure-Height $it.Title.Text $it.Title.Font $tw
    $h2 = 0; if ($it.Desc) { $h2 = Measure-Height $it.Desc.Text $it.Desc.Font $tw }
    $th = $h1; if ($it.Desc) { $th += (Px 1) + $h2 }
    if ($it.Wide) {
        # The help beside the name when both fit on one line, else under it.
        $w1 = Measure-Width $it.Title.Text $it.Title.Font
        $w2 = 0; if ($it.Desc) { $w2 = Measure-Width $it.Desc.Text $it.Desc.Font }
        if ($it.Desc -and $w1 + (Px 14) + $w2 -le $tw) {
            $h1 = Measure-Height $it.Title.Text $it.Title.Font $w1
            $it.Title.SetBounds($px, $py, $w1, $h1)
            $it.Desc.SetBounds(($px + $w1 + (Px 14)), ($py + $h1 - $h2 - (Px 1)), ($tw - $w1 - (Px 14)), $h2)
            $th = $h1
        } else {
            $it.Title.SetBounds($px, $py, $tw, $h1)
            if ($it.Desc) { $it.Desc.SetBounds($px, ($py + $h1 + (Px 1)), $tw, $h2) }
        }
        $cy = $py + $th + (Px 10)
        $ch = & $it.Arrange $px $cy $tw
        return [int]($cy + $ch + $py + (Px 2))
    }
    $min = Px 50; if (-not $it.Desc) { $min = Px 44 }
    $h = [math]::Max([math]::Max($th, $it.Ctl.Height) + 2 * $py, $min)
    $ty = [int](($h - $th) / 2)
    $it.Title.SetBounds($px, $ty, $tw, $h1)
    if ($it.Desc) { $it.Desc.SetBounds($px, ($ty + $h1 + (Px 1)), $tw, $h2) }
    $it.Ctl.Location = New-Object Drawing.Point(($w - $px - $it.Ctl.Width), [int](($h - $it.Ctl.Height) / 2))
    return [int]$h
}
function Layout-Status($it, [int]$w) {
    $px = Px 16; $rowH = Px 28; $top = Px 6
    $nameW = 0
    foreach ($r in $it.Rows) { $nameW = [math]::Max($nameW, (Measure-Width $r.Name.Text $FT.Body)) }
    $nameW = [math]::Min($nameW + (Px 24), [int]($w * 0.45))
    $y = $top
    foreach ($r in $it.Rows) {
        $r.Dot.SetBounds($px, ($y + [int](($rowH - (Px 10)) / 2)), (Px 10), (Px 10))
        $r.Name.SetBounds(($px + (Px 22)), $y, $nameW, $rowH)
        $vx = $px + (Px 22) + $nameW; $vw = $w - $px - $vx
        if ($r.Btn) {
            $r.Btn.Visible = $r.ShowBtn
            $r.Btn.Location = New-Object Drawing.Point(($w - $px - $r.Btn.Width), ($y + [int](($rowH - $r.Btn.Height) / 2)))
            if ($r.ShowBtn) { $vw -= $r.Btn.Width + (Px 12) }
        }
        $r.Value.SetBounds($vx, $y, [math]::Max($vw, (Px 40)), $rowH)
        $y += $rowH
    }
    return [int]($y + $top)
}
function Layout-Page($pg) {
    if ($script:inLayout) { return }
    $script:inLayout = $true
    $p = $pg.Panel
    try {
        for ($pass = 0; $pass -lt 2; $pass++) {
            $cw = $p.ClientSize.Width
            $p.SuspendLayout()
            $x = Px 24; $w = [math]::Max((Px 360), $cw - 2 * $x)
            $oy = $p.AutoScrollPosition.Y
            $y = Px 12; $first = $true
            foreach ($it in $pg.Items) {
                if ($it.K -eq 'head') { $it.Label.Visible = -not $it.Hidden; if ($it.Right) { $it.Right.Visible = -not $it.Hidden } }
                else { $it.Panel.Visible = -not $it.Hidden }
                if ($it.Hidden) { continue }
                if ($it.K -eq 'head') {
                    if (-not $first) { $y += Px 12 }
                    $rowH = Px 30
                    $it.Label.Location = New-Object Drawing.Point(($x + (Px 2)), ($y + $oy + [int](($rowH - $it.Label.Height) / 2)))
                    if ($it.Right) {
                        if ($it.Label.Width + $it.Right.Width + (Px 24) -le $w) {
                            $it.Right.Location = New-Object Drawing.Point(($x + $w - $it.Right.Width), ($y + $oy + [int](($rowH - $it.Right.Height) / 2)))
                        } else {
                            $y += $rowH
                            $it.Right.Location = New-Object Drawing.Point($x, ($y + $oy))
                            $rowH = $it.Right.Height + (Px 4)
                        }
                    }
                    $y += $rowH + (Px 4)
                } elseif ($it.K -eq 'card') {
                    $h = Layout-Card $it $w
                    $it.Panel.SetBounds($x, ($y + $oy), $w, $h); $y += $h
                } elseif ($it.K -eq 'status') {
                    $h = Layout-Status $it $w
                    $it.Panel.SetBounds($x, ($y + $oy), $w, $h); $y += $h + (Px 4)
                } elseif ($it.K -eq 'banner') {
                    $tx = Px 44; $tw = $w - $tx - (Px 16)
                    $th = Measure-Height $it.Text.Text $it.Text.Font $tw
                    $h = [math]::Max($th + (Px 22), (Px 40))
                    $it.Text.SetBounds($tx, [int](($h - $th) / 2), $tw, $th)
                    $it.Panel.SetBounds($x, ($y + $oy), $w, $h); $it.Panel.Invalidate(); $y += $h + (Px 4)
                }
                $first = $false
            }
            $p.AutoScrollMinSize = New-Object Drawing.Size(0, ($y + (Px 4)))
            $p.ResumeLayout()
            # A scroll bar kept from before the page was first laid out, though it all fits now.
            if ($p.VerticalScroll.Visible -and ($y + (Px 4)) -le $p.Height) { Reset-Scroll $p }
            if ($p.ClientSize.Width -eq $cw) { break }
        }
    } finally { $script:inLayout = $false }
}
function Select-Page([int]$i) {
    if ($i -lt 0 -or $i -ge $pages.Count) { return }
    $script:pageIndex = $i
    # (Built or read again before the page is laid out.)
    if ($pages[$i].Id -eq 'menu') { Update-MenuPage }
    $pages[$i].Panel.Visible = $true
    Layout-Page $pages[$i]
    for ($k = 0; $k -lt $pages.Count; $k++) {
        $pg = $pages[$k]; $on = $k -eq $i
        if (-not $on) { $pg.Panel.Visible = $false }
        $pg.Nav.Tag.Selected = $on; $pg.Nav.TabStop = $on; $pg.Nav.Invalidate()
    }
    # The page's first row is the one picked, as in the menu.
    $row = $null
    foreach ($it in $pages[$i].Items) { if ($it.K -eq 'card' -and -not $it.Hidden) { $row = $it.Panel; break } }
    Set-Hot $row
    if ($pages[$i].Id -eq 'achievements') { Start-AchShow }
    if ($help) { $help.Invalidate() }
}

# --- the frame: header, the page list on the left, the pages, the bottom bar --------------------
$form = New-Object Windows.Forms.Form
$form.Text = 'OceanBay'
$form.AutoScaleMode = 'None'
$form.StartPosition = 'CenterScreen'
$form.FormBorderStyle = 'Sizable'
$form.MaximizeBox = $true
$form.KeyPreview = $true
$form.BackColor = $UI.Base; $form.ForeColor = $UI.Text; $form.Font = $FT.Body
$form.ClientSize = New-Object Drawing.Size((Px 940), (Px 720))
$form.SuspendLayout()
# The project's icon and art: the folder `brand` beside the launcher, or the repository's assets.
$brandDir = Join-Path $root 'brand'
if (-not (Test-Path -LiteralPath (Join-Path $brandDir 'oceanbay.ico'))) { $brandDir = Join-Path (Split-Path -Parent $root) 'assets\brand' }
try { $form.Icon = New-Object Drawing.Icon((Join-Path $brandDir 'oceanbay.ico')) }
catch { if ($layer) { try { $form.Icon = [Drawing.Icon]::ExtractAssociatedIcon($layer.Exe) } catch { } } }
$script:art = $null
try { $script:art = [Drawing.Image]::FromFile((Join-Path $brandDir 'oceanbay-art.jpg')) } catch { }
# The art at the foot of the help panel: the picture's right side (the sun, the city, the palms),
# below whatever text reaches that far (`$from`), fading up into the panel.
function Paint-HelpArt($g, $s, [int]$from) {
    if (-not $script:art) { return }
    $w = $s.Width - 1; $h = [int]($w * 0.9)
    $top = $s.Height - $h
    $clipTop = [math]::Max($top, $from + (Px 10))
    if ($clipTop -ge $s.Height - (Px 40)) { return }
    $g.SetClip((New-Object Drawing.Rectangle(1, $clipTop, $w, ($s.Height - $clipTop))))
    # (The right 46 % of the picture, at the panel's proportions, from its foot up.)
    $iw = $script:art.Width; $ih = $script:art.Height
    $sw = [int]($iw * 0.46); $sh = [math]::Min($ih, [int]($sw * $h / [double]$w))
    $g.InterpolationMode = 'HighQualityBicubic'
    $g.DrawImage($script:art, (New-Object Drawing.Rectangle(1, $top, $w, $h)), ($iw - $sw), ($ih - $sh), $sw, $sh, [Drawing.GraphicsUnit]::Pixel)
    $fade = New-Object Drawing.Rectangle(1, ($clipTop - 1), $w, ([int]($h * 0.45) + 2))
    $br = New-Object Drawing.Drawing2D.LinearGradientBrush($fade, $UI.Side, [Drawing.Color]::FromArgb(0, $UI.Side), [single]90)
    $g.FillRectangle($br, $fade); $br.Dispose()
    $g.ResetClip()
}
$form.Add_HandleCreated({
    if (-not $native) { return }
    try {
        $on = 1
        if ($native::DwmSetWindowAttribute($this.Handle, 20, [ref]$on, 4) -ne 0) { [void]$native::DwmSetWindowAttribute($this.Handle, 19, [ref]$on, 4) }
        $cap = 0x00421A34; [void]$native::DwmSetWindowAttribute($this.Handle, 35, [ref]$cap, 4)
    } catch { }
})
# Not larger than the screen's work area (a small or highly scaled screen): the pages scroll.
$form.Add_Load({
    $wa = [Windows.Forms.Screen]::FromControl($this).WorkingArea
    $frame = $this.Size - $this.ClientSize
    $this.MinimumSize = New-Object Drawing.Size([math]::Min($wa.Width, (Px 760) + $frame.Width), [math]::Min($wa.Height, (Px 480) + $frame.Height))
    $w = [math]::Min($this.Width, $wa.Width); $h = [math]::Min($this.Height, $wa.Height)
    $this.Size = New-Object Drawing.Size($w, $h)
    $this.Location = New-Object Drawing.Point(($wa.X + [int](($wa.Width - $w) / 2)), ($wa.Y + [int](($wa.Height - $h) / 2)))
})

$content = New-Object Windows.Forms.Panel
$content.Dock = 'Fill'; $content.BackColor = $UI.Page
$nav = New-Object Windows.Forms.Panel
$nav.Dock = 'Top'; $nav.Height = Px 50; $nav.BackColor = $UI.Base
# The tabs side by side, each as wide as its name; closer together in a narrow window.
function Place-Tabs {
    $n = $pages.Count; if ($n -eq 0 -or -not $pages[0].Nav) { return }
    $sum = 0; foreach ($pg in $pages) { $sum += Measure-Width $pg.Name.ToUpperInvariant() $FT.Nav }
    $gap = Px 4; $x = Px 24
    $pad = [math]::Max((Px 22), [math]::Min((Px 52), [int](($nav.Width - 2 * $x - $sum - ($n - 1) * $gap) / $n)))
    foreach ($pg in $pages) {
        $w = (Measure-Width $pg.Name.ToUpperInvariant() $FT.Nav) + $pad
        $pg.Nav.SetBounds($x, (Px 12), $w, (Px 30)); $x += $w + $gap
    }
}
$nav.Add_Resize({ Place-Tabs })
# The help of the row picked: its name, a pink line, what it does, and a picker's options with
# the one chosen marked, as the menu over the game shows them.
$help = New-Object Windows.Forms.Panel
$help.Dock = 'Right'; $help.Width = Px 290; $help.BackColor = $UI.Side
Set-Buffered $help
function Get-HelpData {
    if ($pages.Count -gt 0 -and $pages[$script:pageIndex].Id -eq 'achievements') { return Get-AchHelp }
    $it = $null; if ($script:hot) { $it = $script:rowOf[$script:hot] }
    if (-not $it) { return $null }
    $d = @{ Title = $it.Title.Text; Text = [string]$it.Help; Options = $null; Index = -1 }
    if ($it.Ctl -and $it.Ctl.Tag -is [hashtable] -and $it.Ctl.Tag.Kind -eq 'picker') { $d.Options = $it.Ctl.Tag.Labels; $d.Index = $it.Ctl.Tag.Index }
    return $d
}
$help.Add_Paint({
    param($s, $e)
    $g = $e.Graphics; $g.Clear($UI.Side)
    $pen = New-Object Drawing.Pen($UI.Line); $g.DrawLine($pen, 0, 0, 0, $s.Height); $pen.Dispose()
    $d = Get-HelpData
    if (-not $d) { Paint-HelpArt $g $s 0; return }
    $x = Px 22; $w = $s.Width - 2 * $x; $y = Px 18
    $flags = [Windows.Forms.TextFormatFlags]'WordBreak, TextBoxControl, NoPrefix'
    $th = Measure-Height $d.Title.ToUpperInvariant() $FT.Help $w
    Draw-Text $g $d.Title.ToUpperInvariant() $FT.Help $x $y $w $th $UI.Text $flags
    $y += $th + (Px 8)
    $br = New-Object Drawing.SolidBrush($UI.Accent); $g.FillRectangle($br, $x, $y, $w, [math]::Max(2, (Px 2))); $br.Dispose()
    $y += Px 14
    if ($d.Text.Trim()) {
        $th = Measure-Height $d.Text $FT.Body $w
        Draw-Text $g $d.Text $FT.Body $x $y $w $th $UI.Sub $flags
        $y += $th + (Px 18)
    }
    if ($d.Options) {
        Draw-Text $g $T.help_now.ToUpperInvariant() $FT.Section $x $y $w (Px 22) $UI.Dim $tfLine
        $y += Px 26
        $rh = Px 24
        for ($i = 0; $i -lt $d.Options.Count -and $y + $rh -le $s.Height; $i++) {
            $fg = $UI.Dim
            if ($i -eq $d.Index) {
                $fg = $UI.Text
                $br = New-Object Drawing.SolidBrush($UI.Accent); $g.FillRectangle($br, $x, ($y + (Px 4)), (Px 3), ($rh - (Px 8))); $br.Dispose()
            }
            Draw-Text $g ([string]$d.Options[$i]) $FT.Body ($x + (Px 12)) $y ($w - (Px 12)) $rh $fg $tfLine
            $y += $rh
        }
    }
    Paint-HelpArt $g $s $y
})
$footer = New-Object Windows.Forms.Panel
$footer.Dock = 'Bottom'; $footer.Height = Px 66; $footer.BackColor = $UI.Base
$footer.Add_Paint({ param($s, $e) $pen = New-Object Drawing.Pen($UI.Line); $e.Graphics.DrawLine($pen, 0, 0, $s.Width, 0); $pen.Dispose() })
$stripe = New-Object Windows.Forms.Panel
$stripe.Dock = 'Top'; $stripe.Height = [math]::Max(2, (Px 2)); $stripe.BackColor = $UI.Accent
$header = New-Object Windows.Forms.Panel
$header.Dock = 'Top'; $header.Height = Px 66; $header.BackColor = $UI.Base

# Header: the name, the line under it, the status pill, the language.
$brand = New-Object Windows.Forms.Label
$brand.Text = 'OCEANBAY'; $brand.Font = $FT.Brand; $brand.ForeColor = $UI.Text; $brand.AutoSize = $true; $brand.UseCompatibleTextRendering = $false
$subtitle = New-Object Windows.Forms.Label
$subtitle.Text = ('v{0}  ·  {1}' -f $version, $T.subtitle); $subtitle.Font = $FT.Desc; $subtitle.ForeColor = $UI.Sub; $subtitle.AutoSize = $true; $subtitle.UseCompatibleTextRendering = $false
$pill = New-OwnerButton 'pill'
$pill.TabStop = $false; $pill.Tag.State = 'ok'
$pill.Add_Click({ if ($this.Tag.State -ne 'ok') { Select-Page 0 } })
$langPick = New-Picker @('en', 'pt') @('English', 'Português') $settings.ui_language 150
$langPick.Tag.Icon = [char]0xE774; $langPick.Tag.Name = $T.lang_tip; $langPick.AccessibleName = $T.lang_tip
$tip.SetToolTip($langPick, $T.lang_tip)
$header.Controls.AddRange(@($brand, $subtitle, $pill, $langPick))
function Place-Header {
    $h = $header.Height
    $top = [int](($h - ($brand.Height + $subtitle.Height - (Px 4))) / 2)
    $brand.Location = New-Object Drawing.Point((Px 20), $top)
    $subtitle.Location = New-Object Drawing.Point((Px 23), ($top + $brand.Height - (Px 4)))
    $langPick.Location = New-Object Drawing.Point(($header.Width - (Px 24) - $langPick.Width), [int](($h - $langPick.Height) / 2))
    $pill.Location = New-Object Drawing.Point(($langPick.Left - (Px 12) - $pill.Width), [int](($h - $pill.Height) / 2))
}
$header.Add_Resize({ Place-Header })
$form.Add_Resize({ $help.Width = [math]::Max((Px 240), [math]::Min((Px 420), [int]($this.ClientSize.Width * 0.3))) })

# --- Game ------------------------------------------------------------------------------------------
$pgGame = New-Page 'game' $T.tab_game 0xE7FC
# A newer release (Start-UpdateCheck): shown at the top of the first page, with its button.
$homeUpdButton = New-OwnerButton 'secondary' ''
$homeUpdButton.Height = Px 32
$homeUpd = Add-Card $pgGame ' ' $T.home_upd_note $homeUpdButton
$homeUpd.Hidden = $true
[void](Add-Head $pgGame $T.grp_game)
$gameField = New-Field $settings.game_dir
$gameBox = $gameField.Tag
$browse = New-OwnerButton 'secondary' $T.browse
$browse.Size = New-Object Drawing.Size(((Measure-Width $T.browse $FT.Body) + (Px 36)), (Px 32))
$browse.Add_Click({
    $dlg = New-Object Windows.Forms.FolderBrowserDialog
    $dlg.Description = $T.browse_desc
    $dlg.ShowNewFolderButton = $false
    $cur = $gameBox.Text.Trim(); if ($cur -and (Test-Path -LiteralPath $cur)) { $dlg.SelectedPath = $cur }
    if ($dlg.ShowDialog() -eq 'OK') { $gameBox.Text = $dlg.SelectedPath.TrimEnd('\') }
})
$itFolder = Add-Card $pgGame $T.game_folder $T.browse_desc $null
$itFolder.Panel.Controls.AddRange(@($gameField, $browse))
$gameBox.AccessibleName = $T.game_folder
$itFolder.Wide = $true
$itFolder.Arrange = {
    param($x, $y, $w)
    $gameField.SetBounds($x, $y, ($w - $browse.Width - (Px 10)), (Px 32))
    $browse.Location = New-Object Drawing.Point(($x + $w - $browse.Width), $y)
    return (Px 32)
}
$recoButton = New-OwnerButton 'secondary' $T.b_reco
$recoButton.Height = Px 32
$recoButton.Width = (Measure-Width $T.b_reco $FT.Body) + (Px 36)
$recoCard = Add-Card $pgGame $T.reco $T.reco_wait $recoButton
$recoButton.Add_Click({ Show-Recommendation })
$cConsole = New-Picker @('series-x', 'series-s') @($T.v_series_x, $T.v_series_s) $settings.console
[void](Add-Card $pgGame $T.console $T.console_note $cConsole)
$cLanguage = New-Picker @('auto', 'en', 'pt-BR', 'es', 'de', 'fr', 'it', 'pl', 'tr', 'ru', 'zh-CN', 'zh-TW') `
    @($T.v_lang_auto, 'English', 'Português (Brasil)', 'Español', 'Deutsch', 'Français', 'Italiano', 'Polski', 'Türkçe', 'Русский', '中文 (简体)', '中文 (繁體)') $settings.language
[void](Add-Card $pgGame $T.game_language $T.game_language_note $cLanguage)
$cPrompts = New-Picker @('xbox', 'auto', 'playstation', 'keys') @($T.v_xbox, $T.v_prompts_auto, $T.v_playstation, $T.v_keys) $settings.prompts
[void](Add-Card $pgGame $T.prompts $T.prompts_note $cPrompts)
$cSkip = New-Toggle $settings.skip_intro
[void](Add-Card $pgGame $T.skip_intro $T.skip_intro_note $cSkip)

[void](Add-Head $pgGame $T.grp_status)
$statusCard = New-Card $pgGame
$statusRows = @{}
$statusList = @()
$onPaintDot = [Windows.Forms.PaintEventHandler]{ param($s, $e) $e.Graphics.Clear($UI.Card); Fill-Dot $e.Graphics $s.Tag 0 0 ($s.Width - 1) }
$statusKeys = @('st_layer', 'st_agility', 'st_fsr', 'st_game', 'st_cache')
if ($hasNvidia) { $statusKeys = @('st_layer', 'st_agility', 'st_fsr', 'st_dlss', 'st_game', 'st_cache') }
foreach ($key in $statusKeys) {
    $dot = New-Object Windows.Forms.Panel
    $dot.BackColor = $UI.Card; $dot.Tag = $UI.Sub
    $dot.add_Paint($onPaintDot)
    $n = New-Text $statusCard $T[$key] $FT.Body $UI.Text
    $n.TextAlign = 'MiddleLeft'; $n.AutoEllipsis = $true
    $v = New-Text $statusCard '' $FT.Body $UI.Sub
    $v.TextAlign = 'MiddleLeft'; $v.AutoEllipsis = $true
    $statusCard.Controls.Add($dot)
    $row = @{ Dot = $dot; Name = $n; Value = $v; Btn = $null; ShowBtn = $false }
    $statusRows[$key] = $row; $statusList += $row
}
function New-GetIt([string]$url, [string]$only) {
    $b = New-OwnerButton 'secondary' $T.get_it
    $b.Size = New-Object Drawing.Size(((Measure-Width $T.get_it $FT.Body) + (Px 30)), (Px 26))
    $b.Tag.Url = $url
    $b.Tag.Only = $only
    # install-deps.ps1 beside this script: from the official source, its SHA-256 and signature
    # checked, into the layer's bin; its console shows the progress. The page, where it is missing.
    $b.Add_Click({
        $script = Join-Path $root 'install-deps.ps1'
        if (-not (Test-Path -LiteralPath $script) -or -not $layer) { Start-Process $this.Tag.Url; return }
        $form.Cursor = [Windows.Forms.Cursors]::WaitCursor
        try {
            $arguments = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', ('"{0}"' -f $script), '-Only', $this.Tag.Only, '-Bin', ('"{0}"' -f $layer.Bin))
            Start-Process powershell.exe -ArgumentList $arguments -Wait
        } finally { $form.Cursor = [Windows.Forms.Cursors]::Default }
        Update-Status
    })
    $tip.SetToolTip($b, ('{0}{1}{2}' -f $T.get_it_tip, [Environment]::NewLine, $url))
    $statusCard.Controls.Add($b)
    return $b
}
$getAgility = New-GetIt $agilityUrl 'agility'; $statusRows.st_agility.Btn = $getAgility; $getAgility.AccessibleName = '{0}: {1}' -f $T.get_it, $T.st_agility
$getFsr = New-GetIt $fsrUrl 'fsr'; $statusRows.st_fsr.Btn = $getFsr; $getFsr.AccessibleName = '{0}: {1}' -f $T.get_it, $T.st_fsr
if ($hasNvidia) {
    $getDlss = New-GetIt 'https://github.com/NVIDIA/DLSS' 'dlss'; $statusRows.st_dlss.Btn = $getDlss; $getDlss.AccessibleName = '{0}: {1}' -f $T.get_it, $T.st_dlss
}
$pgGame.Items.Add(@{ K = 'status'; Panel = $statusCard; Rows = $statusList; Hidden = $false })

function Set-Row([string]$key, [string]$state, [string]$text, [string]$detail = '') {
    $r = $statusRows[$key]
    $color = $UI.Good
    if ($state -eq 'bad') { $color = $UI.Bad } elseif ($state -eq 'warn') { $color = $UI.Warn }
    $r.Dot.Tag = $color; $r.Dot.Invalidate()
    $r.Value.Text = $text
    $r.Name.AccessibleDescription = $text
    $tip.SetToolTip($r.Value, $detail)
}
function Set-Pill([bool]$ok) {
    if ($ok) {
        $pill.Text = $T.ready; $pill.Tag.State = 'ok'; $pill.Cursor = [Windows.Forms.Cursors]::Default; $tip.SetToolTip($pill, '')
    } else {
        $pill.Text = $T.missing; $pill.Tag.State = 'bad'; $pill.Cursor = [Windows.Forms.Cursors]::Hand; $tip.SetToolTip($pill, $T.missing_tip)
    }
    $pill.AccessibleName = $pill.Text
    $pill.Size = New-Object Drawing.Size(((Measure-Width $pill.Text $FT.Strong) + (Px 44)), (Px 28))
    $pill.Invalidate()
    Place-Header
}
$script:cacheMb = $null
function Update-Status([switch]$Cache) {
    $lx = ''; if ($layer) { $lx = $layer.Exe }
    if ($layer) { Set-Row 'st_layer' 'ok' $T.found $lx } else { Set-Row 'st_layer' 'bad' $T.not_found }
    $ag = Test-Agility $layer
    $ad = ''; if ($layer) { $ad = Join-Path $layer.Bin 'D3D12\D3D12Core.dll' }
    if ($ag) { Set-Row 'st_agility' 'ok' $T.found $ad } else { Set-Row 'st_agility' 'bad' $T.agility_missing $ad }
    $statusRows.st_agility.ShowBtn = -not $ag
    $fs = Test-Fsr $layer
    $fd = ''; if ($layer) { $fd = Join-Path $layer.Bin 'fsr' }
    if ($fs) { Set-Row 'st_fsr' 'ok' $T.found $fd } else { Set-Row 'st_fsr' 'warn' $T.fsr_missing $fd }
    $statusRows.st_fsr.ShowBtn = -not $fs
    if ($hasNvidia) {
        $ds = Test-Dlss $layer
        $dd = ''; if ($layer) { $dd = Join-Path $layer.Bin 'dlss' }
        if ($ds) { Set-Row 'st_dlss' 'ok' $T.found $dd } else { Set-Row 'st_dlss' 'warn' $T.dlss_missing $dd }
        $statusRows.st_dlss.ShowBtn = -not $ds
    }
    $dir = $gameBox.Text.Trim()
    $ge = Get-GameExe $dir
    $gd = $ge.State -eq 'ok'
    switch ($ge.State) {
        'ok' { Set-Row 'st_game' 'ok' $T.game_ok $dir }
        'empty' { Set-Row 'st_game' 'bad' ($T.game_empty -f (Format-Bytes $ge.Bytes)) $dir }
        'cloud' { Set-Row 'st_game' 'bad' $T.game_cloud $dir }
        default { if ($gameBox.Text) { Set-Row 'st_game' 'bad' $T.game_wrong $dir } else { Set-Row 'st_game' 'bad' $T.game_none } }
    }
    if ($layer) {
        # The cache's size: counted once, and again after Clear (not at every key typed).
        if ($Cache -or $null -eq $script:cacheMb) { $script:cacheMb = Get-FolderMb (Join-Path $layer.Home 'cache') }
        if ($script:cacheMb -gt 0) { $ct = $T.cache_mb -f $script:cacheMb } else { $ct = $T.cache_empty }
        Set-Row 'st_cache' 'ok' $ct (Join-Path $layer.Home 'cache')
    } else {
        Set-Row 'st_cache' 'bad' '-'
    }
    Set-Pill ([bool]($layer -and $ag -and $gd))
    if ($pgGame.Panel.Visible) { Layout-Page $pgGame }
}
$gameBox.Add_TextChanged({ Update-Status })

# --- Display -----------------------------------------------------------------------------------------
$pgDisplay = New-Page 'display' $T.tab_display 0xE7F4
[void](Add-Head $pgDisplay $T.grp_window)
$cWindow = New-Picker @('borderless', 'windowed') @($T.v_borderless, $T.v_windowed) $settings.window_mode
[void](Add-Card $pgDisplay $T.window $T.window_note $cWindow)
# The sizes ocean-bay.exe takes (ocean-bay-game's resolution option): 16:9, then wide and 16:10.
$resSizes = @('3840x2160', '2560x1440', '1920x1080', '1664x936', '1280x720',
    '5120x2160', '3440x1440', '7680x2160', '5120x1440', '3840x2400', '2880x1800', '2560x1600')
$resNote = @{ '3840x2160' = ' (4K)'; '5120x2160' = ' (21:9)'; '3440x1440' = ' (21:9)'; '7680x2160' = ' (32:9)'; '5120x1440' = ' (32:9)'
    '3840x2400' = ' (16:10)'; '2880x1800' = ' (16:10)'; '2560x1600' = ' (16:10)' }
$resLabels = @($T.v_res_default) + @($resSizes | ForEach-Object { ($_ -replace 'x', ' × ') + $resNote[$_] })
$cRes = New-Picker (@('default') + $resSizes) $resLabels $settings.resolution
[void](Add-Card $pgDisplay $T.resolution $T.resolution_note $cRes)
[void](Add-Head $pgDisplay $T.grp_frame)
$cRate = New-Picker @('30', '40', '60', '120', '240') @('30 FPS', '40 FPS', '60 FPS', '120 FPS', '240 FPS') $settings.frame_rate
[void](Add-Card $pgDisplay $T.rate $T.rate_note $cRate)
$cHdr = New-Toggle $settings.hdr
[void](Add-Card $pgDisplay $T.hdr $T.hdr_note $cHdr)
$expBox = New-Object Windows.Forms.Panel
$expBox.BackColor = $UI.Card; $expBox.Size = New-Object Drawing.Size((Px 250), (Px 32))
$expSlider = New-Slider -20 20 0
$expSlider.SetBounds(0, 0, (Px 194), (Px 32))
$expValue = New-Text $expBox '' $FT.Body $UI.Text
$expValue.TextAlign = 'MiddleRight'; $expValue.SetBounds((Px 196), 0, (Px 54), (Px 32))
$expBox.Controls.Add($expSlider)
$expSlider.Tag.OnChange = {
    param($b)
    $expValue.Text = Format-Num ([string]::Format([Globalization.CultureInfo]::InvariantCulture, '{0:+0.0;-0.0;0.0}', ($b.Tag.Value / 10.0)))
    $b.AccessibleDescription = $expValue.Text
}
$itExp = Add-Card $pgDisplay $T.exposure $T.exposure_note $expBox
$expSlider.AccessibleName = $T.exposure
[void](Add-Banner $pgDisplay $T.live_note)

# --- Quality ------------------------------------------------------------------------------------------
$pgQuality = New-Page 'quality' $T.tab_quality 0xE91B
# Presets set the anti-aliasing choices below at once; the one that matches them is marked.
$presetBox = New-Object Windows.Forms.Panel
$presetBox.BackColor = $UI.Page
$presetLabel = New-Text $presetBox $T.presets $FT.Desc $UI.Sub
$presetLabel.TextAlign = 'MiddleLeft'
$presetTiles = @()
$px0 = (Measure-Width $T.presets $FT.Desc) + (Px 10)
$presetLabel.SetBounds(0, 0, $px0, (Px 30))
foreach ($pre in @(@($T.pre_best, 'fsr native', $T.v_fsr_native), @($T.pre_balanced, 'fsr quality', $T.v_fsr_quality), @($T.pre_fps, 'fsr performance', $T.v_fsr_performance))) {
    $b = New-OwnerButton 'tile' $pre[0]
    $b.Tag.Up = $pre[1]
    $b.Size = New-Object Drawing.Size(((Measure-Width $pre[0] $FT.Tile) + (Px 28)), (Px 30))
    $b.Location = New-Object Drawing.Point($px0, 0)
    $px0 += $b.Width + (Px 6)
    $b.AccessibleName = '{0}: {1}' -f $T.presets, $pre[0]
    $tip.SetToolTip($b, ($T.pre_tip -f $pre[2]))
    $b.Add_Click({ Set-Pick $cUp $this.Tag.Up; Set-Pick $cFsrV 'newest'; Set-Pick $cSharp 'default'; Update-Quality })
    $presetBox.Controls.Add($b)
    $presetTiles += $b
}
$presetBox.Size = New-Object Drawing.Size(($px0 - (Px 6)), (Px 30))
[void](Add-Head $pgQuality $T.grp_aa $presetBox)
$upValues = @('fsr native', 'fsr quality', 'fsr balanced', 'fsr performance', 'fsr ultra performance', 'game taa')
$upLabels = @($T.v_fsr_native, $T.v_fsr_quality, $T.v_fsr_balanced, $T.v_fsr_performance, $T.v_fsr_ultra, $T.v_game_taa)
if ($hasNvidia) {
    # DLSS, then DLSS Ray Reconstruction (dlss-rr) at the same render sizes.
    $dlssLabels = @($T.v_dlss_native, $T.v_dlss_quality, $T.v_dlss_balanced, $T.v_dlss_performance, $T.v_dlss_ultra)
    $dlssModes = @('native', 'quality', 'balanced', 'performance', 'ultra performance')
    $upValues = @($dlssModes | ForEach-Object { "dlss $_" }) + @($dlssModes | ForEach-Object { "dlss-rr $_" }) + $upValues
    $upLabels = $dlssLabels + @($dlssLabels | ForEach-Object { $_ -replace '^DLSS', 'DLSS RR' }) + $upLabels
}
$cUp = New-Picker $upValues $upLabels $settings.upscaler
$itUp = Add-Card $pgQuality $T.upscaler $T.upscaler_note $cUp
$cFsrV = New-Picker @('newest', '3.1') @($T.v_newest, 'FSR 3.1') $settings.fsr_version
$itFsrV = Add-Card $pgQuality $T.fsr_version $T.fsr_version_note $cFsrV
$cSharp = New-Picker @('default', 'off', '0.2', '0.4', '0.6', '0.8', '1') `
    @($T.v_sharp_default, $T.v_off_f, (Format-Num '0.2'), (Format-Num '0.4'), (Format-Num '0.6'), (Format-Num '0.8'), ('1 ({0})' -f $T.v_max)) $settings.sharpening
$itSharp = Add-Card $pgQuality $T.sharpening $T.sharpening_note $cSharp
# The menu's generators and counts (FSR makes one picture a frame; DLSS and Skodar on NVIDIA only).
$fgValues = @('off', 'fsr 2x'); $fgLabels = @($T.v_off_f, 'FSR 2×')
$fgGens = @('mvfg'); if ($hasNvidia) { $fgGens += @('dlss', 'skodar') }
foreach ($g in $fgGens) { foreach ($n in 2..6) { $fgValues += "$g ${n}x"; $fgLabels += ('{0} {1}×' -f $g.ToUpperInvariant(), $n) } }
$cFg = New-Picker $fgValues $fgLabels $settings.frame_generation
$itFg = Add-Card $pgQuality $T.framegen $T.framegen_note $cFg
$fsrBanner = Add-Banner $pgQuality ''
[void](Add-Head $pgQuality $T.grp_memory)
$cTex = New-Picker @('full', '1 level down', '2 levels down') @($T.v_full, $T.v_1down, $T.v_2down) $settings.texture_detail
[void](Add-Card $pgQuality $T.texture $T.texture_note $cTex)
$cBudget = New-Picker @('default', '3000', '2500', '2000', '1500') @($T.v_default, '3000 MB', '2500 MB', '2000 MB', '1500 MB') $settings.stream_budget
[void](Add-Card $pgQuality $T.budget $T.budget_note $cBudget)
function Update-Presets {
    $match = (Get-Pick $cFsrV) -eq 'newest' -and (Get-Pick $cSharp) -eq 'default'
    foreach ($b in $presetTiles) { $b.Tag.Selected = $match -and ((Get-Pick $cUp) -eq $b.Tag.Up); $b.Invalidate() }
}
function Update-Quality {
    $fs = Test-Fsr $layer
    $up = Get-Pick $cUp
    $usesFsr = $fs -and ($up -ne 'game taa')
    foreach ($it in $itFsrV, $itSharp, $itFg) {
        $it.Ctl.Enabled = $usesFsr
        if ($usesFsr) { $it.Title.ForeColor = $UI.Text } else { $it.Title.ForeColor = $UI.Dim }
    }
    $hint = ''; $warn = $false
    if (-not $fs) { $hint = $T.no_fsr; $warn = $true }
    elseif ($up -notlike '* native' -and $up -ne 'game taa') { $hint = $T.upscaling_note }
    $fsrBanner.Text.Text = $hint; $fsrBanner.Warn = $warn; $fsrBanner.Hidden = -not $hint
    foreach ($b in $presetTiles) { $b.Enabled = $fs }
    Update-Presets
    if ($pgQuality.Panel.Visible) { Layout-Page $pgQuality }
}
$cUp.Tag.OnChange = { Update-Quality }
$cFsrV.Tag.OnChange = { Update-Presets }
$cSharp.Tag.OnChange = { Update-Presets }

# --- Controls -----------------------------------------------------------------------------------------
$pgControls = New-Page 'controls' $T.tab_controls 0xE962
[void](Add-Head $pgControls $T.grp_input)
$cInput = New-Picker @('auto', 'mnk', 'pad') @($T.v_auto, $T.v_mnk, $T.v_pad) $settings.input
[void](Add-Card $pgControls $T.input $T.input_note $cInput)
$cFirst = New-Toggle $settings.first_person
[void](Add-Card $pgControls $T.first_person $T.first_person_note $cFirst)
[void](Add-Head $pgControls $T.grp_mouse)
$cSens = New-Picker @('0.5', '0.75', '1.0', '1.25', '1.5', '2.0') `
    @((Format-Num '0.5'), (Format-Num '0.75'), ('{0} ({1})' -f (Format-Num '1.0'), $T.v_sens_default), (Format-Num '1.25'), (Format-Num '1.5'), (Format-Num '2.0')) $settings.mouse_sens
[void](Add-Card $pgControls $T.sens '' $cSens)
$cInvert = New-Toggle $settings.invert_y
[void](Add-Card $pgControls $T.invert $T.invert_note $cInvert)
[void](Add-Head $pgControls $T.grp_pad)
$cTrig = New-Toggle $settings.ds_triggers
[void](Add-Card $pgControls $T.triggers $T.triggers_note $cTrig)
[void](Add-Banner $pgControls $T.pad_note)

# --- Advanced -----------------------------------------------------------------------------------------
$pgAdvanced = New-Page 'advanced' $T.tab_advanced 0xE9E9
[void](Add-Head $pgAdvanced $T.grp_debug)
$cPerf = New-Toggle $settings.perf_panel
[void](Add-Card $pgAdvanced $T.perf $T.perf_note $cPerf)
$cMetrics = New-Toggle $settings.metrics
[void](Add-Card $pgAdvanced $T.metrics $T.metrics_note $cMetrics)
[void](Add-Head $pgAdvanced $T.grp_pipelines)
$cWait = New-Picker @('off', '4', '8', '16') @($T.v_off_f, '4 ms', '8 ms', '16 ms') $settings.pipeline_wait
[void](Add-Card $pgAdvanced $T.wait $T.wait_note $cWait)
[void](Add-Head $pgAdvanced $T.grp_extra)
$extraField = New-Field $settings.extra
$extraBox = $extraField.Tag
$extraBox.AccessibleName = $T.extra_title
$itExtra = Add-Card $pgAdvanced $T.extra_title $T.extra $null
$itExtra.Panel.Controls.Add($extraField)
$itExtra.Wide = $true
$itExtra.Arrange = { param($x, $y, $w) $extraField.SetBounds($x, $y, $w, (Px 32)); return (Px 32) }

# --- Game menu ----------------------------------------------------------------------------------------
# Every option of the F10 menu that keeps a value and that the pages above do not set, from
# `ocean-bay settings list` (the menu's own table): what the menu offers, the launcher offers. A change
# is written at once by `ocean-bay settings set`, where the menu keeps it (settings.ini, the menu's own
# file, controls.ini), so the menu in the game shows it and can change it again.
$pgMenu = New-Page 'menu' $T.tab_menu 0xE713
$menuBanner = Add-Banner $pgMenu $T.menu_page_none
# What the pages above set (Get-MenuChoices, Get-Environment, the command line): left out here.
$menuCovered = @('language', 'resolution', 'frame_rate', 'upscaler', 'upscaler_mode', 'upscaler_sharpening', 'exposure',
    'frame_generation', 'frame_generator', 'fullscreen', 'texture_detail', 'first_person',
    'controls', 'prompts', 'ds_triggers', 'perf_overlay', 'sensitivity', 'invert_y', 'stream_budget')
$menuPickers = @{}
# Presets. All three take the choices shared by the two exports a player sent (sacome's low and high,
# whose graphics were the same): render scale 1/1, motion blur off, gamma 30, the title's frame target
# 30, ray-traced shadows of distant lights off. Each then sets the quality rows below to its level, ray
# tracing, and texture detail (the Quality page's picker, written at Play). Frame generation is left
# as it is: the exports' DLSS 3x needs an RTX 50 card or the MFG unlocker.
$menuPresetBase = [ordered]@{ scaling_mode = '1/1'; motion_blur = 'off'; gamma = '30'; desired_fps = '30'; rt_lod_light_shadows = 'off' }
$menuTierRows = @('directional_shadow_quality', 'global_illumination_quality', 'lighting_quality', 'local_shadow_quality',
    'mirror_quality', 'particle_quality', 'reflection_quality', 'volumetrics_quality', 'water_quality', 'tree_quality',
    'decal_quality', 'shadow_soft_shadows')
$menuTiers = [ordered]@{
    low = @{ Name = $T.preset_low; Rt = 'off'; Tex = '2 levels down'; TexName = $T.v_2down }
    medium = @{ Name = $T.preset_medium; Rt = 'reduced'; Tex = '1 level down'; TexName = $T.v_1down }
    high = @{ Name = $T.preset_high; Rt = 'full'; Tex = 'full'; TexName = $T.v_full }
}
function Set-MenuPreset([string]$tier) {
    $pairs = @($menuPresetBase.Keys | ForEach-Object { '{0}={1}' -f $_, $menuPresetBase[$_] })
    $pairs += @($menuTierRows | ForEach-Object { '{0}={1}' -f $_, $tier })
    $pairs += 'ray_tracing=' + $menuTiers[$tier].Rt
    if ($null -eq (Invoke-MenuTool 'set' $pairs)) {
        [void][Windows.Forms.MessageBox]::Show(($T.m_menu_set.Replace('`n', "`n") -f $script:menuWhy), 'OceanBay', 'OK', 'Warning')
        return
    }
    Set-Pick $cTex $menuTiers[$tier].Tex
    Update-MenuPage
}
# Runs `ocean-bay settings <what> "<game exe>" <pairs>`: its output's lines, or $null (and why, in
# $script:menuWhy) when it failed.
function Invoke-MenuTool([string]$what, [string[]]$pairs = @()) {
    $script:menuWhy = ''
    if (-not $layer) { return $null }
    $exe = Join-Path $gameBox.Text.Trim() 'game_scarlett_master.exe'
    if ((Get-GameExe $gameBox.Text.Trim()).State -ne 'ok') { return $null }
    $env:OCEAN_BAY_DATA_DIR = Join-Path $layer.Home 'data'
    $out = [IO.Path]::GetTempFileName(); $err = [IO.Path]::GetTempFileName()
    try {
        $arguments = @('settings', $what, ('"{0}"' -f $exe)) + @($pairs | ForEach-Object { '"{0}"' -f $_ })
        $p = Start-Process -FilePath $layer.Exe -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
        if ($p.ExitCode -ne 0) {
            $script:menuWhy = @(Get-Content -LiteralPath $err | Where-Object { $_ -match 'Error|error' } | Select-Object -Last 3) -join "`n"
            return $null
        }
        return [IO.File]::ReadAllLines($out, [Text.Encoding]::UTF8)
    } finally { Remove-Item -LiteralPath $out, $err -Force -ErrorAction SilentlyContinue }
}
# One row of `settings list`: store, key, page, label, value, value=name|...
function ConvertFrom-MenuRow([string]$line) {
    $f = $line -split "`t"
    if ($f.Count -ne 6) { return $null }
    $values = @(); $names = @()
    foreach ($pair in ($f[5] -split '\|')) { $v, $n = $pair -split '=', 2; $values += $v; $names += $n }
    return @{ Store = $f[0]; Key = $f[1]; Page = $f[2]; Label = $f[3]; Value = $f[4]; Values = $values; Names = $names }
}
# Builds the page the first time the game folder is known; later, the values kept now (F10 in the game
# may have changed them).
function Update-MenuPage {
    $lines = Invoke-MenuTool 'list'
    if ($null -eq $lines) { return }
    $rows = @($lines | ForEach-Object { ConvertFrom-MenuRow $_ } | Where-Object { $_ -and $menuCovered -notcontains $_.Key })
    if ($menuPickers.Count -gt 0) {
        foreach ($r in $rows) { if ($menuPickers.ContainsKey($r.Key)) { Set-Pick $menuPickers[$r.Key] $r.Value } }
        return
    }
    $menuBanner.Text.Text = $T.menu_page_note
    $box = New-Object Windows.Forms.Panel
    $box.BackColor = $UI.Page
    $x = 0
    foreach ($tier in $menuTiers.Keys) {
        $d = $menuTiers[$tier]
        $tb = New-OwnerButton 'tile' $d.Name
        $tb.Tag.Tier = $tier
        $tb.Size = New-Object Drawing.Size(((Measure-Width $d.Name $FT.Tile) + (Px 28)), (Px 30))
        $tb.Location = New-Object Drawing.Point($x, 0)
        $x += $tb.Width + (Px 6)
        $tb.AccessibleName = '{0}: {1}' -f $T.grp_m_presets, $d.Name
        $tip.SetToolTip($tb, ($T.preset_tip -f $d.Name.ToLowerInvariant(), $d.Rt, $d.TexName.ToLowerInvariant()))
        $tb.Add_Click({ Set-MenuPreset $this.Tag.Tier })
        $box.Controls.Add($tb)
    }
    $box.Size = New-Object Drawing.Size(($x - (Px 6)), (Px 30))
    [void](Add-Head $pgMenu $T.grp_m_presets $box)
    foreach ($group in @(@('picture', $T.grp_m_picture), @('start', $T.grp_m_start), @('untested', $T.grp_m_untested))) {
        $in = @($rows | Where-Object { $_.Page -eq $group[0] })
        if (-not $in) { continue }
        [void](Add-Head $pgMenu $group[1])
        foreach ($r in $in) {
            $c = New-Picker $r.Values $r.Names $r.Value
            $c.Tag.Key = $r.Key; $c.Tag.Kept = $r.Value
            $c.Tag.OnChange = {
                param($b)
                $to = Get-Pick $b
                if ($null -eq (Invoke-MenuTool 'set' @(('{0}={1}' -f $b.Tag.Key, $to)))) {
                    [void][Windows.Forms.MessageBox]::Show(($T.m_menu_set.Replace('`n', "`n") -f $script:menuWhy), 'OceanBay', 'OK', 'Warning')
                    Set-Pick $b $b.Tag.Kept
                    return
                }
                $b.Tag.Kept = $to
            }
            $menuPickers[$r.Key] = $c
            [void](Add-Card $pgMenu $r.Label ('{0} ({1})' -f $r.Label, $r.Key) $c)
        }
    }
    if ($pgMenu.Panel.Visible) { Layout-Page $pgMenu }
}

# --- Tools --------------------------------------------------------------------------------------------
$pgTools = New-Page 'tools' $T.tab_tools 0xE90F
function Need-Layer { if (-not $layer) { [void][Windows.Forms.MessageBox]::Show($T.m_no_layer, 'OceanBay', 'OK', 'Warning'); return $false } return $true }
$toolButtons = @()
function Add-Tool([string]$title, [string]$note, [string]$button, [scriptblock]$onClick) {
    $b = New-OwnerButton 'secondary' $button
    $b.Height = Px 32
    $b.Add_Click($onClick)
    $script:toolButtons += $b
    [void](Add-Card $pgTools $title $note $b)
    $b.AccessibleName = '{0}: {1}' -f $title, $button
}
[void](Add-Head $pgTools $T.grp_files)
Add-Tool $T.t_logs $T.t_logs_note $T.b_open {
    if (Need-Layer) { $d = Join-Path $layer.Home 'logs'; New-Item -ItemType Directory -Force $d | Out-Null; Start-Process explorer.exe $d }
}
Add-Tool $T.t_zip $T.t_zip_note $T.b_zip {
    if (-not (Need-Layer)) { return }
    $env:OCEAN_BAY_DATA_DIR = Join-Path $layer.Home 'data'
    Start-Process -FilePath $layer.Exe -ArgumentList 'ziplogs' -WorkingDirectory $layer.Home -WindowStyle Hidden -Wait
    $zip = Get-ChildItem -LiteralPath (Join-Path $layer.Home 'logs') -Filter '*.zip' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($zip) { Start-Process explorer.exe ('/select,"{0}"' -f $zip.FullName) }
    else { [void][Windows.Forms.MessageBox]::Show($T.m_no_zip, 'OceanBay', 'OK', 'Information') }
}
Add-Tool $T.t_saves $T.t_saves_note $T.b_open {
    if (Need-Layer) { $d = Join-Path $layer.Home 'data'; New-Item -ItemType Directory -Force $d | Out-Null; Start-Process explorer.exe $d }
}
# `ocean-bay.exe save <what> <the game's exe> ...`: what it printed, or $null with its error shown.
function Invoke-Save([string[]]$what) {
    if (-not (Need-Layer)) { return $null }
    $exe = Join-Path $gameBox.Text.Trim() 'game_scarlett_master.exe'
    if (-not (Test-Path -LiteralPath $exe)) { [void][Windows.Forms.MessageBox]::Show($T.m_need_game, 'OceanBay', 'OK', 'Warning'); return $null }
    $env:OCEAN_BAY_DATA_DIR = Join-Path $layer.Home 'data'
    $out = [IO.Path]::GetTempFileName(); $err = [IO.Path]::GetTempFileName()
    try {
        $arguments = @('save', $what[0], ('"{0}"' -f $exe)) + @($what | Select-Object -Skip 1 | ForEach-Object { '"{0}"' -f $_ })
        $p = Start-Process -FilePath $layer.Exe -ArgumentList $arguments -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
        $said = ([IO.File]::ReadAllText($out)).Trim()
        if ($p.ExitCode -ne 0) {
            $why = @(Get-Content -LiteralPath $err | Where-Object { $_ -match 'Error|error' } | Select-Object -Last 3) -join "`n"
            [void][Windows.Forms.MessageBox]::Show(($T.m_save_failed.Replace('`n', "`n") -f $why), 'OceanBay', 'OK', 'Warning')
            return $null
        }
        return $said
    } finally { Remove-Item -LiteralPath $out, $err -Force -ErrorAction SilentlyContinue }
}
Add-Tool $T.t_export $T.t_export_note $T.b_export {
    $said = Invoke-Save @('export')
    if ($null -ne $said) { [void][Windows.Forms.MessageBox]::Show($said, 'OceanBay', 'OK', 'Information') }
}
Add-Tool $T.t_import $T.t_import_note $T.b_import {
    $saves = Join-Path $gameBox.Text.Trim() 'Saves'
    $d = New-Object Windows.Forms.OpenFileDialog
    $d.Filter = 'zip|*.zip'
    if (Test-Path -LiteralPath $saves) { $d.InitialDirectory = $saves }
    if ($d.ShowDialog($form) -ne 'OK') { return }
    $said = Invoke-Save @('import', [IO.Path]::GetFileName($d.FileName))
    if ($null -ne $said) { [void][Windows.Forms.MessageBox]::Show($said, 'OceanBay', 'OK', 'Information') }
}
Add-Tool $T.t_cache $T.t_cache_note $T.b_clear {
    if (-not (Need-Layer)) { return }
    if (Get-Process ocean-bay -ErrorAction SilentlyContinue) {
        [void][Windows.Forms.MessageBox]::Show($T.m_close_game, 'OceanBay', 'OK', 'Warning'); return
    }
    $d = Join-Path $layer.Home 'cache'
    $answer = [Windows.Forms.MessageBox]::Show(($T.m_clear -f (Get-FolderMb $d)), 'OceanBay', 'YesNo', 'Question')
    if ($answer -eq 'Yes') {
        Get-ChildItem -LiteralPath $d -Force -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
        Update-Status -Cache
    }
}
[void](Add-Head $pgTools $T.grp_launcher)
Add-Tool $T.t_reset $T.t_reset_note $T.b_reset {
    if ([Windows.Forms.MessageBox]::Show($T.m_reset, 'OceanBay', 'YesNo', 'Question') -ne 'Yes') { return }
    $d = [ordered]@{}
    foreach ($k in $defaults.Keys) { $d[$k] = $defaults[$k] }
    $d.game_dir = $gameBox.Text.Trim()
    Apply-Settings $d
}
Add-Tool $T.t_page $T.t_page_note $T.b_open { Start-Process $repoUrl }
# Updates: the release folder only (bin\ocean-bay.exe beside the launcher).
$packagedRoot = Test-Path -LiteralPath (Join-Path $root 'bin\ocean-bay.exe')
$script:latest = $null
$updButton = New-OwnerButton 'secondary' $T.b_check
$updButton.Height = Px 32
$updCard = Add-Card $pgTools $T.t_update ($T.upd_current -f $version) $updButton
$script:toolButtons += $updButton
function Set-UpdateNote([string]$text) {
    $updCard.Help = ($T.upd_current -f $version) + $text; if ($help) { $help.Invalidate() }
}
# The check: GitHub's answer awaited by a timer, the window never held.
$script:updateTask = $null
function Start-UpdateCheck {
    if (-not $packagedRoot) { Set-UpdateNote $T.upd_dev; $updButton.Enabled = $false; return }
    Set-UpdateNote $T.upd_checking
    try {
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        Add-Type -AssemblyName System.Net.Http
        $client = New-Object Net.Http.HttpClient
        $client.Timeout = [TimeSpan]::FromSeconds(10)
        $client.DefaultRequestHeaders.Add('User-Agent', 'OceanBay-launcher')
        $script:updateTask = $client.GetStringAsync($releaseApi)
        $updTimer.Start()
    } catch { Set-UpdateNote ($T.upd_failed -f $_.Exception.Message) }
}
$updTimer = New-Object Windows.Forms.Timer
$updTimer.Interval = 250
$updTimer.Add_Tick({
    # (Not $t: names ignore case, and $t is the text table $T.)
    $task = $script:updateTask
    if (-not $task -or -not $task.IsCompleted) { return }
    $updTimer.Stop(); $script:updateTask = $null
    if ($task.IsFaulted -or $task.IsCanceled) {
        $why = if ($task.Exception) { $task.Exception.GetBaseException().Message } else { 'timeout' }
        Set-UpdateNote ($T.upd_failed -f $why); return
    }
    try { $script:latest = Read-LatestRelease $task.Result } catch { $script:latest = $null }
    $mine = ConvertTo-ReleaseVersion $version
    if ($script:latest -and $mine -and $script:latest.Version -gt $mine) {
        Set-UpdateNote ($T.upd_new -f $script:latest.Version)
        $updButton.Text = $T.b_update -f $script:latest.Version
        $updButton.Width = [math]::Max($updButton.Width, (Measure-Width $updButton.Text $FT.Body) + (Px 36))
        $subtitle.Text = ('v{0}  ·  {1}' -f $version, ($T.upd_banner -f $script:latest.Version))
        $subtitle.ForeColor = $UI.Accent
        $homeUpd.Title.Text = $T.home_upd -f $script:latest.Version
        $homeUpdButton.Text = $T.b_update -f $script:latest.Version
        $homeUpdButton.Width = (Measure-Width $homeUpdButton.Text $FT.Body) + (Px 36)
        $homeUpd.Hidden = $false
        Layout-Page $pgGame
    } else {
        Set-UpdateNote $T.upd_latest
    }
})
$onUpdate = {
    $mine = ConvertTo-ReleaseVersion $version
    if (-not ($script:latest -and $mine -and $script:latest.Version -gt $mine)) { Start-UpdateCheck; return }
    $mb = [math]::Max(1, [math]::Round($script:latest.Bytes / 1MB))
    if ([Windows.Forms.MessageBox]::Show(($T.m_update -f $version, $script:latest.Version, $mb).Replace('`n', "`n"), 'OceanBay', 'YesNo', 'Question') -ne 'Yes') { return }
    $form.Cursor = [Windows.Forms.Cursors]::WaitCursor
    $why = Install-Update $script:latest
    $form.Cursor = [Windows.Forms.Cursors]::Default
    if ($why) { [void][Windows.Forms.MessageBox]::Show(($T.m_update_bad -f $why), 'OceanBay', 'OK', 'Warning'); return }
    [void][Windows.Forms.MessageBox]::Show(($T.m_update_done -f $script:latest.Version), 'OceanBay', 'OK', 'Information')
    Collect-Settings; Write-Settings $settings
    Start-Process -FilePath (Join-Path $root 'OceanBay.cmd') -WorkingDirectory $root
    $form.Close()
}
$updButton.Add_Click($onUpdate)
$homeUpdButton.Add_Click($onUpdate)
$tw = Px 120
foreach ($b in $toolButtons) { $tw = [math]::Max($tw, (Measure-Width $b.Text $FT.Body) + (Px 36)) }
foreach ($b in $toolButtons) { $b.Width = $tw }

# --- Achievements: the game's 55 with their pictures (the folder `achievements` beside the
# launcher, or the repository's assets). What is unlocked comes from what the layer recorded
# for this game (data\<title id>\achievements.txt: id, percent, time). The page draws itself:
# opening it, the rows arrive one after the other and the bar fills as the count runs up. ------
$pgAch = New-Page 'achievements' $T.tab_ach 0xE734
$achDir = Join-Path $root 'achievements'
if (-not (Test-Path -LiteralPath (Join-Path $achDir 'achievements.txt'))) { $achDir = Join-Path (Split-Path -Parent $root) 'assets\achievements' }
$script:ach = @{
    Rows = @(); Icons = @(); Gray = @(); Scroll = 0; Hot = 0; More = 0; Drag = $false
    Clock = (New-Object Diagnostics.Stopwatch); RowH = (Px 66); HeadH = (Px 78)
}
function Ease([double]$v) { $v = [math]::Max(0.0, [math]::Min(1.0, $v)); return 1 - [math]::Pow(1 - $v, 3) }

function Get-Achievements {
    $rows = @(); $script:ach.More = 0
    $table = Join-Path $achDir 'achievements.txt'
    if (-not (Test-Path -LiteralPath $table)) { return $rows }
    $done = @{}
    $id = Get-TitleId $gameBox.Text.Trim()
    if ($layer -and $id) {
        $state = Join-Path $layer.Home ('data\{0}\achievements.txt' -f $id)
        if (Test-Path -LiteralPath $state) {
            foreach ($l in Get-Content -LiteralPath $state -Encoding UTF8) {
                $c = $l -split "`t"
                if ($c.Count -ge 3) { $done[$c[0]] = @([int]$c[1], [int64]$c[2]) }
            }
        }
    }
    $at = 0
    foreach ($l in Get-Content -LiteralPath $table -Encoding UTF8) {
        $c = $l -split "`t"
        if ($c.Count -lt 2) { continue }
        $r = @{ At = $at; Name = $c[1]; About = ''; Tier = ''; Score = ''; Percent = 0; When = [int64]0 }
        if ($c.Count -gt 2) { $r.About = $c[2] }
        if ($c.Count -gt 3) { $r.Tier = $c[3] }
        if ($c.Count -gt 4) { $r.Score = $c[4] }
        # (A line whose id no unlock has shown yet, `-`, cannot be matched to the record.)
        if ($c[0] -ne '-' -and $done.ContainsKey($c[0])) { $r.Percent = $done[$c[0]][0]; $r.When = $done[$c[0]][1]; $done.Remove($c[0]) }
        $rows += $r; $at++
    }
    # Unlocked, but the table does not say yet which of its lines the id is.
    foreach ($k in $done.Keys) { if ($done[$k][0] -ge 100) { $script:ach.More++ } }
    return $rows
}
# Each picture at the size drawn, and a grey, faint copy for what is still locked.
function Load-AchIcons {
    if ($script:ach.Icons.Count -gt 0) { return }
    $size = Px 48
    $m = New-Object Drawing.Imaging.ColorMatrix
    $m.Matrix00 = 0.30; $m.Matrix01 = 0.30; $m.Matrix02 = 0.30
    $m.Matrix10 = 0.59; $m.Matrix11 = 0.59; $m.Matrix12 = 0.59
    $m.Matrix20 = 0.11; $m.Matrix21 = 0.11; $m.Matrix22 = 0.11
    $m.Matrix33 = 0.5
    $attrs = New-Object Drawing.Imaging.ImageAttributes
    $attrs.SetColorMatrix($m)
    $rect = New-Object Drawing.Rectangle(0, 0, $size, $size)
    $icons = @(); $gray = @()
    for ($i = 1; $i -le $script:ach.Rows.Count; $i++) {
        $a = $null; $b = $null
        $file = Join-Path $achDir ('icons\{0:00}.png' -f $i)
        if (Test-Path -LiteralPath $file) {
            try {
                $src = [Drawing.Image]::FromFile($file)
                $a = New-Object Drawing.Bitmap($size, $size); $g = [Drawing.Graphics]::FromImage($a)
                $g.InterpolationMode = 'HighQualityBicubic'; $g.DrawImage($src, $rect); $g.Dispose()
                $src.Dispose()
                $b = New-Object Drawing.Bitmap($size, $size); $g = [Drawing.Graphics]::FromImage($b)
                $g.DrawImage($a, $rect, 0, 0, $size, $size, [Drawing.GraphicsUnit]::Pixel, $attrs); $g.Dispose()
            } catch { $a = $null; $b = $null }
        }
        $icons += $a; $gray += $b
    }
    $attrs.Dispose()
    $script:ach.Icons = $icons; $script:ach.Gray = $gray
}
function Get-AchState($r) {
    if ($r.Percent -ge 100) { return $T.ach_unlocked }
    if ($r.Percent -gt 0) { return '{0} %' -f $r.Percent }
    return $T.ach_locked
}
function Get-AchHelp {
    $a = $script:ach
    if ($a.Rows.Count -eq 0) { return @{ Title = $T.tab_ach; Text = $T.ach_note; Options = $null; Index = -1 } }
    $r = $a.Rows[[math]::Max(0, [math]::Min($a.Hot, $a.Rows.Count - 1))]
    $state = Get-AchState $r
    if ($r.Percent -ge 100 -and $r.When -gt 0) { $state += '  ' + ([DateTimeOffset]::FromUnixTimeSeconds($r.When)).LocalDateTime.ToString('g') }
    $kind = (@($r.Tier, $r.Score) | Where-Object { $_ }) -join '  ·  '
    $text = $r.About + "`n`n" + $state
    if ($kind) { $text += "`n" + $kind }
    return @{ Title = $r.Name; Text = $text + "`n`n" + $T.ach_note; Options = $null; Index = -1 }
}

$achView = New-Object Windows.Forms.Panel
$achView.BackColor = $UI.Page
Set-Buffered $achView
$pgAch.Panel.Controls.Add($achView)
$pgAch.Panel.Add_Resize({ $achView.SetBounds(0, 0, $this.ClientSize.Width, $this.ClientSize.Height) })
$achTimer = New-Object Windows.Forms.Timer
$achTimer.Interval = 15
$achTimer.Add_Tick({
    if ($script:ach.Clock.ElapsedMilliseconds -gt 1300) { $achTimer.Stop(); $script:ach.Clock.Stop() }
    $achView.Invalidate()
})
function Start-AchShow {
    $a = $script:ach
    $a.Rows = @(Get-Achievements)
    Load-AchIcons
    $a.Scroll = 0; $a.Hot = 0
    $achView.SetBounds(0, 0, $pgAch.Panel.ClientSize.Width, $pgAch.Panel.ClientSize.Height)
    $a.Clock.Restart(); $achTimer.Start()
    $achView.Invalidate()
}
function Get-AchMaxScroll { return [math]::Max(0, $script:ach.Rows.Count * $script:ach.RowH - ($achView.ClientSize.Height - $script:ach.HeadH)) }
function Set-AchScroll([double]$v) {
    $script:ach.Scroll = [int][math]::Max(0, [math]::Min((Get-AchMaxScroll), $v))
    $achView.Invalidate()
}
function Set-AchHot([int]$i, [bool]$show) {
    $a = $script:ach
    if ($a.Rows.Count -eq 0) { return }
    $i = [math]::Max(0, [math]::Min($a.Rows.Count - 1, $i))
    if ($show) {
        $view = $achView.ClientSize.Height - $a.HeadH
        if ($i * $a.RowH -lt $a.Scroll) { Set-AchScroll ($i * $a.RowH) }
        elseif (($i + 1) * $a.RowH -gt $a.Scroll + $view) { Set-AchScroll (($i + 1) * $a.RowH - $view) }
    }
    if ($i -ne $a.Hot) { $a.Hot = $i; $achView.Invalidate(); $help.Invalidate() }
}
function Move-AchBar([int]$y) {
    $view = [math]::Max(1, $achView.ClientSize.Height - $script:ach.HeadH)
    Set-AchScroll ((Get-AchMaxScroll) * ($y - $script:ach.HeadH) / [double]$view)
}
$achView.Add_MouseEnter({ [void]$this.Focus() })
$achView.Add_MouseWheel({ Set-AchScroll ($script:ach.Scroll - $_.Delta / 120.0 * $script:ach.RowH) })
$achView.Add_MouseDown({ if ($_.X -ge $this.ClientSize.Width - (Px 24)) { $script:ach.Drag = $true; Move-AchBar $_.Y } })
$achView.Add_MouseUp({ $script:ach.Drag = $false })
$achView.Add_MouseMove({
    $a = $script:ach
    if ($a.Drag) { Move-AchBar $_.Y }
    elseif ($_.Y -ge $a.HeadH -and $_.X -lt $this.ClientSize.Width - (Px 24)) { Set-AchHot ([int][math]::Floor(($_.Y - $a.HeadH + $a.Scroll) / $a.RowH)) $false }
})
$achView.Add_PreviewKeyDown({ if (@('Up', 'Down') -contains [string]$_.KeyCode) { $_.IsInputKey = $true } })
$achView.Add_KeyDown({
    $a = $script:ach
    if ($_.Control) { return }
    $page = [math]::Max(1, [int](($this.ClientSize.Height - $a.HeadH) / $a.RowH) - 1)
    switch ([string]$_.KeyCode) {
        'Up' { Set-AchHot ($a.Hot - 1) $true } 'Down' { Set-AchHot ($a.Hot + 1) $true }
        'PageUp' { Set-AchHot ($a.Hot - $page) $true } 'Prior' { Set-AchHot ($a.Hot - $page) $true }
        'PageDown' { Set-AchHot ($a.Hot + $page) $true } 'Next' { Set-AchHot ($a.Hot + $page) $true }
        'Home' { Set-AchHot 0 $true } 'End' { Set-AchHot ($a.Rows.Count - 1) $true }
        default { return }
    }
    $_.Handled = $true
})
$achView.Add_Paint({
    param($s, $e)
    $g = $e.Graphics; $g.Clear($UI.Page)
    $a = $script:ach; $w = $s.ClientSize.Width; $h = $s.ClientSize.Height
    # (Not opening: everything is in its place.)
    # (`$ms`, not `$t`: names are not case-sensitive, and `$T` is the texts.)
    $ms = 100000; if ($a.Clock.IsRunning) { $ms = $a.Clock.ElapsedMilliseconds }
    $n = $a.Rows.Count
    $x = Px 24; $rw = $w - 2 * $x - (Px 14); $top = $a.HeadH; $rh = $a.RowH
    $first = [int][math]::Floor($a.Scroll / $rh)
    for ($i = $first; $i -lt $n; $i++) {
        $y = $top + $i * $rh - $a.Scroll
        if ($y -ge $h) { break }
        # A row arrives from the right, clearing as it comes; each a moment after the one above.
        $p = Ease (($ms - 120 - [math]::Min($i, 14) * 35) / 260.0)
        if ($p -le 0) { continue }
        $r = $a.Rows[$i]; $on = $r.Percent -ge 100; $picked = $i -eq $a.Hot
        $rx = $x + [int]((1 - $p) * (Px 36))
        if ($picked) {
            $rect = New-Object Drawing.Rectangle($rx, $y, $rw, ($rh - 1))
            $br = New-Object Drawing.Drawing2D.LinearGradientBrush($rect, $UI.Ivory, $UI.Lilac, [single]0)
            $br.WrapMode = 'TileFlipX'
            $g.FillRectangle($br, $rect); $br.Dispose()
        } else {
            $pen = New-Object Drawing.Pen($UI.CardLine); $g.DrawLine($pen, $rx, ($y + $rh - 1), ($rx + $rw), ($y + $rh - 1)); $pen.Dispose()
        }
        $is = Px 48
        $img = $null
        if ($i -lt $a.Icons.Count) { if ($on) { $img = $a.Icons[$i] } else { $img = $a.Gray[$i] } }
        if ($img) { $g.DrawImageUnscaled($img, ($rx + (Px 10)), ($y + [int](($rh - $is) / 2))) }
        $fg = $UI.Dim; $sub = $UI.Off; $mark = $UI.Dim
        if ($on) { $fg = $UI.Text; $sub = $UI.Sub; $mark = $UI.Accent }
        if ($picked) { $fg = $UI.Ink; $sub = (Rgb 96 56 110); $mark = $UI.Ink }
        $tx = $rx + (Px 72); $sw = Px 150; $tw = $rw - (Px 72) - $sw - (Px 24)
        Draw-Text $g $r.Name $FT.Title $tx ($y + (Px 11)) $tw (Px 22) $fg $tfLine
        Draw-Text $g $r.About $FT.Desc $tx ($y + (Px 34)) $tw (Px 20) $sub $tfLine
        $kind = (@($r.Tier, $r.Score) | Where-Object { $_ }) -join '  ·  '
        Draw-Text $g (Get-AchState $r) $FT.Body ($rx + $rw - $sw - (Px 12)) ($y + (Px 11)) $sw (Px 22) $mark $tfRight
        Draw-Text $g $kind $FT.Desc ($rx + $rw - $sw - (Px 12)) ($y + (Px 34)) $sw (Px 20) $sub $tfRight
        if ($p -lt 1) {
            $br = New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb([int](255 * (1 - $p)), $UI.Page))
            $g.FillRectangle($br, $x, $y, ($w - $x), $rh); $br.Dispose()
        }
    }
    # The head, over whatever row is scrolled under it: how many are unlocked, the count running
    # up as the bar fills.
    $br = New-Object Drawing.SolidBrush($UI.Page); $g.FillRectangle($br, 0, 0, $w, $top); $br.Dispose()
    $got = $a.More; $score = 0
    foreach ($r in $a.Rows) { if ($r.Percent -ge 100) { $got++; if ($r.Score -match '^(\d+)G$') { $score += [int]$Matches[1] } } }
    $fill = Ease ($ms / 800.0)
    Draw-Text $g $T.tab_ach.ToUpperInvariant() $FT.Play $x (Px 8) $rw (Px 34) $UI.Text $tfLine
    $count = $T.ach_count -f ([int][math]::Round($got * $fill)), $n
    if ($score -gt 0) { $count += '  ·  {0}G' -f ([int][math]::Round($score * $fill)) }
    if ($a.More -gt 0) { $count += '  ·  ' + ($T.ach_more -f $a.More) }
    Draw-Text $g $count $FT.Body $x (Px 8) $rw (Px 34) $UI.Sub $tfRight
    $by = Px 50; $bh = Px 8
    Draw-Round $g $UI.Field $noColor $x $by $rw $bh ($bh / 2)
    if ($n -gt 0 -and $got -gt 0) { Draw-Round $g $UI.Accent $noColor $x $by ([math]::Max($bh, $rw * ($got / [double]$n) * $fill)) $bh ($bh / 2) }
    # The bar at the right, as the menu's: where the rows shown are in the list.
    $max = Get-AchMaxScroll
    if ($max -gt 0) {
        $sx = $w - (Px 18); $sh = $h - $top - (Px 8)
        $br = New-Object Drawing.SolidBrush([Drawing.Color]::FromArgb(46, 255, 255, 255)); $g.FillRectangle($br, $sx, $top, (Px 6), $sh); $br.Dispose()
        $th = [math]::Max((Px 30), [int]($sh * ($h - $top) / [double]($n * $rh)))
        $br = New-Object Drawing.SolidBrush($UI.White); $g.FillRectangle($br, $sx, ($top + [int](($sh - $th) * ($a.Scroll / [double]$max))), (Px 6), $th); $br.Dispose()
    }
})

# --- the page list ------------------------------------------------------------------------------------
for ($i = 0; $i -lt $pages.Count; $i++) {
    $pg = $pages[$i]
    $b = New-OwnerButton 'nav' $pg.Name
    $b.Tag.Icon = $pg.Icon; $b.Tag.Hint = 'Ctrl+{0}' -f ($i + 1); $b.Tag.Index = $i
    $b.AccessibleRole = 'PageTab'
    $tip.SetToolTip($b, ($T.nav_tip -f ($i + 1)))
    $b.Add_Click({ Select-Page $this.Tag.Index })
    # Arrow keys move along the list (only the chosen page is a Tab stop, as with tabs).
    $b.Add_GotFocus({ if ([Windows.Forms.Control]::MouseButtons -eq 'None' -and $script:shown) { Select-Page $this.Tag.Index } })
    $nav.Controls.Add($b)
    $pg.Nav = $b
}
Place-Tabs

# --- bottom bar ---------------------------------------------------------------------------------------
$cClose = New-Toggle $settings.close_on_play $T.close_on_play
$cClose.AccessibleName = $T.close_on_play
$play = New-OwnerButton 'primary' $T.play
$play.Font = $FT.Play
$play.Size = New-Object Drawing.Size([math]::Max((Px 210), (Measure-Width $T.play $FT.Play) + (Px 90)), (Px 48))
$play.Enabled = [bool]$layer
$play.AccessibleName = $T.play; $play.AccessibleDescription = $T.play_tip
$tip.SetToolTip($play, $T.play_tip)
$form.AcceptButton = $play
$keycap = New-Object Windows.Forms.Panel
$keycap.BackColor = $UI.Base
$keycap.Size = New-Object Drawing.Size(((Measure-Width 'Enter' $FT.Small) + (Px 16)), (Px 22))
$keycap.Add_Paint({ param($s, $e) $e.Graphics.Clear($UI.Base); Draw-Round $e.Graphics $noColor $UI.FieldLine 0 0 $s.Width $s.Height (Px 4); Draw-Text $e.Graphics 'Enter' $FT.Small 0 0 $s.Width $s.Height $UI.Sub $tfCenter })
$tip.SetToolTip($keycap, $T.play_tip)
$footer.Controls.AddRange(@($cClose, $keycap, $play))
$footer.Add_Resize({
    $h = $this.Height
    $play.Location = New-Object Drawing.Point(($this.Width - (Px 24) - $play.Width), [int](($h - $play.Height) / 2))
    $keycap.Location = New-Object Drawing.Point(($play.Left - (Px 12) - $keycap.Width), [int](($h - $keycap.Height) / 2))
    # In line with the pages' cards; in a narrow window further left, without the Enter key cap.
    $x = Px 24
    if ($x + $cClose.Width + (Px 16) -gt $keycap.Left) { $x = Px 20 }
    $keycap.Visible = $x + $cClose.Width + (Px 16) -le $keycap.Left
    $cClose.Location = New-Object Drawing.Point($x, [int](($h - $cClose.Height) / 2))
})

# Docking: the last added is placed first (header, its stripe, the bottom bar, the tabs, the help, the pages).
$form.Controls.Add($content)
$form.Controls.Add($help)
$form.Controls.Add($nav)
$form.Controls.Add($footer)
$form.Controls.Add($stripe)
$form.Controls.Add($header)
$nav.TabIndex = 0; $content.TabIndex = 1; $footer.TabIndex = 2; $header.TabIndex = 3

# Ctrl+1..6 open a page, Ctrl+PgUp / Ctrl+PgDn the one before / after.
$form.Add_KeyDown({
    if (-not $_.Control -or $_.Alt) { return }
    $k = [int]$_.KeyCode
    $n = $pages.Count; $to = -1
    if ($k -ge 49 -and $k -lt 49 + $n) { $to = $k - 49 }
    elseif ($k -ge 97 -and $k -lt 97 + $n) { $to = $k - 97 }
    elseif ($_.KeyCode -eq 'Next') { $to = ($script:pageIndex + 1) % $n }
    elseif ($_.KeyCode -eq 'Prior') { $to = ($script:pageIndex + $n - 1) % $n }
    if ($to -ge 0) { Select-Page $to; $_.Handled = $true; $_.SuppressKeyPress = $true }
})

function OnOff([bool]$b) { if ($b) { return 'on' } return 'off' }
function Collect-Settings {
    $settings.ui_language = Get-Pick $langPick
    $settings.game_dir = $gameBox.Text.Trim()
    $settings.console = Get-Pick $cConsole
    $settings.language = Get-Pick $cLanguage
    $settings.skip_intro = OnOff $cSkip.Checked
    $settings.window_mode = Get-Pick $cWindow
    $settings.resolution = Get-Pick $cRes
    $settings.frame_rate = Get-Pick $cRate
    $settings.hdr = OnOff $cHdr.Checked
    $settings.exposure = ($expSlider.Tag.Value / 10.0).ToString('0.0', [Globalization.CultureInfo]::InvariantCulture)
    if ($settings.exposure -eq '0.0') { $settings.exposure = '0' }
    $settings.upscaler = Get-Pick $cUp
    $settings.fsr_version = Get-Pick $cFsrV
    $settings.sharpening = Get-Pick $cSharp
    $settings.frame_generation = Get-Pick $cFg
    $settings.texture_detail = Get-Pick $cTex
    $settings.stream_budget = Get-Pick $cBudget
    $settings.input = Get-Pick $cInput
    $settings.mouse_sens = Get-Pick $cSens
    $settings.invert_y = OnOff $cInvert.Checked
    $settings.prompts = Get-Pick $cPrompts
    $settings.ds_triggers = OnOff $cTrig.Checked
    $settings.first_person = OnOff $cFirst.Checked
    $settings.perf_panel = OnOff $cPerf.Checked
    $settings.metrics = OnOff $cMetrics.Checked
    $settings.pipeline_wait = Get-Pick $cWait
    $settings.extra = $extraBox.Text.Trim()
    $settings.close_on_play = OnOff $cClose.Checked
    $settings.last_tab = $pages[$script:pageIndex].Id
}
# Every control from a settings table (at the start, and for Reset).
function Apply-Settings($s) {
    $gameBox.Text = $s.game_dir
    Set-Pick $cConsole $s.console; Set-Pick $cLanguage $s.language; Set-Pick $cPrompts $s.prompts
    $cSkip.Checked = $s.skip_intro -eq 'on'
    Set-Pick $cWindow $s.window_mode; Set-Pick $cRes $s.resolution
    Set-Pick $cRate $s.frame_rate
    $cHdr.Checked = $s.hdr -eq 'on'
    Set-SliderValue $expSlider ([int]([double]::Parse($s.exposure, [Globalization.CultureInfo]::InvariantCulture) * 10))
    Set-Pick $cUp $s.upscaler; Set-Pick $cFsrV $s.fsr_version; Set-Pick $cSharp $s.sharpening; Set-Pick $cFg $s.frame_generation
    Set-Pick $cTex $s.texture_detail; Set-Pick $cBudget $s.stream_budget
    Set-Pick $cInput $s.input
    Set-Pick $cSens $s.mouse_sens
    $cInvert.Checked = $s.invert_y -eq 'on'
    $cTrig.Checked = $s.ds_triggers -eq 'on'
    $cFirst.Checked = $s.first_person -eq 'on'
    $cPerf.Checked = $s.perf_panel -eq 'on'
    $cMetrics.Checked = $s.metrics -eq 'on'
    Set-Pick $cWait $s.pipeline_wait
    $extraBox.Text = $s.extra
    $cClose.Checked = $s.close_on_play -eq 'on'
    Update-Status
    Update-Quality
}

$play.Add_Click({
    $ge = Get-GameExe $gameBox.Text.Trim()
    if ($ge.State -ne 'ok') {
        Select-Page 0
        $m = switch ($ge.State) { 'empty' { $T.m_game_empty -f (Format-Bytes $ge.Bytes) } 'cloud' { $T.m_game_cloud } default { $T.m_folder } }
        [void][Windows.Forms.MessageBox]::Show($m, 'OceanBay', 'OK', 'Warning')
        return
    }
    $memory = Get-MemoryWarning
    if ($memory -and [Windows.Forms.MessageBox]::Show($memory.Replace('`n', "`n"), 'OceanBay', 'YesNo', 'Warning') -ne 'Yes') { return }
    if (-not (Test-Agility $layer)) {
        Select-Page 0
        if ([Windows.Forms.MessageBox]::Show($T.m_agility, 'OceanBay', 'YesNo', 'Warning') -ne 'Yes') { return }
    }
    if (Get-Process ocean-bay -ErrorAction SilentlyContinue) {
        if ([Windows.Forms.MessageBox]::Show($T.m_running, 'OceanBay', 'YesNo', 'Warning') -ne 'Yes') { return }
    }
    Set-NvShaderHeap $layer
    Collect-Settings
    Write-Settings $settings
    try {
        Start-Layer $settings $layer
        if ($cClose.Checked) { $form.Close() }
    } catch {
        [void][Windows.Forms.MessageBox]::Show(($T.m_failed -f $_.Exception.Message), 'OceanBay', 'OK', 'Error')
    }
})

# A new language: the choices are kept and the window is made again in it.
$script:reopen = $false
$langPick.Tag.OnChange = {
    if ((Get-Pick $langPick) -ne $settings.ui_language) { $script:reopen = $true; $form.Close() }
}

$form.Add_FormClosing({ Collect-Settings; Write-Settings $settings })
$form.Add_Shown({
    $hw = Get-Hardware
    $recoCard.Help = $T.reco_note -f $hw.Gpu, ([math]::Round($hw.VramGb)), $hw.ScreenW, $hw.ScreenH, $hw.Hz, ([math]::Round($hw.RamGb))
    Layout-Page $pgGame
    if ($firstOpen) { Show-Recommendation $true }
})
$form.Add_Shown({ if ($settings.update_check -eq 'on') { Start-UpdateCheck } elseif (-not $packagedRoot) { Set-UpdateNote $T.upd_dev; $updButton.Enabled = $false } })
# Controls were added with layout held (faster); let it run once now.
foreach ($pg in $pages) { foreach ($c in $pg.Panel.Controls) { $c.ResumeLayout($false) }; $pg.Panel.ResumeLayout($false) }
$form.ResumeLayout($true)
Apply-Settings $settings
# The page used last; the Game page when something is missing there.
$start = 0
for ($i = 0; $i -lt $pages.Count; $i++) { if ($pages[$i].Id -eq $settings.last_tab) { $start = $i } }
if ($pill.Tag.State -ne 'ok') { $start = 0 }
Select-Page $start
$form.Add_Shown({ $this.ActiveControl = $play; $script:shown = $true })

if ($Screenshot) {
    New-Item -ItemType Directory -Force $Screenshot | Out-Null
    $form.Show()
    for ($i = 0; $i -lt $pages.Count; $i++) {
        Select-Page $i
        $until = [DateTime]::Now.AddMilliseconds(1700)
        while ([DateTime]::Now -lt $until) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 15 }
        $bmp = New-Object Drawing.Bitmap($form.Width, $form.Height)
        $form.DrawToBitmap($bmp, (New-Object Drawing.Rectangle(0, 0, $form.Width, $form.Height)))
        $bmp.Save((Join-Path $Screenshot ('launcher-{0}-{1}.png' -f $settings.ui_language, ($i + 1))), [Drawing.Imaging.ImageFormat]::Png)
        $bmp.Dispose()
    }
    $form.Hide()
    exit 0
}
[void]$form.ShowDialog()
if ($script:reopen) {
    Start-Process powershell.exe -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-STA', '-WindowStyle', 'Hidden', '-File', ('"{0}"' -f $MyInvocation.MyCommand.Path)) -WindowStyle Hidden
}

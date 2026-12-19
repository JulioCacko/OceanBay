param(
    [Parameter(Mandatory)][string]$RunDirectory,
    [Parameter(Mandatory)][string]$NativeDirectory,
    [ValidateSet('dlss','native')][string]$Profile = 'dlss',
    [ValidateSet('default','pool')][string]$Reserve = 'default',
    [ValidateSet('report','guard','off')][string]$Standby = 'report',
    [ValidateSet('full','timing')][string]$Detail = 'full',
    [string]$ReplayOf,
    [switch]$ReusePrepared,
    [switch]$PreflightOnly,
    [switch]$PrepareOnly,
    [string]$CacheSeed,
    [int]$TimeoutSeconds = 480
)
$ErrorActionPreference = 'Stop'
Import-Module "$PSHOME/Modules/Microsoft.PowerShell.Utility/Microsoft.PowerShell.Utility.psd1" -Force
$paths = Get-Content -LiteralPath "$env:LOCALAPPDATA/OceanBay/checks/downtown-paths.json" -Raw | ConvertFrom-Json
if (-not $CacheSeed) { $CacheSeed = $paths.CacheSeed }
$source = $paths.source
$template = $paths.template
$app = $paths.app
$desktop = $paths.desktop
$game = $paths.game
$engine = Join-Path $NativeDirectory 'oceanbay-engine.exe'
$overlay = $paths.overlay
if ($Standby -eq 'guard' -and $Reserve -ne 'default') {
    throw 'Test standby headroom and pool reserve separately'
}
$run = [IO.Path]::GetFullPath($RunDirectory)
foreach ($inputPath in @($source, $CacheSeed)) {
    $inputRoot = [IO.Path]::GetFullPath($inputPath).TrimEnd('\') + '\'
    $outputRoot = $run.TrimEnd('\') + '\'
    if ($inputRoot.StartsWith($outputRoot, [StringComparison]::OrdinalIgnoreCase) -or
        $outputRoot.StartsWith($inputRoot, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'The run directory must be separate from the save and cache inputs'
    }
}
$purpose = if ($ReplayOf) { 'screenshots' } else { 'measurement' }
if ($ReplayOf) {
    $ReplayOf = (Resolve-Path -LiteralPath $ReplayOf).Path
    $prior = Get-Content -LiteralPath "$ReplayOf/conditions.json" -Raw | ConvertFrom-Json
    if ($prior.purpose -ne 'measurement' -or $prior.profile -ne $Profile -or $prior.reserve -ne $Reserve -or
        $prior.standby -ne $Standby -or $prior.detail -ne $Detail -or $prior.engine_sha256 -ne (Get-FileHash -LiteralPath $engine).Hash) {
        throw 'Screenshot replay must use the measured build, profile, memory policy and telemetry settings'
    }
    & python -B "$PSScriptRoot/verify_short_run.py" $ReplayOf
    if ($LASTEXITCODE -ne 0) { throw 'The matching measurement did not pass validation' }
}
if ((Test-Path -LiteralPath $run) -and -not $ReusePrepared) { throw "Run directory already exists: $run" }
if ($ReusePrepared -and ((Test-Path "$run/engine.pid") -or (Test-Path "$run/scenario.jsonl"))) {
    throw 'Prepared directory already contains a started run'
}
foreach ($path in @($source, $CacheSeed, $app, $game)) {
    if (-not (Test-Path -LiteralPath $path -PathType Container)) { throw "Required folder is missing: $path" }
}
# A bare Cargo executable lacks the production runtime. Check the selected
# package before touching the save or cloning a multi-gigabyte cache.
$requiredFiles = @($desktop, $engine, $overlay, "$NativeDirectory/D3D12/D3D12Core.dll",
    $paths.display,
    $paths.focus,
    "$NativeDirectory/manifest/pipelines-series-x.kvm", "$NativeDirectory/SDL3.dll",
    "$template/graphics.json", "$app/native/benchmark/virage/tracks.json", "$game/game_scarlett_master.exe")
if ($Profile -eq 'dlss') { $requiredFiles += "$NativeDirectory/streamline/nvngx_dlss.dll" }
foreach ($path in $requiredFiles) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf) -or (Get-Item -LiteralPath $path).Length -eq 0) {
        throw "Required file is missing or empty: $path"
    }
}
if ($PreflightOnly) {
    Write-Output "Runtime and input paths present for $Profile / $Standby / $purpose. No cache or save data copied."
    return
}
function Get-TreeHashes([string]$Directory) {
    $base = (Resolve-Path -LiteralPath $Directory).Path
    $out = [ordered]@{}
    Get-ChildItem -LiteralPath $base -File -Recurse | Sort-Object FullName | ForEach-Object {
        $name = $_.FullName.Substring($base.TrimEnd('\').Length).TrimStart('\')
        $out[$name] = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
    }
    return $out
}
function Get-CacheLayout([string]$Directory) {
    $base = (Resolve-Path -LiteralPath $Directory).Path.TrimEnd('\')
    $layout = [ordered]@{}
    Get-ChildItem -LiteralPath $base -File -Recurse -Force | Sort-Object FullName | ForEach-Object {
        $layout[$_.FullName.Substring($base.Length + 1)] = $_.Length
    }
    if ($layout.Count -eq 0) { throw "Empty cache: $base" }
    return $layout
}
$original = Get-TreeHashes $source
if (-not ($original.Keys -match '^saves\\.+\\SARC\d+~[^\\]+\\v\d+\\manifest$')) {
    throw 'The Clancy profile contains no recognizable save slot manifest'
}
$seedLayout = Get-CacheLayout $CacheSeed
if (-not $ReusePrepared) {
    $drive = [IO.DriveInfo]::new([IO.Path]::GetPathRoot($run))
    $cacheBytes = ($seedLayout.Values | Measure-Object -Sum).Sum
    if ($drive.AvailableFreeSpace -lt $cacheBytes) { throw 'Insufficient disk space for the cache copy' }
    New-Item -ItemType Directory -Path $run -ErrorAction Stop | Out-Null
    New-Item -ItemType Directory -Path "$run/data" | Out-Null
    Copy-Item -LiteralPath $source -Destination "$run/data/7952987A" -Recurse
    Copy-Item -LiteralPath $CacheSeed -Destination "$run/cache" -Recurse
}
if (-not (Test-Path "$run/cache") -or -not (Test-Path "$run/data/7952987A")) {
    throw 'Prepared save or cache directory is missing'
}
if ((Get-CacheLayout "$run/cache" | ConvertTo-Json -Compress) -ne ($seedLayout | ConvertTo-Json -Compress)) {
    throw 'Incomplete cache copy. File list or lengths differ from the seed.'
}
if ((Get-TreeHashes "$run/data/7952987A" | ConvertTo-Json -Compress) -ne ($original | ConvertTo-Json -Compress)) {
    throw 'Clancy save copy does not match the source'
}
$cacheEvidence = [ordered]@{}
foreach ($relative in @('shared/created-shaders.bin', 'series-x/pipelines/series-x/created-pipelines.bin', 'series-x/dstorage/plain-zlib-v1/index.bin')) {
    $from = Join-Path $CacheSeed $relative
    $to = Join-Path "$run/cache" $relative
    if (Test-Path -LiteralPath $from) {
        $sourceHash = (Get-FileHash -LiteralPath $from -Algorithm SHA256).Hash
        if ($sourceHash -ne (Get-FileHash -LiteralPath $to -Algorithm SHA256).Hash) { throw "Cache copy mismatch: $relative" }
        $cacheEvidence[$relative] = $sourceHash
    }
}
if ($cacheEvidence.Count -eq 0) { throw 'No shader, pipeline or streaming cache evidence found' }
if ($PrepareOnly) { Write-Output "Prepared $run"; return }
Add-Type -AssemblyName PresentationFramework
Add-Type -AssemblyName System.Web.Extensions
$assembly = [Reflection.Assembly]::LoadFrom($desktop)
$flags = [Reflection.BindingFlags]'Static,NonPublic,Public'
$assembly.GetType('OceanBay.Product',$true).GetField('Base',$flags).SetValue($null,$app)
$benchmark = $assembly.GetType('OceanBay.Benchmark',$true)
$shell = $assembly.GetType('OceanBay.Shell',$true)
$routes = $benchmark.GetMethod('ReadTracks',$flags).Invoke($null,@([IO.File]::ReadAllText("$app/native/benchmark/virage/tracks.json")))
$route = $routes[0]
$plan = $benchmark.GetMethod('Plan',$flags).Invoke($null,[object[]]@($false,[int]1,$route))
$selected = $plan[1]
$plan.Clear()
$plan.Add($selected)
$benchmark.GetMethod('SavePlan',$flags).Invoke($null,[object[]]@($run,$plan,[int]0,[int]0,$route)) | Out-Null
$benchmark.GetMethod('WritePaths',$flags).Invoke($null,[object[]]@($run,$plan,$route)) | Out-Null
$shell.GetMethod('PrepareHook',$flags).Invoke($null,@($run)) | Out-Null
[IO.File]::WriteAllText("$run/flight-input.txt",'')
$graphics = Get-Content "$template/graphics.json" -Raw | ConvertFrom-Json
$graphics.texture_detail = 'full'
$graphics.frame_generation = 'off'
$graphics.title_settings.resolution = '2560x1440'
$graphics.title_settings.scaling_mode = '1/1'
$graphics.upscaler = if ($Profile -eq 'native') { 'off' } else { 'dlss' }
$graphics.render_scale = if ($Profile -eq 'native') { 100 } else { 75 }
[IO.File]::WriteAllText("$run/graphics.json", ($graphics | ConvertTo-Json -Depth 20), (New-Object System.Text.UTF8Encoding($false)))
$variables = $shell.GetMethod('BenchVariables',$flags).Invoke($null,[object[]]@($run,$plan,$route,$false,"$run/graphics.json"))
foreach ($pair in $variables.GetEnumerator()) { [Environment]::SetEnvironmentVariable($pair.Key,$pair.Value,'Process') }
$env:BENCHMARK_P1_SCENARIO_SECONDS = '60'
$env:BENCHMARK_P1_FLIGHT_HOUR = '12'
$env:BENCHMARK_P1_FLIGHT_HOUR_AFTER_HALF = '0'
$env:APPDATA = "$run/roaming"
$env:LOCALAPPDATA = "$run/local"
$env:OCEANBAY_GAME_DIR = $game
$env:OCEANBAY_CACHE_DIR = "$run/cache/series-x"
$env:OCEANBAY_SHARED_CACHE_DIR = "$run/cache/shared"
$env:OCEANBAY_LOG_DIR = $run
$env:OCEANBAY_RENDER_BACKEND = 'd3d12'
$env:OCEANBAY_BENCH_SHOTS = if ($ReplayOf) { '1' } else { '0' }
$env:OCEANBAY_BENCH_SHOTS_OVERLAY = $env:OCEANBAY_BENCH_SHOTS
$env:OCEANBAY_BENCH_SHOTS_AT = if ($ReplayOf) { 'quarter,half,three_quarters' } else { 'none' }
[Environment]::SetEnvironmentVariable('OCEANBAY_SHOWN_SNAPS', $null, 'Process')
$env:OCEANBAY_UPSCALER = $graphics.upscaler
$env:OCEANBAY_NATIVE_TITLE_SIZES = if ($Profile -eq 'native') { '1' } else { '0' }
$env:OCEANBAY_TITLE_AA_GUARD = '1'
$env:OCEANBAY_PIPELINE_MANIFEST = "$NativeDirectory/manifest/pipelines-series-x.kvm"
$env:OCEANBAY_PIPELINE_PRECOMPILE = '0'
$env:OCEANBAY_PIPELINE_FIRST_USE = '0'
$env:OCEANBAY_POOL_COMPACTION = '0'
$env:OCEANBAY_CARD_PHYSICAL_ROOM = if ($Reserve -eq 'pool') { 'pool' } else { '' }
$env:OCEANBAY_TEXTURE_HEAP_AHEAD = '1'
$env:OCEANBAY_STANDBY_GUARD = $Standby
$env:OCEANBAY_FRAME_BUSY = if ($Detail -eq 'timing') { '0' } else { '1' }
$env:OCEANBAY_SMALL_PROFILE = '0'
$env:OCEANBAY_TEXTURE_DETAIL = 'full'
$env:OCEANBAY_WORLD_CURTAIN = '0'
$env:OCEANBAY_SHADER_CONSTANT_FLOAT = '1'
$env:OCEANBAY_DECAL_FINITE_MATH = '1'
$env:OCEANBAY_AUDIO_TITLE_PRIORITY = '1'
$env:OCEANBAY_DSTORAGE_RETRY = '1'
$env:OCEANBAY_INFLATE_CACHE_MB = 'auto'
$env:OCEANBAY_ZLIB_CACHE_GB = '8'
Copy-Item -LiteralPath $overlay -Destination "$run/overlay.toml"
$env:OCEANBAY_SETTINGS = "$run/overlay.toml"
$env:OCEANBAY_OVERLAY_METRICS = '1'
$env:OCEANBAY_LOG = 'info'
$env:OCEANBAY_MEMORY_CENSUS = 'pools'
$env:OCEANBAY_REMOVAL_WATCH = '1'
$env:OCEANBAY_D3D12_DRED = '1'
$env:OCEANBAY_MFG_UNLOCKER = '0'
$env:OCEANBAY_DLSS_FG_RTX2030 = '0'
$env:OCEANBAY_DLSS_PATH = "$NativeDirectory/streamline"
$env:OCEANBAY_MODS = ''
. $paths.display | Out-Null
$display = [OceanBayTestDisplay]::Current()
if ($display.Width -ne 3840 -or $display.Height -ne 2160) { throw 'Monitor must remain at 4K' }
$display | ConvertTo-Json | Set-Content "$run/display-before.json"
$gpu = @()
if (Get-Command nvidia-smi -ErrorAction SilentlyContinue) {
    $gpu = @(& nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv,noheader,nounits)
}
$revision = (& git -C (Split-Path -Parent $PSScriptRoot) rev-parse HEAD | Out-String).Trim()
$worktree = @(& git -C (Split-Path -Parent $PSScriptRoot) status --porcelain)
@{ profile=$Profile; reserve=$Reserve; standby=$Standby; source_sha256=$original; engine_sha256=(Get-FileHash $engine).Hash;
   gpu=$gpu; detail=$Detail; frame_generation='off'; texture_detail='full'; duration_seconds=60;
   render_evidence='frame-setup-v1'; native_title_sizes=$env:OCEANBAY_NATIVE_TITLE_SIZES;
   purpose=$purpose; replay_of=$ReplayOf;
   source_revision=$revision; worktree_status=$worktree;
   cache_source=$CacheSeed; cache_selected_files_sha256=$cacheEvidence;
   cache_files=$seedLayout.Count; cache_copy_integrity='file list and lengths matched; selected files verified by hash' } |
    ConvertTo-Json -Depth 10 | Set-Content "$run/conditions.json" -Encoding utf8
$process = $null
$finished = $false
$reason = 'startup-timeout'
try {
    $process = Start-Process $engine -ArgumentList 'run',"$game/game_scarlett_master.exe",'--execute','--console','series-x','--','-skipToIIS' -WorkingDirectory $NativeDirectory -WindowStyle Hidden -PassThru -RedirectStandardOutput "$run/engine.stdout" -RedirectStandardError "$run/engine.stderr"
    $ownedHandle = $process.Handle
    $process.Id | Set-Content "$run/engine.pid"
    $start = Get-Date
    $nextEnter = $start.AddSeconds(10)
    $nextNudge = $start.AddSeconds(25)
    $nextFocus = $start
    $flightAt = $null
    while (-not $process.HasExited -and ((Get-Date) - $start).TotalSeconds -lt $TimeoutSeconds) {
        $process.Refresh()
        $now = Get-Date
        if ($now -ge $nextNudge) { [IO.File]::AppendAllText("$run/flight-input.txt", "J 0.150 0.000`nL 0.150 0.150`n"); $nextNudge = $now.AddSeconds(25) }
        if ($process.MainWindowHandle -ne [IntPtr]::Zero -and $now -ge $nextFocus) {
            & $paths.focus -Handle $process.MainWindowHandle | Out-Null
            $nextFocus = $now.AddSeconds(15)
        }
        $events = @()
        if (Test-Path "$run/scenario.jsonl") { $events = @(Get-Content "$run/scenario.jsonl" | ForEach-Object { try { $_ | ConvertFrom-Json } catch {} }) }
        if ($events | Where-Object { $_.event -eq 'finish' -and $_.name -eq 'session' }) { $finished = $true; $reason = 'short-route-complete'; break }
        if ($events | Where-Object { $_.event -eq 'error' }) { $reason = 'scenario-error'; break }
        if (-not ($events | Where-Object { $_.event -eq 'anchor' }) -and $now -ge $nextEnter) { [IO.File]::AppendAllText("$run/flight-input.txt", "Enter`n"); $nextEnter = $now.AddSeconds(3) }
        if ($events | Where-Object { $_.event -eq 'phase' -and $_.name -eq 'flight' }) {
            if (-not $flightAt) { $flightAt = $now }
            if (($now - $flightAt).TotalSeconds -gt 85) { $reason = 'flight-timeout'; break }
        }
        Start-Sleep -Seconds 1
    }
    if ($process.HasExited) { $reason = 'process-exited' }
} finally {
    $exitBefore = $null
    if ($process -and $process.HasExited) { $exitBefore = $process.ExitCode }
    if ($process -and -not $process.HasExited) {
        $process.CloseMainWindow() | Out-Null
        if (-not $process.WaitForExit(10000)) { $process.Kill(); $process.WaitForExit() }
    }
    $unchanged = (Get-TreeHashes $source | ConvertTo-Json -Compress) -eq ($original | ConvertTo-Json -Compress)
    @{ reason=$reason; session_finished=$finished; exit_before_controlled_close=$exitBefore;
       exit_code=$(if ($process) { $process.ExitCode } else { $null }); source_unchanged=$unchanged } |
       ConvertTo-Json | Set-Content "$run/ending.json"
    [OceanBayTestDisplay]::Current() | ConvertTo-Json | Set-Content "$run/display-after.json"
    if (-not $unchanged) { throw 'Original Clancy save changed' }
}
if ($reason -ne 'short-route-complete') { throw "Short diagnostic ended early: $reason" }
if ($ReplayOf) {
    & python -B "$PSScriptRoot/diagnostic_replay.py" --measurement $ReplayOf --replay $run --out "$run/report"
    if ($LASTEXITCODE -ne 0) { throw 'Screenshot replay did not match the measured route' }
    return
}
# Export only after the engine has stopped. Keep the report even if the
# checkpoint review flags a fallback or unfinished shader preparation.
$label = "$Profile $Reserve $Standby $Detail"
& python -B "$PSScriptRoot/diagnostic_report.py" --run $label $run --out "$run/report"
if ($LASTEXITCODE -ne 0) { throw 'Could not export the short diagnostic' }
$check = & python -B "$PSScriptRoot/verify_short_run.py" $run
$verificationExit = $LASTEXITCODE
$check | Set-Content -Encoding utf8 "$run/report/verification.json"
if ($verificationExit -ne 0) { throw "Inconclusive diagnostic. See $run/report/verification.json" }

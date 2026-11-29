# Starts the title with the settings this fork is played with (README.md, "How to run it").
# It runs as the Series S, at 1280x720.
#   scripts\play.ps1 -Exe <path of your own copy's executable>
# -Safe         without the newer, faster ways (the first thing to try when something is wrong)
# -RayTracing   the title's own ray-traced indirect light: lit interiors, about a third slower
# -Build        target\diag (the default, the build all measurements are of) or target\release
# -More         other settings: -More @{OCEAN_BAY_PANEL='1'}
# Device-removed data keeps page faults only (OCEAN_BAY_D3D12_DRED=faults): the runtime's breadcrumbs
# after every command (=light) cost an RTX 2080 Ti about 37 ms of card time a frame. For a device
# loss: -More @{OCEAN_BAY_D3D12_DRED='light'}
# Run it from a normal window, not as administrator: the driver then keeps its shader cache elsewhere.
# These are the settings docs\findings.md was measured with. scripts\play-foxhound.ps1 and ocean-bay.exe play set
# more since (the heaps' records at the submit, write-combined copies left on the card, the texture pool's): to
# compare with those, pass them with -More.
param(
    [Parameter(Mandatory)][string]$Exe,
    [switch]$Safe,
    [switch]$RayTracing,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)
$settings = @{
    OCEAN_BAY_TEXTURE_NO_WAIT = '1'; OCEAN_BAY_RELAY = '2'; OCEAN_BAY_WIDE_BACK = '1'; OCEAN_BAY_CARD_REHASH_RUNS = '1'
    OCEAN_BAY_JOIN_COPIES = '1'; OCEAN_BAY_INDIRECT_WINDOW = '1'; OCEAN_BAY_RELAY_COPY = '1'; OCEAN_BAY_CARD_STEPS = '2'
    OCEAN_BAY_INDIRECT_BATCH = '2'; OCEAN_BAY_MAP_THREADS = '1'; OCEAN_BAY_TITLE_PRIORITIES = '0'; OCEAN_BAY_CARD_AWAKE = '0'
    OCEAN_BAY_SHOW_AFTER = '1'; OCEAN_BAY_AMBIENT = '0.8'; OCEAN_BAY_D3D12_DRED = 'faults'; OCEAN_BAY_SKIP_PIPELINES = 'none'
    OCEAN_BAY_DISPLAY_MODE = '1280x720'
}
if ($Safe) {
    $settings.OCEAN_BAY_UNDER_WIDE = '0'; $settings.OCEAN_BAY_LAND_ECHO = '0'
} else {
    $settings.OCEAN_BAY_THIN = '1'; $settings.OCEAN_BAY_JOIN_PARTS = '8'; $settings.OCEAN_BAY_UPLOAD_AHEAD = '1'
}
if ($RayTracing) { $settings.OCEAN_BAY_BVH_BUILDER = '1' }
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }

$oceanBay = Join-Path $PSScriptRoot "..\target\$Build\ocean-bay.exe"
if (-not (Test-Path $oceanBay)) { Write-Host "No $oceanBay. Build it first (README.md)."; exit 1 }
if (-not (Test-Path $Exe)) { Write-Host "No $Exe."; exit 1 }
# (Other settings left over in this window go; where your files are, and which card, stay: the launcher's KEPT,
# apps\ocean-bay\src\play.rs. Without OCEAN_BAY_HOME here the files went to %LOCALAPPDATA%, #751.)
$paths = 'OCEAN_BAY_MENU_PAD', 'OCEAN_BAY_HOME', 'OCEAN_BAY_ADAPTER', 'OCEAN_BAY_CONFIG', 'OCEAN_BAY_GAME_DIR', 'OCEAN_BAY_CACHE_DIR', 'OCEAN_BAY_DATA_DIR', 'OCEAN_BAY_STREAMLINE_DIR', 'OCEAN_BAY_FIDELITYFX_DIR', 'OCEAN_BAY_LOG'
Get-ChildItem Env:OCEAN_BAY_* | Where-Object { $_.Name -notin $paths } | ForEach-Object { Remove-Item "Env:$($_.Name)" }
foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }
$Exe = (Resolve-Path $Exe).Path
Push-Location (Join-Path $PSScriptRoot '..')   # ocean-bay.toml is looked for here
try { & $oceanBay run $Exe --console series-s --execute } finally { Pop-Location }
exit $LASTEXITCODE

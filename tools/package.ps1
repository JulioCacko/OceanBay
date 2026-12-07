<#
  Makes a folder ready to play from a release build of this repository:

    <Out>\OceanBay.cmd, launcher.ps1       the launcher (launcher\)
    <Out>\bin\ocean-bay.exe                 target\release\ocean-bay.exe
    <Out>\bin\shader-replace\            target\shader-replace (both heap sizes)
    <Out>\bin\D3D12\                     the Agility SDK 1.621.0 runtime, from the NuGet package's
                                         folder at the repository's root where it is (else to
                                         fill: install-deps.cmd)
    <Out>\bin\fsr\                       optional: AMD FidelityFX (below)
    <Out>\achievements\                  the achievements' table and pictures
    <Out>\brand\                         the project's icon and art
    <Out>\README.txt

  -Zip <file.zip> also packs the folder into that file and writes its SHA-256
  beside it (<file.zip>.sha256).

  -Linux adds upstream's scripts for Proton (<Out>\linux\, <Out>\LINUX.md) and
  writes the zip with '/' in its names and the scripts marked executable.

  Nothing from the game is copied, and no DLSS or FSR file: the folders to
  fill get a note of where their files come from.

  Usage:  cargo build --release -p ocean-bay
          powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out C:\Games\OceanBay
#>
param([Parameter(Mandatory = $true)][string]$Out, [string]$Zip, [switch]$Linux)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$exe = Join-Path $repo 'target\release\ocean-bay.exe'
$replace = Join-Path $repo 'target\shader-replace'
if (-not (Test-Path -LiteralPath $exe)) { throw "no ${exe}: run 'cargo build --release -p ocean-bay' first" }
if (-not (Test-Path -LiteralPath $replace)) { throw "no ${replace}: the release build makes it" }

$bin = Join-Path $Out 'bin'
New-Item -ItemType Directory -Force $bin, (Join-Path $bin 'D3D12'), (Join-Path $bin 'fsr') | Out-Null
Copy-Item -LiteralPath $exe -Destination $bin -Force
$target = Join-Path $bin 'shader-replace'
if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
Copy-Item -LiteralPath $replace -Destination $target -Recurse
$launcherFiles = 'OceanBay.cmd', 'launcher.ps1', 'install-deps.cmd', 'install-deps.ps1' | ForEach-Object { Join-Path $repo "launcher\$_" }
Copy-Item -LiteralPath $launcherFiles -Destination $Out -Force
# The license (GPL-3.0-or-later) and where the code came from, with every copy.
$notices = 'LICENSE', 'CREDITS.txt', 'CREDITS-HOMIE.txt', 'COPYRIGHT-GIMZZY.txt', 'THIRD-PARTY-NOTICES.txt', 'CHANGES.txt', 'VERSION' | ForEach-Object { Join-Path $repo $_ }
Copy-Item -LiteralPath $notices -Destination $Out -Force
# The achievements' table and pictures, for the launcher's page.
$ach = Join-Path $Out 'achievements'
New-Item -ItemType Directory -Force (Join-Path $ach 'icons') | Out-Null
Copy-Item -LiteralPath (Join-Path $repo 'assets\achievements\achievements.txt') -Destination $ach -Force
Copy-Item -Path (Join-Path $repo 'assets\achievements\icons\*.png') -Destination (Join-Path $ach 'icons') -Force
# The project's icon and art, for the launcher's window.
$brand = Join-Path $Out 'brand'
New-Item -ItemType Directory -Force $brand | Out-Null
Copy-Item -Path (Join-Path $repo 'assets\brand\*') -Destination $brand -Force
# Microsoft's Agility SDK runtime, where the package was fetched to the repository's root.
$sdk = Join-Path $repo 'microsoft.direct3d.d3d12.1.621.0\build\native\bin\x64'
if (Test-Path -LiteralPath (Join-Path $sdk 'D3D12Core.dll')) {
    Copy-Item -LiteralPath (Join-Path $sdk 'D3D12Core.dll'), (Join-Path $sdk 'd3d12SDKLayers.dll') -Destination (Join-Path $bin 'D3D12') -Force
}

$agility = @'
install-deps.cmd (in the folder above) puts them here: it downloads them from
nuget.org and checks their SHA-256 and Microsoft's signature. By hand:
D3D12Core.dll and d3d12SDKLayers.dll of Microsoft's Agility SDK
1.621.0: the NuGet package Microsoft.Direct3D.D3D12, version 1.621.0
(https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.621.0), folder
build\native\bin\x64 inside the .nupkg (a zip). Without them no device is made.
'@
$fsr = @'
Optional. install-deps.cmd (in the folder above) puts them here: it downloads
them from AMD's GitHub and checks their SHA-256 and AMD's signature. By hand,
for FSR as anti-aliasing: amd_fidelityfx_loader_dx12.dll and
amd_fidelityfx_upscaler_dx12.dll (and amd_fidelityfx_framegeneration_dx12.dll
for its frame generation) from AMD's FidelityFX SDK, folder
Kits\FidelityFX\signedbin (https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK).
Without them the game's own anti-aliasing is used.
'@
[IO.File]::WriteAllText((Join-Path $bin 'D3D12\WHAT-GOES-HERE.txt'), $agility)
[IO.File]::WriteAllText((Join-Path $bin 'fsr\WHAT-GOES-HERE.txt'), $fsr)

$readme = @'
OceanBay - how to install and play   (em portugues: LEIA-ME.txt)
================================

OceanBay runs the Xbox Series game on Windows, using YOUR copy of the game
(the folder with game_scarlett_master.exe). The game is not included.

1. Double-click  install-deps.cmd
   It downloads FSR (from AMD) and, on an NVIDIA card, DLSS (from NVIDIA), and
   checks the files are the genuine ones. When it says "Done.", press a key.
   You only do this once. (Optional: without them the game's own
   anti-aliasing is used.)

2. Double-click  OceanBay.cmd
   On the "Game" page, press "Browse..." and pick the folder of your copy of
   the game. In the "Status" panel every dot should turn green.

3. Press  PLAY

   The first start takes several minutes: OceanBay translates the game's
   shaders for your graphics card (a counter shows at the top of the game's
   window). This happens only once; the pipelines are then made in the
   background while you play.

If Windows says "Windows protected your PC": click "More info", then
"Run anyway".

In the game: F10 opens OceanBay's menu, F9 shows the performance panel.
Your saves stay in the data\ folder here. At the first start, the save and the
caches of an OceanBay that kept them in %LOCALAPPDATA%\ocean-bay are copied in
(imported.txt says what was taken; the originals stay where they are).

Full guide: README.md of the repository (https://github.com/JulioCacko/OceanBay)
'@
[IO.File]::WriteAllText((Join-Path $Out 'README.txt'), $readme)
# The same in Portuguese, UTF-8 with a byte-order mark so Notepad shows its accents.
$leia = [IO.File]::ReadAllText((Join-Path $repo 'launcher\LEIA-ME.txt'), [Text.Encoding]::UTF8)
[IO.File]::WriteAllText((Join-Path $Out 'LEIA-ME.txt'), $leia, [Text.UTF8Encoding]::new($true))
if ($Linux) {
    # linux/run.sh takes bin/ocean-bay.exe and bin/shader-replace of a package.
    $lx = Join-Path $Out 'linux'
    New-Item -ItemType Directory -Force $lx | Out-Null
    Copy-Item -Path (Join-Path $repo 'linux\*.sh'), (Join-Path $repo 'linux\config.example.env') -Destination $lx -Force
    Copy-Item -LiteralPath (Join-Path $repo 'docs\linux.md') -Destination (Join-Path $Out 'LINUX.md') -Force
}
"Ready: $Out (run install-deps.cmd there before playing)"
if ($Zip) {
    if (Test-Path -LiteralPath $Zip) { Remove-Item -LiteralPath $Zip -Force }
    if ($Linux) {
        # Compress-Archive of Windows PowerShell 5.1 writes '\' in the names, which unzip on
        # Linux takes as part of a file's name.
        Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
        $root = (Resolve-Path -LiteralPath $Out).Path.TrimEnd('\') + '\'
        $archive = [IO.Compression.ZipFile]::Open($Zip, 'Create')
        try {
            foreach ($f in Get-ChildItem -LiteralPath $Out -Recurse -File) {
                $name = $f.FullName.Substring($root.Length).Replace('\', '/')
                $entry = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $f.FullName, $name, 'Optimal')
                # -rwxr-xr-x for the scripts, -rw-r--r-- for the rest.
                $entry.ExternalAttributes = $(if ($f.Extension -eq '.sh') { 0x81ED } else { 0x81A4 }) -shl 16
            }
        } finally { $archive.Dispose() }
    } else {
        Compress-Archive -Path (Join-Path $Out '*') -DestinationPath $Zip
    }
    $hash = (Get-FileHash -LiteralPath $Zip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText("$Zip.sha256", ("{0}  {1}`n" -f $hash, (Split-Path -Leaf $Zip)))
    "Packed: $Zip ($hash)"
}

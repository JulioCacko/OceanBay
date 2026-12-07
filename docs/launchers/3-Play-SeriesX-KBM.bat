@echo off
setlocal
title OceanBay - Series X (Keyboard + Mouse)
set "OCEAN_BAY_ROOT=%~dp0"
if "%OCEAN_BAY_ROOT:~-1%"=="\" set "OCEAN_BAY_ROOT=%OCEAN_BAY_ROOT:~0,-1%"

if not exist "%OCEAN_BAY_ROOT%\game-dir.txt" (
    echo ERROR: game-dir.txt not found!
    echo Please run 1-Select-Game-Folder.bat first to choose your game folder.
    pause
    exit /b 1
)

rem game-dir.txt is UTF-8 (written by 1-Select-Game-Folder.bat): read it with code page 65001, then restore.
set "OCEAN_BAY_OLD_CP="
for /f "tokens=2 delims=:." %%c in ('chcp') do set /a "OCEAN_BAY_OLD_CP=%%c"
chcp 65001 >nul
set /p "OCEAN_BAY_GAME_DIR="<"%OCEAN_BAY_ROOT%\game-dir.txt"
if defined OCEAN_BAY_OLD_CP chcp %OCEAN_BAY_OLD_CP% >nul
set "OCEAN_BAY_GAME_DIR=%OCEAN_BAY_GAME_DIR:"=%"
if "%OCEAN_BAY_GAME_DIR:~-1%"=="\" set "OCEAN_BAY_GAME_DIR=%OCEAN_BAY_GAME_DIR:~0,-1%"
set "OCEAN_BAY_GAME_EXE=%OCEAN_BAY_GAME_DIR%\game_scarlett_master.exe"

if not exist "%OCEAN_BAY_GAME_EXE%" (
    echo ERROR: game_scarlett_master.exe not found at:
    echo   %OCEAN_BAY_GAME_EXE%
    echo Please re-run 1-Select-Game-Folder.bat and pick the correct folder.
    pause
    exit /b 1
)

if not exist "%OCEAN_BAY_ROOT%\cache" mkdir "%OCEAN_BAY_ROOT%\cache"
if not exist "%OCEAN_BAY_ROOT%\data" mkdir "%OCEAN_BAY_ROOT%\data"
if not exist "%OCEAN_BAY_ROOT%\logs" mkdir "%OCEAN_BAY_ROOT%\logs"
if not exist "%OCEAN_BAY_ROOT%\mods" mkdir "%OCEAN_BAY_ROOT%\mods"

set "OCEAN_BAY_CACHE_DIR=%OCEAN_BAY_ROOT%\cache"
set "OCEAN_BAY_DATA_DIR=%OCEAN_BAY_ROOT%\data"
set "OCEAN_BAY_DLSS_PATH=%OCEAN_BAY_ROOT%\bin\dlss"
set "OCEAN_BAY_FSR_PATH=%OCEAN_BAY_ROOT%\bin\fsr"
set "OCEAN_BAY_SHADER_REPLACE=%OCEAN_BAY_ROOT%\bin\shader-replace"
set "OCEAN_BAY_CONTROLS=mnk"
set "OCEAN_BAY_CONTROLS_INI=%OCEAN_BAY_ROOT%\controls.ini"
set "OCEAN_BAY_PROMPTS=keys"
set "OCEAN_BAY_MOUSE_CAMERA=direct"
set "OCEAN_BAY_KEYBOARD_DRIVING=1"
set "OCEAN_BAY_VEHICLE_AUTO_CENTER=0"
set "OCEAN_BAY_DISPLAY_MODE=borderless"
set "OCEAN_BAY_PRELOAD_THREADS=high"

echo Starting OceanBay (Series X, Keyboard + Mouse)...
echo Game:     %OCEAN_BAY_GAME_DIR%
echo Mode:     Keyboard + Mouse (PC key prompts, direct 1:1 mouse, keyboard driving)
echo Data:     %OCEAN_BAY_DATA_DIR%
echo Cache:    %OCEAN_BAY_CACHE_DIR%
echo In-game:  F10 = Settings, F9 = Overlay, F7 = 1st-Person, Alt+Enter = Fullscreen
echo.

pushd "%OCEAN_BAY_ROOT%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$log = Join-Path (Join-Path $env:OCEAN_BAY_ROOT 'logs') ('ocean-bay-seriesx-kbm-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); Write-Host ('Log: ' + $log); & (Join-Path $env:OCEAN_BAY_ROOT 'bin\ocean-bay.exe') run $env:OCEAN_BAY_GAME_EXE --console series-x --execute 2>&1 | Tee-Object -LiteralPath $log; exit $LASTEXITCODE"
set "RC=%ERRORLEVEL%"
popd
if not "%RC%"=="0" pause
exit /b %RC%
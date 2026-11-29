@echo off
setlocal EnableExtensions DisableDelayedExpansion
if not "%~1"=="" if /i not "%~1"=="pareto-residency" (
  echo Usage: Play-OceanBay.cmd pareto-residency 1>&2
  exit /b 2
)
if not defined OCEAN_BAY_GAME_DIR set "OCEAN_BAY_GAME_DIR=%~dp0..\GTA6.Xbox.v1.0.2.1"
if not exist "%OCEAN_BAY_GAME_DIR%\game_scarlett_master.exe" (
  echo Set OCEAN_BAY_GAME_DIR to your own dump folder containing game_scarlett_master.exe. 1>&2
  exit /b 2
)
set "runner=%~dp0ocean-bay-3d-rtx-pareto-residency.exe"
if not exist "%runner%" set "runner=%~dp0target\release\ocean-bay.exe"
if not exist "%runner%" (
  echo Extract the Windows release or run cargo build --release --locked -p ocean-bay. 1>&2
  exit /b 2
)
if not defined OCEAN_BAY_AMBIENT_AIR set "OCEAN_BAY_AMBIENT_AIR=1.5"
if not defined OCEAN_BAY_CACHE_DIR if defined OCEAN_BAY_HOME set "OCEAN_BAY_CACHE_DIR=%OCEAN_BAY_HOME%\cache-pareto"
if not defined OCEAN_BAY_CACHE_DIR set "OCEAN_BAY_CACHE_DIR=%LOCALAPPDATA%\ocean-bay\cache-pareto"
if not defined OCEAN_BAY_TEXTURE_NO_WAIT set "OCEAN_BAY_TEXTURE_NO_WAIT=1"
if not defined OCEAN_BAY_RELAY set "OCEAN_BAY_RELAY=2"
if not defined OCEAN_BAY_WIDE_BACK set "OCEAN_BAY_WIDE_BACK=1"
if not defined OCEAN_BAY_CARD_REHASH_RUNS set "OCEAN_BAY_CARD_REHASH_RUNS=1"
if not defined OCEAN_BAY_JOIN_COPIES set "OCEAN_BAY_JOIN_COPIES=1"
if not defined OCEAN_BAY_INDIRECT_WINDOW set "OCEAN_BAY_INDIRECT_WINDOW=1"
if not defined OCEAN_BAY_RELAY_COPY set "OCEAN_BAY_RELAY_COPY=1"
if not defined OCEAN_BAY_CARD_STEPS set "OCEAN_BAY_CARD_STEPS=2"
if not defined OCEAN_BAY_INDIRECT_BATCH set "OCEAN_BAY_INDIRECT_BATCH=2"
if not defined OCEAN_BAY_MAP_THREADS set "OCEAN_BAY_MAP_THREADS=1"
if not defined OCEAN_BAY_CARD_AWAKE set "OCEAN_BAY_CARD_AWAKE=0"
if not defined OCEAN_BAY_SHOW_AFTER set "OCEAN_BAY_SHOW_AFTER=1"
if not defined OCEAN_BAY_AMBIENT set "OCEAN_BAY_AMBIENT=0.8"
if not defined OCEAN_BAY_THIN set "OCEAN_BAY_THIN=1"
if not defined OCEAN_BAY_JOIN_PARTS set "OCEAN_BAY_JOIN_PARTS=8"
if not defined OCEAN_BAY_UPLOAD_AHEAD set "OCEAN_BAY_UPLOAD_AHEAD=1"
if not defined OCEAN_BAY_LEVELS_ON_DEMAND set "OCEAN_BAY_LEVELS_ON_DEMAND=1"
if not defined OCEAN_BAY_CARD_BUFFERS_MIN_KB set "OCEAN_BAY_CARD_BUFFERS_MIN_KB=64"
if not defined OCEAN_BAY_LOG if not defined RUST_LOG set "OCEAN_BAY_LOG=warn"
"%runner%" run "%OCEAN_BAY_GAME_DIR%\game_scarlett_master.exe" --console series-s --execute
exit /b %errorlevel%

@echo off
rem Fetches the DirectX 12 Agility SDK and AMD FidelityFX (FSR) DLLs from their official
rem sources and checks them (install-deps.ps1 beside this file).
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0install-deps.ps1" %*
echo.
pause

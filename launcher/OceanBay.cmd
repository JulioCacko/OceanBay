@echo off
rem Opens the OceanBay launcher window (launcher.ps1 beside this file).
powershell.exe -NoProfile -ExecutionPolicy Bypass -STA -WindowStyle Hidden -File "%~dp0launcher.ps1" %*

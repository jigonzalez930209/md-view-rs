@echo off
rem Igual que mdview-frame-debug.bat pero con todas las correcciones del marco desactivadas.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0mdview-frame-probe.ps1" -NoFix
pause

@echo off
rem Igual que mdview-frame-debug.bat pero sin repintar tras mover o maximizar (como la rc.12).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0mdview-frame-probe.ps1" -NoRepaint
pause

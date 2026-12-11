@echo off
rem Prueba automatica: abre MD View, mide el desfase y crea un ZIP con capturas y logs.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0mdview-frame-probe.ps1"
pause

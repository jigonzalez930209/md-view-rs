@echo off
rem Informe de solo lectura: accesos, Aplicaciones instaladas y productos MSI de MD View.
rem Arrastra un .msi encima de este archivo para instalarlo con log completo.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0mdview-install-check.ps1" %1
pause

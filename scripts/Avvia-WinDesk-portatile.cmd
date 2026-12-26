@echo off
chcp 65001 >nul
title WinDesk portatile
cd /d "%~dp0"
:menu
cls
echo ============================================================
echo   WinDesk portatile  -  nessuna installazione, nessuna modifica
echo   a Windows. Si avvia dalla cartella (anche da chiavetta USB).
echo ============================================================
echo.
echo   1  Esplora file
echo   2  Ricerca file (Alt+Spazio)
echo   3  Impostazioni
echo   4  Gestione attivita
echo   5  Analisi del disco
echo   6  Visualizzatore foto
echo   7  Strumenti (Blocco note, Calcolatrice, Registro...)
echo   8  Prova della barra per 10 minuti (richiede amministratore)
echo   0  Esci
echo.
set "S="
set /p "S=Scegli un numero: "
if "%S%"=="1" start "" "%~dp0rust-explorer.exe"
if "%S%"=="2" start "" "%~dp0rs-launcher.exe"
if "%S%"=="3" start "" "%~dp0rust-settings.exe"
if "%S%"=="4" start "" "%~dp0Task manager.exe"
if "%S%"=="5" start "" "%~dp0wiztree.exe"
if "%S%"=="6" start "" "%~dp0photoview.exe"
if "%S%"=="7" start "" "%~dp0wintools.exe"
if "%S%"=="8" powershell -NoProfile -Command "Start-Process -Verb RunAs -FilePath '%~dp0WinDesk.exe' -ArgumentList 'try 10'"
if "%S%"=="0" exit /b 0
goto menu

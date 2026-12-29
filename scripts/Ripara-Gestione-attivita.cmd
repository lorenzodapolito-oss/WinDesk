@echo off
rem Sostituisce Gestione attivita' installato con quello appena compilato (usa un'attivita' di sistema).
title Ripara Gestione attivita
net session >nul 2>&1
if errorlevel 1 (
  echo Chiedo il permesso di amministratore...
  powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
  exit /b
)
set "NUOVO=%~dp0..	argeteleasetaskmgr-win32.exe"
set "DEST=C:\Program Files\rtaskmgr\rtaskmgr-win32.exe"
set "LOG=%TEMP%\WDcopia.txt"
if not exist "%NUOVO%" (
  echo Non trovo il file compilato: %NUOVO%
  pause
  exit /b 1
)
if exist "%LOG%" del "%LOG%"
echo Copio il file nuovo come SYSTEM...
schtasks /create /tn WDcopia /tr "cmd /c taskkill /f /im rtaskmgr-win32.exe & copy /y \"%NUOVO%\" \"%DEST%\" > \"%LOG%\" 2>&1" /sc onstart /ru SYSTEM /rl highest /f
schtasks /run /tn WDcopia
timeout /t 8 /nobreak >nul
schtasks /delete /tn WDcopia /f >nul 2>&1
echo.
if exist "%LOG%" type "%LOG%"
dir "%DEST%" | find "rtaskmgr"
echo.
echo Se sopra vedi 1 file copiati e 2.223.104 byte, e' fatto: prova Ctrl+Maiusc+Esc.
pause

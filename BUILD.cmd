@echo off
setlocal EnableDelayedExpansion
title Aggiorna Versione - Download Video Manager

:: Legge la versione attuale da package.json
for /f "usebackq delims=" %%v in (`powershell -NoProfile -Command "(Get-Content 'package.json' -Raw | ConvertFrom-Json).version"`) do set "CUR_VER=%%v"

echo ==================================================
echo   Download Video Manager - Aggiornamento Versione
echo ==================================================
echo.
echo   Versione attuale: %CUR_VER%
echo.
set /p "NEW_VER=Inserisci la nuova versione (es. 1.5.0): "

if "%NEW_VER%"=="" (
    echo.
    echo [!] Nessuna versione inserita. Operazione annullata.
    pause
    exit /b
)

echo.
echo Aggiornamento a v%NEW_VER% in corso...

:: Aggiorna i 4 file in UTF-8 puro senza BOM
powershell -NoProfile -Command "$v = '%NEW_VER%'.Trim(); $enc = New-Object System.Text.UTF8Encoding($false); $p1 = (Resolve-Path 'package.json').Path; [System.IO.File]::WriteAllText($p1, ([System.IO.File]::ReadAllText($p1) -replace '\"version\"\s*:\s*\"[^\"]+\"', ('\"version\": \"' + $v + '\"')), $enc); $p2 = (Resolve-Path 'src-tauri\tauri.conf.json').Path; [System.IO.File]::WriteAllText($p2, ([System.IO.File]::ReadAllText($p2) -replace '\"version\"\s*:\s*\"[^\"]+\"', ('\"version\": \"' + $v + '\"')), $enc); $p3 = (Resolve-Path 'src-tauri\Cargo.toml').Path; $c3 = [System.IO.File]::ReadAllText($p3) -replace 'edition\s*=\s*\"2026\"', 'edition = \"2024\"'; $c3 = ([regex]'(\[package\][\s\S]*?version\s*=\s*\")[^\"]+(\")').Replace($c3, ('${1}' + $v + '${2}'), 1); [System.IO.File]::WriteAllText($p3, $c3, $enc); $p4 = (Resolve-Path 'src\lib\components\TitleBar.svelte').Path; [System.IO.File]::WriteAllText($p4, ([System.IO.File]::ReadAllText($p4) -replace 'appVersion\s*=\s*''[^'']+''', ('appVersion = ''' + $v + '''')), $enc);"

echo [OK] Versione aggiornata a %NEW_VER% in:
echo      - package.json
echo      - src-tauri\tauri.conf.json
echo      - src-tauri\Cargo.toml
echo      - src\lib\components\TitleBar.svelte
echo.

set /p "DO_BUILD=Vuoi compilare subito il programma ora? (S/N): "
if /i "%DO_BUILD%"=="S" (
    echo.
    echo Avvio compilazione completa...
    call pnpm tauri build
    echo.
    echo [FATTO] Eseguibile: src-tauri\target\release\dvm.exe
    echo         Installer:  src-tauri\target\release\bundle\
)

echo.
pause

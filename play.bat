@echo off
cd /d "%~dp0"
set FILE=%~1
if "%FILE%"=="" (
    echo Usage: play.bat ^<file.art^>
    exit /b 64
)
reg add HKCU\Console /v VirtualTerminalLevel /t REG_DWORD /d 1 /f >nul 2>&1
cargo build --release -q
if errorlevel 1 (
    echo Build failed.
    pause
    exit /b 1
)
start "ArtLang" cmd /k "mode con: cols=60 lines=24 & cls & target\release\perine_lab0.exe %FILE%"
exit
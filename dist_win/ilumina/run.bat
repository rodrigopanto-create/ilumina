@echo off
REM Ilumina - Drawing App for Children (Windows)
REM This batch file runs the application

setlocal enabledelayedexpansion
cd /d "%~dp0"
ilumina.exe %*
pause

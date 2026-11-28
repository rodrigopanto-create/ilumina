@echo off
REM Ilumina Installation Script for Windows
REM This script sets up Ilumina on Windows

setlocal enabledelayedexpansion

echo.
echo ╔════════════════════════════════════════════════════════╗
echo ║                                                        ║
echo ║   🎨 Ilumina - Drawing App for Children               ║
echo ║   Installation Script for Windows                     ║
echo ║                                                        ║
echo ╚════════════════════════════════════════════════════════╝
echo.

REM Get the directory where this script is running
set "INSTALL_DIR=%~dp0"

REM Create shortcuts
echo [+] Creating desktop shortcut...

REM Use VBScript to create shortcut
set "VBS_FILE=%TEMP%\create_shortcut.vbs"
(
echo Set oWS = WScript.CreateObject("WScript.Shell"^)
echo sLinkFile = oWS.SpecialFolders("Desktop"^) ^& "\Ilumina.lnk"
echo Set oLink = oWS.CreateLink(sLinkFile^)
echo oLink.TargetPath = "%INSTALL_DIR%ilumina.exe"
echo oLink.WorkingDirectory = "%INSTALL_DIR%"
echo oLink.Description = "Ilumina - Drawing App for Children"
echo oLink.IconLocation = "%INSTALL_DIR%ilumina.exe"
echo oLink.Save
) > "%VBS_FILE%"

cscript.exe "%VBS_FILE%"
del "%VBS_FILE%"

echo.
echo [✓] Installation complete!
echo.
echo Next steps:
echo   1. Double-click "Ilumina" on your desktop
echo   2. Or open this folder and double-click "run.bat"
echo   3. Or double-click "ilumina.exe"
echo.
echo To add more coloring pages:
echo   1. Open the "imgs" folder
echo   2. Add JPG or PNG images (1408x768 recommended)
echo   3. The app will automatically detect them!
echo.
echo Enjoy drawing! 🎨
echo.
pause

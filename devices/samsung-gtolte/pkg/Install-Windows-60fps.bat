@echo off
setlocal EnableDelayedExpansion
title Cheip OS SM-T295 - 60 FPS Secondary Display Setup (Windows)

echo ========================================================================
echo   Cheip OS (SM-T295) - PC to Tablet 60 FPS Display Installer (Windows)
echo   Uses USB NCM 172.16.42.1 + Virtual Display Driver (IDD) + Sunshine
echo   Zero ADB / Zero USB driver conflict!
echo ========================================================================
echo.

:: Check admin privileges for Virtual Display Driver (IDD) installation
net session >nul 2>&1
if %errorlevel% neq 0 (
    echo [!] Please right-click this script and choose "Run as administrator".
    echo     (Admin is needed once to install the Virtual Display Driver IDD.)
    pause
    exit /b 1
)

echo [1/4] Checking USB NCM connection to Samsung Tab A 8.0 (172.16.42.1)...
ping -n 1 -w 1200 172.16.42.1 >nul 2>&1
if %errorlevel% equ 0 (
    echo   [OK] Tablet reachable over USB cable at 172.16.42.1!
) else (
    echo   [NOTE] 172.16.42.1 not responding yet. Connect USB cable and assign
    echo          "Microsoft -> UsbNcm Host Device" in Device Manager if needed.
)

echo.
echo [2/4] Installing Virtual Display Driver (MttVDD / IDD) and Sunshine via winget...
where winget >nul 2>&1
if %errorlevel% neq 0 (
    echo   [!] winget not found. Install manually:
    echo       1. Virtual Display Driver: https://github.com/VirtualDrivers/Virtual-Display-Driver/releases
    echo       2. Sunshine:               https://github.com/LizardByte/Sunshine/releases
    pause
    exit /b 1
)

winget install --id LizardByte.Sunshine --exact --accept-package-agreements --accept-source-agreements
echo.
echo   Downloading latest Virtual Display Driver (IDD) option list...
set "VDD_DIR=%SystemDrive%\IddSampleDriver"
if not exist "%VDD_DIR%" mkdir "%VDD_DIR%"
(
    echo 1
    echo 1280, 800, 60
    echo 800, 1280, 60
) > "%VDD_DIR%\option.txt"
echo   [OK] Wrote SM-T295 native 1280x800@60 and 800x1280@60 modes to %VDD_DIR%\option.txt

echo.
echo [3/4] Configuring Sunshine low-latency profile for SM-T295...
set "SUN_CFG=%ProgramFiles%\Sunshine\config\sunshine.conf"
if exist "%ProgramFiles%\Sunshine\config" (
    findstr /C:"cheip_gtolte" "%SUN_CFG%" >nul 2>&1 || (
        >> "%SUN_CFG%" echo.
        >> "%SUN_CFG%" echo # cheip_gtolte SM-T295 60 FPS low-latency preset
        >> "%SUN_CFG%" echo min_threads = 2
        >> "%SUN_CFG%" echo fps = [60]
        >> "%SUN_CFG%" echo resolutions = [1280x800, 800x1280]
        >> "%SUN_CFG%" echo lan_encryption_mode = 0
    )
    echo   [OK] Updated %SUN_CFG%
) else (
    echo   [NOTE] Start Sunshine once, then re-run or open https://localhost:47990
)

echo.
echo [4/4] Installing Virtual Display Driver (if not installed)...
winget install --id VirtualDrivers.Virtual-Display-Driver --accept-package-agreements --accept-source-agreements >nul 2>&1
if %errorlevel% neq 0 (
    echo   [NOTE] Opening Virtual-Display-Driver releases page in browser for 1-click MSI...
    start "" "https://github.com/VirtualDrivers/Virtual-Display-Driver/releases/latest"
)

echo.
echo ========================================================================
echo   SETUP COMPLETE!
echo   1. Open Sunshine Web UI: https://localhost:47990
echo   2. Select the Virtual Display (1280x800 @ 60 Hz) in Windows Display Settings.
echo   3. On your Tab A 8.0, open Gadgets -^> PC -^> Secondary Monitor / Start 60 FPS
echo      (or open http://172.16.42.1:8081/mirror on PC to control the tablet!).
echo ========================================================================
pause

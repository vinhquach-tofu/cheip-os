@echo off
setlocal enabledelayedexpansion
title Cheip OS 1-Click Installer - Samsung SM-T295 (gtolte)

echo ==============================================================
echo   Cheip OS Full ROM 1-Click Installer - Samsung SM-T295
echo   Linux 7.2.8 + 60 FPS Skia Shell (All-in-One Complete Build)
echo ==============================================================
echo.
echo [Luu y / Notice]
echo  - May phai duoc Unlock Bootloader va cai san lk2nd (Odin3).
echo  - Neu lan dau cai tu Android: dung Odin3 flash file trong thu muc:
echo      odin\lk2nd-gtolte-vbmeta-odin.tar  (o muc AP)
echo  - Sau do giu NUT NGUON + GIAM AM LUONG (Power + Vol-) de vao lk2nd Fastboot.
echo.

set "ROOT=%~dp0"
set "FB="

where fastboot >nul 2>&1 && set "FB=fastboot"
if not defined FB if exist "%ROOT%fastboot.exe" set "FB=%ROOT%fastboot.exe"
if not defined FB if exist "%ROOT%tools\platform-tools\fastboot.exe" set "FB=%ROOT%tools\platform-tools\fastboot.exe"

if not defined FB (
    echo [!] Khong tim thay fastboot.exe tren may.
    set /p DL="Ban co muon tu dong tai Google Platform-Tools (~7 MB)? [Y/N]: "
    if /i "!DL!"=="Y" (
        echo [*] Dang tai Google platform-tools...
        mkdir "%ROOT%tools" 2>nul
        powershell -NoProfile -Command "Invoke-WebRequest -Uri 'https://dl.google.com/android/repository/platform-tools-latest-windows.zip' -OutFile '%ROOT%tools\pt.zip'; Expand-Archive -Path '%ROOT%tools\pt.zip' -DestinationPath '%ROOT%tools' -Force; Remove-Item '%ROOT%tools\pt.zip' -Force"
        if exist "%ROOT%tools\platform-tools\fastboot.exe" (
            set "FB=%ROOT%tools\platform-tools\fastboot.exe"
        )
    )
)

if not defined FB (
    echo [X] Khong tim thay fastboot.exe! Hay cai platform-tools va thu lai.
    pause
    exit /b 1
)

echo [*] Dung fastboot: %FB%
echo [*] Hay cam cap USB vao Samsung SM-T295 o che do lk2nd Fastboot (Power + Vol-)...
echo.
pause

"%FB%" devices | findstr /i "fastboot" >nul
if errorlevel 1 (
    echo [X] Khong tim thay thiet bi o che do Fastboot!
    echo     Kiem tra lai driver Samsung/Android USB va che do lk2nd (Power + Vol-).
    "%FB%" devices
    pause
    exit /b 1
)

echo [*] Thiet bi da ket noi! Dang kiem tra man hinh (lk2nd:panel)...
"%FB%" getvar lk2nd:panel 2>&1
echo     (Neu thay "jd9367": khi khoi dong o menu lk2nd hay chon "Cheip OS (JD9367 Panel)".)
echo     (Neu thay "ili9881c": mac dinh tu boot luon, khong can chon gi!)
echo.
echo [CANH BAO / WARNING]
echo   Qua trinh flash se XOA SACH du lieu trong phan vung cache va userdata!
echo   (Full ROM da tich hop san Linux 7.2.8 + 60 FPS Skia Shell + Tieng Viet.)
echo.
set /p GO="Tiep tuc cai dat Cheip OS Full ROM ngay bay gio? [Y/N]: "
if /i not "%GO%"=="Y" (
    echo Da huy cai dat.
    pause
    exit /b 0
)

echo.
echo [1/3] Flashing cache (Linux 7.2.8 Kernel + DTBs)...
"%FB%" flash cache "%ROOT%images\cheip-gtolte-cache.simg"
if errorlevel 1 (
    echo [X] Loi khi flash cache!
    pause
    exit /b 1
)

echo.
echo [2/3] Flashing userdata (Cheip OS 60 FPS Full RootFS — doi 1-2 phut)...
"%FB%" flash userdata "%ROOT%images\cheip-gtolte-userdata.simg"
if errorlevel 1 (
    echo [X] Loi khi flash userdata!
    pause
    exit /b 1
)

echo.
echo [3/3] Khoi dong lai vao Cheip OS...
"%FB%" reboot

echo.
echo ==============================================================
echo   HOAN TAT / DONE! Cheip OS dang khoi dong tren SM-T295!
echo   - Mat khau PIN / SSH mac dinh: 147147
echo   - Doi Tieng Viet: Settings - System - Languages - Tieng Viet
echo   - Cap nhat 1 cham sau nay: Cai dat - He thong - Cap nhat
echo ==============================================================
pause

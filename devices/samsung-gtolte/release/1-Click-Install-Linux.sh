#!/usr/bin/env sh
# Cheip OS 1-Click Installer for Linux / macOS — Samsung SM-T295 (gtolte)
set -eu

ROOT="$(cd "$(dirname "$0")" && pwd)"

echo "=============================================================="
echo "  Cheip OS Full ROM 1-Click Installer — Samsung SM-T295"
echo "  Linux 7.2.8 + 60 FPS Skia Shell (All-in-One Complete Build)"
echo "=============================================================="
echo ""
echo "First time from Android? Flash odin/lk2nd-gtolte-vbmeta-odin.tar first."
echo "Hold Power + Vol- to enter lk2nd Fastboot and plug USB."
echo ""

if ! command -v fastboot >/dev/null 2>&1; then
    echo "[X] 'fastboot' not found! Install android-tools / platform-tools first."
    exit 1
fi

echo "[*] Checking connected Fastboot devices..."
fastboot devices
if ! fastboot devices | grep -qi fastboot; then
    echo "[X] No Fastboot device detected. Boot SM-T295 into lk2nd (Power + Vol-) and retry."
    exit 1
fi

echo "[*] Checking panel variant (lk2nd:panel)..."
fastboot getvar lk2nd:panel 2>&1 || true
echo "    (If panel is 'jd9367': select 'Cheip OS (JD9367 Panel)' in lk2nd boot menu!)"
echo "    (If panel is 'ili9881c': boots automatically by default.)"

echo ""
echo "WARNING: Flashing overwrites 'cache' and 'userdata' partitions completely!"
printf "Continue installing Cheip OS Full ROM? [y/N]: "
read -r ANS
case "$ANS" in
    y|Y|yes|YES) ;;
    *) echo "Cancelled."; exit 0 ;;
esac

echo ""
echo "[1/3] Flashing cache (Linux 7.2.8 Kernel + DTBs)..."
fastboot flash cache "$ROOT/images/cheip-gtolte-cache.simg"

echo ""
echo "[2/3] Flashing userdata (Cheip OS 60 FPS Full RootFS)..."
fastboot flash userdata "$ROOT/images/cheip-gtolte-userdata.simg"

echo ""
echo "[3/3] Rebooting into Cheip OS..."
fastboot reboot

echo ""
echo "=============================================================="
echo "  DONE! Cheip OS is booting on Samsung SM-T295!"
echo "  Default PIN & SSH password: 147147 (ssh cheip@172.16.42.1)"
echo "=============================================================="

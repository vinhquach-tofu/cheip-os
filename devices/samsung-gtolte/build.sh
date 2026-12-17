#!/bin/sh
# Builds the SM-T295 (samsung-gtolte) mainline 7.2.8 kernel and device package.
#   build.sh <pmaports-dir> <repo-dir>
set -eu

APORTS="${1:-$(pmbootstrap config aports)}"
REPO="${2:-$(cd "$(dirname "$0")/../.." && pwd)}"
DEV="$REPO/devices/samsung-gtolte"

mkdir -p "$APORTS/device/testing"
rm -rf "$APORTS/device/testing/linux-samsung-gtolte" "$APORTS/device/testing/device-samsung-gtolte"
cp -r "$DEV/pmaports/linux-samsung-gtolte" "$APORTS/device/testing/"
cp -r "$DEV/pmaports/device-samsung-gtolte" "$APORTS/device/testing/"
cp "$DEV/kernel/panel-samsung-gtowifi-jd9367-txd.c" \
   "$DEV/kernel/0001-drm-panel-add-samsung-gtowifi-jd9367-txd.patch" \
   "$DEV/kernel/0003-PM-QoS-gtolte-hold-2000us-runtime-cpu-latency.patch" \
   "$DEV/kernel/gtolte-cheip.config" \
   "$APORTS/device/testing/linux-samsung-gtolte/"

pmbootstrap config device samsung-gtolte
pmbootstrap checksum linux-samsung-gtolte device-samsung-gtolte
pmbootstrap -y build --arch aarch64 linux-samsung-gtolte device-samsung-gtolte

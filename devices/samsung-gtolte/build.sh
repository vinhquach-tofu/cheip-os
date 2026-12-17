#!/bin/sh
# Builds the SM-T295 (samsung-gtolte) mainline 7.2.8 kernel and device package.
#   build.sh <pmaports-dir> <repo-dir>
set -eu

APORTS="${1:-$(pmbootstrap config aports)}"
REPO="${2:-$(cd "$(dirname "$0")/../.." && pwd)}"
DEV="$REPO/devices/samsung-gtolte"
KCOMMIT="bfc65082a3642a2f1448e942e573fea4f51518d9"
KBRANCH="gtowifi/android-7.2.8-r21"
KTAR="linux-msm89x7-${KCOMMIT}.tar.gz"

mkdir -p "$APORTS/device/testing"
rm -rf "$APORTS/device/testing/linux-samsung-gtolte" "$APORTS/device/testing/device-samsung-gtolte"
cp -r "$DEV/pmaports/linux-samsung-gtolte" "$APORTS/device/testing/"
cp -r "$DEV/pmaports/device-samsung-gtolte" "$APORTS/device/testing/"
cp "$DEV/kernel/panel-samsung-gtowifi-jd9367-txd.c" \
   "$DEV/kernel/0001-drm-panel-add-samsung-gtowifi-jd9367-txd.patch" \
   "$DEV/kernel/0003-PM-QoS-gtolte-hold-2000us-runtime-cpu-latency.patch" \
   "$DEV/kernel/gtolte-cheip.config" \
   "$APORTS/device/testing/linux-samsung-gtolte/"

# Fetch kernel source via git shallow clone + archive (avoids codeload.github.com 429)
if [ ! -f "$APORTS/device/testing/linux-samsung-gtolte/$KTAR" ]; then
	KTMP="$(mktemp -d)"
	git clone --depth 1 --single-branch -b "$KBRANCH" https://github.com/yarons/linux_msm89x7.git "$KTMP/linux"
	git -C "$KTMP/linux" archive --format=tar.gz --prefix="linux_msm89x7-${KCOMMIT}/" HEAD \
		-o "$APORTS/device/testing/linux-samsung-gtolte/$KTAR"
	rm -rf "$KTMP"
fi

pmbootstrap config device samsung-gtolte
pmbootstrap checksum linux-samsung-gtolte device-samsung-gtolte
WORK_LOG="$(pmbootstrap config work)/log.txt"
(
	while sleep 45; do
		[ -f "$WORK_LOG" ] && echo "=== pmbootstrap progress ===" && tail -n 3 "$WORK_LOG"
	done
) &
MON_PID=$!
trap 'kill "$MON_PID" 2>/dev/null || true' EXIT
pmbootstrap -y build --arch aarch64 linux-samsung-gtolte device-samsung-gtolte
kill "$MON_PID" 2>/dev/null || true

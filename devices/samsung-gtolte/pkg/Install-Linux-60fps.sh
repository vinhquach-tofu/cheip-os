#!/bin/sh
# Cheip OS (SM-T295) - Linux Desktop to Tablet 60 FPS Secondary Display Streamer
# Creates/uses a 1280x800@60 virtual display and streams low-latency H.264 over
# USB NCM (172.16.42.1:5600) to gtolte-pc-display on the tablet (Venus HW decode).
set -eu

TABLET_IP="${1:-172.16.42.1}"
PORT="${2:-5600}"
RES="${3:-1280x800}"
FPS="${4:-60}"

echo "========================================================================"
echo "  Cheip OS (SM-T295) - Linux 60 FPS Secondary Display Streamer"
echo "  Target: ${TABLET_IP}:${PORT} (${RES} @ ${FPS} fps)"
echo "========================================================================"

if ! command -v ffmpeg >/dev/null 2>&1; then
	echo "[!] ffmpeg is required. Install with your package manager:"
	echo "    sudo apt install ffmpeg   # Debian/Ubuntu"
	echo "    sudo pacman -S ffmpeg     # Arch"
	echo "    sudo apk add ffmpeg       # Alpine"
	exit 1
fi

if ! ping -c 1 -W 2 "$TABLET_IP" >/dev/null 2>&1; then
	echo "[!] Cannot reach tablet at $TABLET_IP. Connect USB cable first."
	exit 1
fi

# Detect best low-latency H.264 encoder available on the Linux host
ENC_ARGS="-c:v libx264 -preset ultrafast -tune zerolatency -b:v 8000k -maxrate 10000k -bufsize 2000k -g $FPS"
if ffmpeg -hide_banner -encoders 2>/dev/null | grep -q "h264_vaapi" && [ -e /dev/dri/renderD128 ]; then
	echo "[i] Using VAAPI hardware H.264 encoder (/dev/dri/renderD128)"
	HW_PRE="-vaapi_device /dev/dri/renderD128"
	VF_ARGS="-vf format=nv12,hwupload"
	ENC_ARGS="-c:v h264_vaapi -b:v 8000k -g $FPS"
elif ffmpeg -hide_banner -encoders 2>/dev/null | grep -q "h264_nvenc"; then
	echo "[i] Using NVIDIA NVENC hardware H.264 encoder"
	HW_PRE=""
	VF_ARGS="-vf format=yuv420p"
	ENC_ARGS="-c:v h264_nvenc -preset p1 -tune ull -b:v 8000k -g $FPS"
else
	echo "[i] Using libx264 ultrafast zerolatency encoder"
	HW_PRE=""
	VF_ARGS="-vf format=yuv420p"
fi

DISP="${DISPLAY:-:0.0}"
OFFSET="${CHEIP_DISPLAY_OFFSET:-0,0}"
echo "[i] On tablet, start receiver via Gadgets -> PC -> Start 60 FPS Display Receiver"
echo "    (or: ssh cheip@${TABLET_IP} 'doas /usr/libexec/cheip/gtolte-pc-display start')"
echo "[i] Streaming ${RES} from DISPLAY=${DISP}+${OFFSET} to rtp://${TABLET_IP}:${PORT} ... (Ctrl+C to stop)"

# shellcheck disable=SC2086
exec ffmpeg -hide_banner -loglevel warning \
	$HW_PRE \
	-f x11grab -framerate "$FPS" -video_size "$RES" -i "${DISP}+${OFFSET}" \
	$VF_ARGS $ENC_ARGS \
	-f rtp "rtp://${TABLET_IP}:${PORT}?pkt_size=1200"

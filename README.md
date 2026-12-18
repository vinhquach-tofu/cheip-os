<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS for Samsung Galaxy Tab A 8.0 (2019) LTE (SM-T295 / samsung-gtolte)" width="100%">
</p>

<h1 align="center">Cheip OS — Samsung Galaxy Tab A 8.0 (2019) LTE (SM-T295)</h1>

<p align="center">
  <b>Mainline Linux 7.2.8 · Adreno 504 Skia 60 FPS · Zero-Bloat Super-Gadget Tablet OS</b><br>
  Maintained fork of <a href="https://github.com/cheipstudio-cmyk/cheip-os">cheipstudio-cmyk/cheip-os</a> tailored specifically for <code>samsung-gtolte</code> (SM-T295 / Qualcomm SDM429).
</p>

<p align="center">
  <a href="https://github.com/vinhquach-tofu/cheip-os/releases/tag/gtolte-dev"><img src="https://img.shields.io/badge/Download-gtolte--dev%20Release-1f6feb?style=for-the-badge&logo=github" alt="Download SM-T295 Release"></a>
  <a href="#installation-guide-sm-t295"><img src="https://img.shields.io/badge/Install-Step%20by%20Step%20Guide-2ea043?style=for-the-badge" alt="Installation Guide"></a>
  <a href="devices/samsung-gtolte/README.md"><img src="https://img.shields.io/badge/Device-samsung--gtolte-8957e5?style=for-the-badge" alt="Device Notes"></a>
</p>

---

## Why This Fork?

Turn an aging 2019 **Samsung Galaxy Tab A 8.0 LTE (SM-T295, Snapdragon 429, 2 GB RAM)** into a silky-smooth **60 FPS mainline Linux tablet & PC companion** — running at ~180 MB idle RAM with modern GPU rendering, Android app support via Waydroid, and a built-in zero-bloat **Gadgets & PC Tools** suite.

Built on top of the awesome [Cheip OS](https://github.com/cheipstudio-cmyk/cheip-os) shell & postmarketOS base by [Cheip Studio](https://cheipstudio.org), with dedicated SM-T295 kernel, display, audio, camera, USB gadget, and 60 FPS UX enhancements.

---

## Hardware Status — SM-T295 (`samsung-gtolte`)

| Component | Status | Notes |
|---|---|---|
| **Kernel** | Working | Mainline **Linux 7.2.8** (`arm64`, Cortex-A53 tuned, `zram` + thermal profiles) |
| **Display & GPU** | Working | Both **ILI9881C-LD** and **JD9367-TXD** panels (`800×1280` @ **60 FPS** via Adreno 504 + Skia GLES) |
| **Touchscreen** | Working | Full multi-touch, double-tap sleep/wake, 3-finger swipe-down screenshot, Touch Lock |
| **Wi-Fi (2.4 / 5 GHz)** | Working | `wcn36xx` with firmware auto-extraction + automatic NTP clock sync on connect |
| **Bluetooth** | Working | `BT_BREDR`, `RFCOMM`, `HIDP` enabled for audio & keyboards |
| **Audio (Speakers & Jack)** | Working | ALSA UCM2 routing, Bluetooth auto-switch |
| **Cameras (Rear 8 MP + Front 2 MP)** | Working | Rear SK Hynix `HI-846` + `DW9714` VCM autofocus (`GC8034` DTB also included) & Front `GC2375H` |
| **Sensors** | Working | Accelerometer auto-rotate + smart corner rotate button, `qcom-smgr-prox` Pocket Mode |
| **Battery & Charging** | Working | `pmi632-charger` percentage + voltage smoothing + **80% / 85% Battery Charge Limit** |
| **USB Gadget (ConfigFS)** | Working | USB NCM SSH (`172.16.42.1`), single-drive MTP File Transfer, **USB HID Keyboard/Mouse/Macro Deck** (`CONFIG_USB_CONFIGFS_F_HID=y`), USB Wi-Fi Tethering, `CONFIG_USB_CONFIGFS_F_UVC=m` ready |
| **Video Codec** | Working | Qualcomm **Venus** hardware H.264 (`/dev/video7`) for lightweight Screen Recording |
| **Android Apps (Waydroid)** | Working | Optional on-demand container with **Auto-Hibernate** (reclaims RAM back to ~180 MB when idle) |

---

## SM-T295 Super-Tablet & PC Companion Features (~0 MB Idle RAM)

All additions run on-demand or event-driven with zero resident background bloat:

- **60 FPS Deep Performance Tuning**: Async background `Store::save()` & coalesced backlight writer, non-overlapping Quick Settings brightness slider, two-stage Quick Settings swipe-up (collapses tiles before closing shade), **3 Performance Profiles** (`Cool` / `Balanced` / `60 FPS Performance`), and **1-tap Clean RAM / Cool Down**.
- **Phone-Like Daily Conveniences**:
  - **Battery Charge Limit** (80% / 85% / Off) using SM-T295 `pmi632-charger` sysfs.
  - **Built-in Vietnamese Telex** toggle directly on the virtual keyboard bar (`VI` / `EN`) and Settings.
  - **1-Tap Screenshot** tile + **3-Finger Swipe-Down** gesture.
  - **Hardware Screen Recorder** (Qualcomm Venus H.264 `/dev/video7` with clean fallback) saving to `~/Movies/`.
  - **Status Bar Horizontal Brightness Swipe** + smooth Quick Settings slider.
  - **Smart Floating Rotation Button** when Auto-Rotate is off.
  - **Smart Pocket Mode** (`qcom-smgr-prox` proximity check prevents accidental double-tap wake).
  - **Hold Volume Up/Down** while screen is off to skip music tracks.
  - **Touch Lock** for videos (unlock via `Vol+` + `Vol−`, Power key, or hold badge).
  - **Caffeine**, **Reading / Grayscale Mode**, **E-Reader Mode** (Grayscale + Caffeine + Rotate Lock + Volume-key page turn), **Sleep Timer** (15/30/45/60 min), **Bedtime Routine** (23:00–07:00), **Auto NTP Clock Sync**, **Zero-RAM `/etc/hosts` Ad Blocker**, and **Floating Mini Calculator / Quick Note**.
  - **StandBy Desk Clock & Digital Photo Frame** when charging in landscape.
  - **1-Tap Wi-Fi OTA Updates** straight from this fork's `gtolte-dev` GitHub Release.
- **Built-in Gadgets & PC Tools Hub** (`Gadgets` app):
  - **USB HID Macro Deck, Numpad & Touchpad**: Plug into any Windows/Linux/macOS PC over USB — zero PC driver needed!
  - **Wi-Fi Web File Drop**: 1-tap local AirDrop-style upload/download & clipboard web page on `:8080` (0 MB RAM when stopped).
  - **PC Sensor Panel & PC Media Remote** + **Secondary Monitor Client Launcher**.
  - **Legitimate Home Network Toolkit**: Wi-Fi Channel & Signal Analyzer (`2.4/5 GHz`, dBm), Home LAN Device Scanner, Ping, **1-Tap Wake-on-LAN** to wake your PC, and Saved Wi-Fi password viewer.

---

## Downloads

All prebuilt binaries, kernels, scripts, and flashable SM-T295 images are published automatically by GitHub Actions to:

**[Releases -> `gtolte-dev`](https://github.com/vinhquach-tofu/cheip-os/releases/tag/gtolte-dev)**

| File in `gtolte-dev` | Purpose |
|---|---|
| `cheip-gtolte-cache.simg.xz` | `/boot` partition image (Linux 7.2.8 + initramfs + `extlinux.conf` for both panels) |
| `cheip-gtolte-userdata.simg.xz` | Full Cheip OS rootfs sparse image for `fastboot flash userdata` |
| `cheip-gtolte-temp-debug-<panel>.img` | Optional RAM-only test boot image (does not touch eMMC; telnet at `172.16.42.1`) |
| `cheip-shell-aarch64-skia` | Latest 60 FPS Skia GPU shell binary (also used by 1-tap Wi-Fi OTA) |
| `gtolte-system-scripts.tar.gz` | Latest helper/USB/WebDrop/firmware scripts (applied automatically by OTA) |
| `gtolte-kernel-7.2.8.tar.gz` | Standalone Linux 7.2.8 kernel + DTBs + modules (`F_HID=y`, `F_UVC=m`, `BT_BREDR`, cameras) |

---

## Installation Guide (SM-T295)

> **Warning**: Unlocking the bootloader and flashing `cache` + `userdata` **erases all data on the tablet**. Proceed at your own risk and back up important data & IMEI/EFS partitions first!

### 1. Prerequisites
- **Samsung Galaxy Tab A 8.0 (2019) LTE (`SM-T295`)** (Binary 6 bootloader supported).
- USB data cable + Windows/Linux PC with **Odin3** (or Heimdall) and **Android Platform-Tools (`fastboot`)**.
- Download the latest files from **[`gtolte-dev` Release](https://github.com/vinhquach-tofu/cheip-os/releases/tag/gtolte-dev)**.

### 2. Unlock Bootloader & Back Up IMEI/EFS (Recommended)
1. In Samsung Android, enable **Developer Options -> OEM Unlocking**.
2. Power off the tablet, hold **Vol+ + Vol−** and plug in USB to enter **Download Mode**, then long-press **Vol+** to unlock the bootloader (this wipes Android).
3. *(Strongly recommended)* Back up your `efs`, `modemst1`, and `modemst2` partitions (via TWRP or `dd`) and store them safely on your PC before replacing the OS.

### 3. Flash Disabled `vbmeta` + Binary 6 Patched `lk2nd`
1. Enter Samsung **Download Mode** (**Vol+ + Vol−** while plugging USB).
2. Flash the SM-T295 Binary 6 patched `lk2nd` (`lk2nd-gtolte-vbmeta-odin.tar` or disabled `vbmeta` + `lk2nd-gtolte-odin.tar` in **AP/BOOT**) using **Odin3**.
3. Reboot holding **Power + Vol−** to enter **`lk2nd` fastboot mode**.
4. Check which display panel your tablet has:
   ```sh
   fastboot getvar lk2nd:panel
   ```
   You will see either `ili9881c-ld` or `jd9367-txd`.

### 4. (Optional) Safe RAM Test Boot First
Test Linux 7.2.8 without modifying `cache` or `userdata`:
```sh
fastboot boot cheip-gtolte-temp-debug-ili9881c.img
# or for JD9367 panel:
# fastboot boot cheip-gtolte-temp-debug-jd9367.img
```
Wait ~15 seconds and verify display + USB network (`172.16.42.1`).

### 5. Permanent Flash to eMMC (`cache` + `userdata`)
1. Decompress the downloaded `.xz` images (using 7-Zip on Windows or `xz -dk` on Linux):
   ```sh
   xz -dk cheip-gtolte-cache.simg.xz cheip-gtolte-userdata.simg.xz
   ```
2. In `lk2nd` fastboot mode, flash both partitions and reboot:
   ```sh
   fastboot flash cache cheip-gtolte-cache.simg
   fastboot flash userdata cheip-gtolte-userdata.simg
   fastboot reboot
   ```
   - `extlinux.conf` in `cache` includes boot entries for **both** `ili9881c` (default) and `jd9367` panels (use Volume keys in `lk2nd` menu if you have `jd9367`, or set `DEFAULT cheip-jd9367` in `/boot/extlinux/extlinux.conf`).

### 6. First Boot, USB SSH & Windows Driver Tip
- **Default Lock PIN / SSH password**: `147147` (user `cheip`, host IP over USB: `172.16.42.1`).
- **Windows USB NCM Driver Tip**: If Windows shows an unknown "USB Ethernet/RNDIS" or "CDC NCM" device in Device Manager -> right-click -> **Update driver -> Browse my computer -> Let me pick -> Network adapters -> Microsoft -> UsbNcm Host Device**. Then connect with:
  ```sh
  ssh cheip@172.16.42.1
  ```
- **Switch to 60 FPS Skia Binary (if flashing base image)**: Once connected to Wi-Fi, open **Settings -> System -> Updates -> Check** to pull the latest Skia 60 FPS shell & scripts in 1 tap — or copy `cheip-shell-aarch64-skia` over SSH!

### 7. Updating Over Wi-Fi (1-Tap OTA)
No cables needed for future updates:
1. Connect to Wi-Fi.
2. Open **Settings -> System -> Updates** and tap **Check for updates**.
3. Tap **Install** — the tablet verifies SHA-256 against `vinhquach-tofu/cheip-os` (`gtolte-dev`), updates the Skia 60 FPS shell and system scripts automatically, and restarts cleanly!

To also update the Linux 7.2.8 kernel tarball (`gtolte-kernel-7.2.8.tar.gz`) over SSH:
```sh
scp gtolte-kernel-7.2.8.tar.gz cheip@172.16.42.1:/tmp/
ssh cheip@172.16.42.1 "doas tar -xzf /tmp/gtolte-kernel-7.2.8.tar.gz -C / && doas sync && doas reboot"
```

---

## Build from Source & CI

GitHub Actions workflows in `.github/workflows/`:
- **`Build Cheip Shell (aarch64 Skia + Double-Tap)`** — builds Cortex-A53 Skia GLES binary + `gtolte-system-scripts.tar.gz` and publishes to `gtolte-dev`.
- **`Build Linux 7.2.8 Kernel (SM-T295 gtolte)`** — compiles mainline Linux 7.2.8 + SM-T295 DTBs (`ili9881c`, `jd9367`, `gc8034`) + modules and publishes `gtolte-kernel-7.2.8.tar.gz` to `gtolte-dev`.
- **`Build Cheip OS for Samsung SM-T295 (gtolte)`** — builds full flashable `cache` + `userdata` sparse images and publishes to `gtolte-dev`.

Local development & unit tests:
```sh
cd shell
cargo test --no-default-features --features screens --lib
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```

---

## Upstream Attribution & Credits

- **Upstream OS & Shell**: [**cheipstudio-cmyk/cheip-os**](https://github.com/cheipstudio-cmyk/cheip-os) by [Cheip Studio](https://cheipstudio.org) — please support the original author if you enjoy Cheip OS!
- **Mainline Linux 7.2.8 SDM429/MSM89x7 tree**: `yarons/linux_msm89x7` (`gtowifi/android-7.2.8-r21`)
- **SM-T290/T295 panel, venus, ramoops, ALSA UCM2 & firmware bring-up**: adapted from `Kerem4838/debian-on-gtowifi`
- **Secondary bootloader**: `msm8916-mainline/lk2nd`
- **Base & UI**: [postmarketOS](https://postmarketos.org), [Slint](https://slint.dev), [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons)

## License

[GPL-3.0-or-later](LICENSE). Experimental community port; not affiliated with Samsung Electronics or Qualcomm. Use at your own risk.

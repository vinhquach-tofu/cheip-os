# Samsung Galaxy Tab A 8.0 (2019) LTE (`samsung-gtolte` / SM-T295)

Experimental Cheip OS port for the Samsung Galaxy Tab A 8.0 (2019) LTE (`SM-T295`, Wingtech `P81081`, Qualcomm Snapdragon 429 / `SDM429`, Adreno 504, 2 GB RAM, 32 GB eMMC).

## Credits & Upstream Base

- Mainline kernel 7.2.8: `yarons/linux_msm89x7` (`gtowifi/android-7.2.8-r21`)
- Display panel (`jd9367_wxga_video_txd`), `ramoops`, `venus`, `s2idle` QoS, ALSA UCM2 & firstboot firmware extraction: adapted from `Kerem4838/debian-on-gtowifi`
- Secondary bootloader: `msm8916-mainline/lk2nd` patched with `lk2nd,match-bootloader = "T295*"`

## Boot & Bring-up Flow

1. Unlock bootloader in Samsung Download Mode (erases all data).
2. Flash patched `lk2nd-gtolte-odin.tar` to `BOOT` via Odin3 (or `lk2nd-gtolte-vbmeta-odin.tar` if AVB requires disabled `vbmeta`).
3. Enter `lk2nd` fastboot (**Power + Vol-**) and inspect the panel string:
   ```sh
   fastboot getvar lk2nd:panel
   ```
4. **Temp boot over USB (in RAM):**
   ```sh
   fastboot boot cheip-gtolte-temp-debug-<jd9367|ili9881c>.img
   ```
   Verify display, USB network (`172.16.42.1`), and `telnet 172.16.42.1`.
5. **Permanent install to eMMC:**
   ```sh
   xz -dk cheip-gtolte-cache.simg.xz cheip-gtolte-userdata.simg.xz
   fastboot flash cache cheip-gtolte-cache.simg
   fastboot flash userdata cheip-gtolte-userdata.simg
   fastboot reboot
   ```

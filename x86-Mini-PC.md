# x86-64 mini PC test machine

[Wiki home](Home) · Related: [kernel and image build](https://github.com/OpenHATOS/hatos/blob/main/docs/kernel-build.md), [testing](https://github.com/OpenHATOS/hatos/blob/main/docs/testing.md)

> **Source and status.** Installed boot and persistence results: [PR #425](https://github.com/OpenHATOS/hatos/pull/425), merged as [`c7990a1`](https://github.com/OpenHATOS/hatos/blob/c7990a1/docs/x86-mini-pc.md). Installed SSH and pointer results: [PR #435](https://github.com/OpenHATOS/hatos/pull/435), merged as [`89f4fd0`](https://github.com/OpenHATOS/hatos/blob/89f4fd0/docs/x86-mini-pc.md). PXE netboot and `modules=igc` notes: [PR #557](https://github.com/OpenHATOS/hatos/pull/557), merged as [`68ac728`](https://github.com/OpenHATOS/hatos/blob/68ac728/docs/x86-mini-pc.md). Last updated 2026-12-21. NIC MAC addresses are partly masked (`xx`) and the relay's Zigbee address is omitted.

This page records the physical x86-64 machine used to test HATOS on real
hardware, how it is wired, and what has and has not been verified. Facts are
marked **Verified** (seen on the machine or in a log), **Read from screen**
(from a low-resolution capture) or **Not verified**. Dates are 2026-12-10 unless
stated.

## Machine

| Item | Value |
| --- | --- |
| Vendor / model | HC Technology, Ltd. `HCAR5000-M1` (Read from screen). BIOS banner: `AR5000-MI 0.22 x64`. |
| Firmware | AMI Aptio setup, version 2.22.1282, built 2022-10-26, UEFI (Verified). Enter setup with `Del` or `Esc`. |
| CPU | AMD Ryzen 5 5600U with Radeon Graphics, 12 threads, 2.3 GHz (Verified). |
| Memory | 16 GiB DDR4-3200 (BIOS); Linux reports 15,705,916 kB usable (Verified). |
| Storage | One 512 GB NVMe drive (`nvme0n1`, about 477 GiB). The [live installer](#live-installer) replaced Fedora with HATOS on 2026-12-12. |
| Ethernet | Two NICs: Intel I225-V `1C:83:41:xx:xx:0F` (driver `igc`) and a second NIC `1C:83:41:xx:xx:10` (type Not verified). |
| Wi-Fi / Bluetooth | Realtek RTL8821CE at `0000:03:00.0` (`10ec:c821`). The Linux fallback's `rtw88_8821ce` driver and firmware load and expose `wlan0` (Verified 2026-12-11). Realtek Bluetooth radio `0bda:c821`. |
| Audio | C-Media USB audio device `0d8c:0014`, and the AMD HDMI HDA (`HD-Audio Generic`, HDMI 0–3). A kernel with `config/x86-sound.config` exposes both (`aplay -l`). |
| USB | Four xHCI controllers. The HID injector (below) is on a rear port of 05:00.3 (`usb 1-3` or `usb 1-4` depending on the port). |
| Serial | No COM1 cable. Kernels that only print to the legacy serial port show nothing on screen. |

The machine boots Linux 7.3.7 (Alpine netboot) to a root shell with working
Ethernet, NVMe and USB (Verified). `lsblk`, `lsusb` and `ip -br` are not in
Alpine's BusyBox, so use `/proc`, `/sys` and `ip -4 a`, or install `usbutils`
with `apk add`.

## Wiring and control from Kudzu

| Link | Detail |
| --- | --- |
| Power | A Zigbee relay named "Office Work Light" (SONOFF S31 Lite zb, IEEE `<relay IEEE address>`) on the HatchHome controller. Switch it with `hatchhome-cli set <relay IEEE address> --power on\|off`. The CLI cannot read live power state. |
| LAN | The cable is on the Intel I225-V (`1C:83:41:xx:xx:0F`). Native HATOS received `192.168.1.149/24` from DHCP and reached Kudzu over ICMP and TCP. |
| Screen | The machine's HDMI goes to a CA-FLINT4KP-PRO capture card plugged into Kudzu. Kudzu reads it at `/dev/v4l/by-id/usb-RUIPU-WIFI_CA-FLINT4KP-PRO_00000001-video-index0` (YUYV 1920x1080). "No signal found" means the machine is off. |
| Keyboard and mouse | An ESP32-S3 HID injector: its native USB port goes to the mini PC (shown as `1209:0001 HATOS HID Injector`, full speed), its CH340 UART goes to Kudzu (`/dev/serial/by-id/usb-1a86_USB_Serial-if00-port0`). See [tools/esp32s3-hid-injector](https://github.com/OpenHATOS/hatos/blob/main/tools/esp32s3-hid-injector/README.md). The firmware has no `Del` key, so use `esc` to enter BIOS setup. Arrow keys, `enter`, `esc` and `f4` work in the BIOS. Every `hid.py` run resets the injector. |

## BIOS settings that matter

- **Boot order:** NVMe first since 2026-12-12. For a one-time network boot,
  select **UEFI PXE IPv4**; the HTTP boot entry fails with
  `Start HTTP Boot over IPv4...` because DHCP gives no URL.
- **Ac Loss Control:** Advanced > AMD CBS > FCH Common Options > Ac Power Loss
  Options. It was `Reserved`. It was set to **Always On** and saved so the
  machine powers up when the relay restores power (verified).
- **Resume On Lan:** Enabled (Advanced > Power Configuration). Wake-on-LAN
  magic packets to `1C:83:41:xx:xx:0D`-`:13` did not wake the machine after a
  relay power cut (Verified); soft-off wake is Not verified.

## Network boot setup on Kudzu

1. **UniFi DHCP:** Network Boot enabled, server `192.168.1.199`, filename `ipxe.efi`.
2. **TFTP:** `dnsmasq` with `port=0` (DHCP and DNS off), `enable-tftp` and
   `tftp-root=/srv/tftp`, bound to Kudzu's LAN interface. UDP 69 is open in
   firewalld.
3. **iPXE:** `/srv/tftp/ipxe.efi` is a custom build of iPXE `snponly.efi` with an
   embedded script (`dhcp`, then `chain http://192.168.1.199:8080/boot.ipxe`), so
   it does not loop back to the DHCP-supplied filename.
4. **HTTP:** `python3 -m http.server 8080` in `~/netboot/http` on Kudzu (TCP 8080
   open). It serves `boot.ipxe` and the images. Swap the active image by editing
   `boot.ipxe`.

**Bench attempt, 2026-12-18 (verified after Ethernet reconnected).** Relay
power-on alone boots the installed NVMe system to the COSMIC greeter with the
default NVMe-first order; select a one-time PXE entry to netboot. An earlier
attempt returned to the menu because the Ethernet link was down: both Realtek
and Intel UEFI PXE IPv4 reported `Checking Media Presence... No Media Present`,
and the switch port had no link. After the Ethernet cable was reconnected, UEFI
PXE IPv4 Intel booted Alpine 3.25 and leased `192.168.1.148/24`.

Boot-menu findings, verified on the Flint:

- `F7` pressed repeatedly after a relay power cycle opens the AMI boot menu
  (`Entering Boot Menu...`). Entries, top to bottom: `HATOS (512GB SSD)`,
  `UEFI: PXE IPv4 Realtek PCIe GBE`, `UEFI: PXE IPv6 Realtek PCIe GBE`,
  `UEFI: PXE IPv4 Intel(R) Ethernet Controller I225-V`, the matching IPv6
  entry, and `Enter Setup`. The highlight starts on HATOS.
- From HATOS, three `KEY down` presses select `UEFI: PXE IPv4 Intel(R)
  Ethernet Controller I225-V`; Enter boots it. Single keys can be dropped
  (`ERR usb not configured`, `ERR usb write timeout`), so confirm the highlight
  on the Flint capture before pressing Enter.
- Enter with HATOS highlighted boots the installed NVMe system to the COSMIC
  greeter.

**Alpine netboot gotcha:** the Alpine initramfs does not load the Intel I225-V
driver by default and its DHCP step sees only the Realtek NIC, whose link is
down. Add `modules=igc` to the kernel command line so the Intel driver loads;
`ip=dhcp` then selects the interface whose link is up.

The mini PC was left powered off, as found (Flint `No signal found!`). The
`boot.ipxe` script was restored to its previous content.

## What has booted

| Image | Result |
| --- | --- |
| Alpine 3.25 netboot (`vmlinuz-lts`, `initramfs-lts`, `modloop-lts`, with `modules=igc`) | Booted to a `root` login with working network over the Intel I225-V (`192.168.1.148`) (Verified 2026-12-18). |
| `hatos-kernel-x86.efi` (Rust x86-64 kernel, [issue 185](https://github.com/OpenHATOS/hatos/issues/185)) | iPXE downloaded and started it. It prints only to COM1, so the screen showed nothing; the machine neither reset nor produced visible output (outcome Not verified). |
| `build/x86-linux/boot.efi` (Linux with the QEMU config) | Booted; `simpledrm` and the framebuffer console printed the kernel log. It stalled waiting for a root disk because that config has no NVMe or NIC drivers (Verified). |
| `build/x86-netboot/hatos-netboot.efi` | Built with `scripts/build-x86-netboot.sh` (Linux 7.3.7 fallback kernel plus the full HATOS root as an initramfs, with NVMe, `r8169`, `e1000e` and `igc` drivers). Fetched over HTTP at 05:04:16 and **booted to the HATOS launcher** ("Applications": Console, System Monitor, Notes, Uptime Clock, Files, About) on the Flint capture (Verified). This is HATOS's own compositor and launcher, not COSMIC. |

COSMIC also runs on this machine on the HATOS Rust kernel. See
[COSMIC on the HATOS Rust kernel](#cosmic-on-the-hatos-rust-kernel-verified-2026-12-10).

## Wi-Fi on the Linux fallback

`just build-x86-cosmic-wifi` builds a Linux RAM boot with a sealed network
configuration, `iw`, `wpa_supplicant` and a supervised DHCP client. See
[provisioning and the wireless-only marker check](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#provision-a-cosmic-wi-fi-ram-boot).
On 2026-12-13 the mini PC joined automatically after USB unlock. With both
Ethernet links down, it fetched and returned a fresh marker from its Wi-Fi
lease, and HDMI showed the COSMIC greeter. The Rust NVMe desktop does not
yet drive the RTL8821CE. The manual test below used a separate userspace
overlay on 2026-12-11.

The RTL8821CE is `0000:03:00.0`, `10ec:c821`. A Linux fallback kernel built with
`config/x86-wifi.config` loads the driver and firmware:

```text
rtw88_8821ce 0000:03:00.0: Firmware version 24.11.0, H2C version 12
/sys/class/ieee80211/phy0
/sys/class/net/wlan0
```

The guest initramfs needs `wpa_supplicant`, `iw`, `libnl3`, `pcsc-lite-libs`
and the OpenSSL 3 libraries. The verified sequence:

```sh
iw dev wlan0 set type managed
iw dev wlan0 scan                 # HatchNet at 5180 MHz, -32 dBm
wpa_supplicant -B -i wlan0 -c /tmp/wpa.conf -Dnl80211
udhcpc -i wlan0                   # lease 192.168.1.56 from 192.168.1.1
```

The SSID and PSK come from the SOPS `HATCHNET_SSID` and `HATCHNET_PASS` values;
do not commit them. With both wired links down, `wget
http://192.168.1.199:8099/marker` returned `HATOS-MARKER-1797016573-24547` and
the HTTP server logged source `192.168.1.56` (Verified).

Kernel build for the COSMIC Linux image:

```sh
grep -v '^CONFIG_CMDLINE=' config/qemu-x86-64.config > /tmp/linux.config
grep -v '^CONFIG_CMDLINE=' config/x86-64-netboot.config >> /tmp/linux.config
cat config/x86-64-cosmic.config config/x86-wifi.config >> /tmp/linux.config
printf 'CONFIG_EXTRA_FIRMWARE_DIR="%s"\n' "$PWD/config/firmware" >> /tmp/linux.config
make -C linux O="$PWD/build/x86-wifi/kernel" ARCH=x86 \
    KCONFIG_ALLCONFIG=/tmp/linux.config allnoconfig
make -C linux O="$PWD/build/x86-wifi/kernel" ARCH=x86 -j"$(nproc)" bzImage
```

The built-in `CONFIG_CMDLINE` must not set `hatos.target`: the iPXE script sets
`hatos.target=cosmic-ssh.target`, and the built-in command line is appended.
`scripts/build-x86-netboot.sh` applies `config/x86-wifi.config` and embeds the
vendored firmware.

## CPU count and parallelism

In COSMIC Terminal, compare `nproc` with `/bin/hatos-cosmic-probe --cpus`.
The first reports the CPU affinity count. The second runs CPU-bound pthreads
and counts distinct hardware APIC IDs. The four-vCPU QEMU test checks both,
and the installed image smoke waits for the actual password field on both
NVMe slots.

The Rust kernel uses UEFI MP Services to find healthy, enabled processors
and a local APIC timer for preemption. If a processor times out at startup,
the kernel continues with those already online. Threads from one process can run in parallel.
The boot CPU serializes kernel work and switches between processes.

The RAM-only Ryzen 5 5600U boot reported 12 CPUs online. After USB login,
COSMIC Terminal showed `nproc` = 12 and the workload observed all 12 APIC
IDs. COSMIC Text Editor also accepted keyboard input. This did not replace
the kernel on the installed NVMe system.

## Native HD Audio

`just smoke-x86-rust-hda` checks the complete 750 Hz stereo tone sent through
`/dev/hatos-pcm` on QEMU `intel-hda` with `hda-duplex`. The Rust driver uses
the same 48 kHz S16LE interface as VirtIO sound, including exclusive open,
short writes and close-time drain. It handles direct stereo routes, not
USB audio or recording.
The smoke test also checks that a two-second pause without syscalls does
not replay buffered audio, even when the pause splits a stereo frame.

The first mini PC test fetched the EFI, but the screen stayed black. The
48-second Flint recording had no tone and the C920 was disconnected.
The next RAM-only COSMIC boot found codec `1002:aa01` but reported no
HDMI sink on pin 3. The other controller had no codecs.
Neither controller playback nor audible output is confirmed on this PC.
The front jack is C-Media USB, not HD Audio. The 2026-12-18 rerun is
recorded below; see the
[mini PC instructions](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#native-hd-audio)
for the microphone check and optional HTTP checkpoint.

## USB and HDMI audio bench measurements (2026-12-18)

T018: On Alpine 3.25 netboot (Linux 7.3.7-1-lts, `modules=igc`), `lsusb -v -d
0d8c:0014` on the mini PC reported the front-jack device as bus 3 device 2,
Full Speed (12 Mbps), `bcdUSB 1.10`, `bcdDevice 1.00`, C-Media Electronics
Inc. USB Audio Device. Configuration 1 has four interfaces:

- Interface 0, AudioControl, alternate 0: class 1, subclass 1, protocol 0,
  header `bcdADC 1.00` — USB Audio Class 1.0 (UAC1).
- Interface 1, AudioStreaming playback: alternate 0 with no endpoints;
  alternate 1 with EP 1 OUT (isochronous adaptive, 200-byte max packet,
  1 ms interval, sampling-frequency control), Format Type I, 2 channels,
  16-bit PCM, discrete 48000 and 44100 Hz.
- Interface 2, AudioStreaming capture: alternate 0 with no endpoints;
  alternate 1 with EP 2 IN (isochronous synchronous, 100-byte max packet,
  1 ms interval, sampling-frequency control), Format Type I, 1 channel,
  16-bit PCM, discrete 48000 and 44100 Hz.
- Interface 3, HID: alternate 0 with EP 7 IN (interrupt, 4-byte max packet,
  2 ms interval).

T019: Built `build/hda.efi` on 2026-12-18 with
`HATOS_X86_SMOKE_EFI_OUT="$PWD/build/hda.efi" just smoke-x86-rust-hda`
(QEMU PASS; sha256 `b85030205e5b057599e13cf5164baf4998cf432ccfc695567229e640158bee7a`)
and netbooted it on the mini PC while recording the Flint HDMI audio input and
the C920 microphone for 35 s. The console reported:

```text
HATOS HDA codec mask=0000000000000001
HATOS HDA codec=000000001002aa01
HATOS HDA codec mask=0000000000000000
HATOS HDA: no supported playback route
HATOS HDA: HDMI no sink detected pin=0000000000000003 dac=0000000000000002
HATOS HDA: drained bytes=0000000000060000
HATOS PCM userspace: PASS
HATOS x86 kernel: /init exit=0000000000000000
```

- Flint (HDMI digital audio): mean amplitude -94.4 dBFS, RMS -90.4 dBFS,
  peak -78.3 dBFS. Maximum 0.5 s 750 Hz amplitude -125.1 dBFS (silence).
- C920 webcam microphone: mean amplitude -31.6 dBFS, RMS -29.6 dBFS, peak
  -14.9 dBFS; maximum 0.5 s 750 Hz amplitude -50.5 dBFS. No 750 Hz tone.
- Earlier silence baselines: Flint mean -90.3 dBFS, C920 mean -30.7 dBFS
  (max -17.1 dBFS).

The fixture's 393216 bytes (`0x60000`, 2.048 s of 48 kHz stereo 16-bit PCM)
drained and the PCM userspace check passed, but the driver selected no audible
sink and neither recorder measured the 750 Hz tone. HDMI playback on the mini
PC remains not audible; the next work is the sink detection and display-side
audio path (T072/T073).

## Sound on the Linux fallback (verified 2026-12-11)

A kernel built with `config/x86-sound.config` loads both codecs:

```text
card 0: Generic [HD-Audio Generic], device 3: HDMI 0 [HDMI 0]
card 0: Generic [HD-Audio Generic], device 7: HDMI 1 [HDMI 1]
card 0: Generic [HD-Audio Generic], device 8: HDMI 2 [HDMI 2]
card 0: Generic [HD-Audio Generic], device 9: HDMI 3 [HDMI 3]
card 2: Device [USB Audio Device], device 0: USB Audio [USB Audio]
```

`aplay -D hw:0,3 /tmp/tone.wav` plays a 440 Hz WAV on every HDMI PCM without an
error. Capturing the HDMI audio through the CA-FLINT4KP-PRO USB audio device
(`arecord -D hw:0,0`) stayed at the noise floor (RMS 0.8, peak 4) for every PCM:
all `eld#0.*` entries report `monitor_present 0` and `eld_valid 0`, so the
capture sink advertises no audio and the GPU does not send an audio stream.
Audible HDMI audio is Not verified; it needs a monitor or sink that supplies an
ELD (or an `snd-aloop` loopback, which is not enabled).

Speaker output is verified. The C-Media USB audio on card 2 drives the front
headphone jack; with the `Speaker` control at 85%, `aplay -D hw:2,0
/tmp/tone.wav` (440 Hz) was recorded by the Kudzu webcam microphone at RMS
-6.6 dBFS, peak 0.0 dBFS, dominant 440 Hz (tonality 94494x).

The guest needs `alsa-utils` and `alsa-lib` (`aplay`, `speaker-test`, `amixer`,
`libasound.so.2`); they are not in the COSMIC payload yet.

## COSMIC on the HATOS Rust kernel (verified 2026-12-10)

The x86-64 Rust kernel booted the Alpine COSMIC payload on this machine over
iPXE, with HATOS PID 1. The Flint capture showed the COSMIC greeter, and the
HID injector logged in as `cosmic`. The panel and dock appeared. A click on
each dock icon opened COSMIC Terminal, COSMIC Text Editor and COSMIC Files, and
text typed through the injector appeared in the terminal.

Build and serve the image:

```sh
HATOS_X86_HARDWARE=1 HATOS_COSMIC_ROOT="$payload" just build-x86-cosmic
cp build/x86-cosmic/boot-hardware.efi ~/netboot/http/hatos-cosmic-hw.efi
```

`HATOS_X86_HARDWARE=1` adds the `x86-hardware` kernel feature (xHCI keyboard
and mouse, on-screen kernel log, Intel Ethernet) and writes `boot-hardware.efi`
(about 780 MiB, because the root filesystem is inside the image). The iPXE
script chains that file. The download takes about one minute.

What the hardware build does differently from the VM build:

- **Display.** With `hatos.firmware-display=1` on the kernel command line and no
  VirtIO GPU, the DRM card presents on the firmware's GOP framebuffer. The
  kernel reports the VirtIO GPU PCI identity so that Mesa uses the same
  software renderer and dumb buffers as in the VM. The kernel now sets a
  [boot-time GOP mode](#display-modes-and-frame-copy-cost).
  Each page flip copies the whole frame. There is no GPU driver.
- **Input.** Keyboard and mouse reports come from USB HID boot devices on the
  xHCI controllers. The driver polls the root ports, so a device that connects
  or resets after boot is found. External hubs are not supported.
- **Kernel log.** The log is drawn on the screen until the compositor presents
  its first frame. It wraps to the top of the screen instead of scrolling.
- **Memory.** The frame pool comes from the firmware memory map (16 GiB here).

That COSMIC session was not persistent, had no sound, ran on one CPU and
used 800x600. The later Ethernet test used a separate musl init.

### Display modes and frame copy cost

On 2026-12-12, the hardware image reached a logged-in COSMIC session at
1920x1080 in QEMU and on the mini PC via iPXE. The USB injector ran `uname -a`
in COSMIC Terminal and typed into Text Editor. The greeter no longer waits for
network configuration. This was a RAM boot, not an installation.

Hardware builds default to the largest supported XRGB8888 mode.
Set `hatos.display-mode=max`, `hatos.display-mode=1920x1080` or
`hatos.display-max=WxH` on the kernel command line. The last valid option wins.
When no mode matches, the firmware mode remains in use, even if it exceeds the cap.
Test the hardware build in QEMU with `-vga none -device
VGA,vgamem_mb=8,xres=1920,yres=1080 -device qemu-xhci -device usb-kbd
-device usb-mouse` and no VirtIO GPU.

`HATOS_X86_SMOKE_GOP_DISPLAY=1920x1080 just smoke-x86-rust-uefi` times
the modeset and two flips. The last 8,294,400-byte copy took 153.901 ms on
the mini PC and 4.450 ms in QEMU. These samples exclude rendering.
[Measurement details and limitations](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#display-modes-and-frame-copy-cost).

## Live installer

**Installation erases the selected disk.** The Iced confirmation screen
shows the path, model, serial and capacity. Check the disk before entering
the erase phrase. Escape cancels. Use only the intended machine for PXE.
See the [build and netboot instructions](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#live-installer).

On 2026-12-12 `just smoke-x86-installer` verified wrong-target refusal,
cancellation and installation on a disposable QEMU NVMe disk. Both system
slots reached the greeter without a NIC or installer. After each boot the
test checked the data filesystem and the owner of `/home/cosmic`.

The installed EFI expects namespace 1 on the first NVMe controller. Both
system slots start with the same files. `/home` and `/var` use the data
partition. By default, GPT attribute 48 selects the root. If you provision
a release public key at install time, two boot records select the confirmed
system or a one-boot trial instead. The key alone selects the signed HTTPS
channel. Adding a private bench URL selects direct HTTP instead. Do not
publish a bench image or the private installer. The [NVMe publishing
procedure](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#publish-an-nvme-release)
keeps machine-specific files on the shared data partition.

[Signed NVMe updates](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#signed-nvme-updates)
replace the inactive root, not the EFI binary. `just smoke-x86-update`
booted a broken trial without `/init`, returned to A on reset and confirmed
a newer B across a further boot. Reset a stalled trial manually: there is
no hardware watchdog. On the mini PC, A downloaded and verified generation
389 over Ethernet. The next disk boot consumed the trial and confirmed B.
COSMIC Terminal on B read back the home file saved on A. To check for
a newer release, update the channel or replace the bench bundle and restart
the confirmed system. The service checks once per boot, not on a timer.
The generation 389 measurement used the private bench, not R2.

The mini PC cancelled with USB Escape, then installed on a separate iPXE
boot. Aptio put four network entries before HATOS after power-off despite
the installer reading back HATOS first. In **Boot > FIXED BOOT ORDER
Priorities**, set **Boot Option #1** to `NVME:UEFI OS (512GB SSD)` and
save with F4. F7 selects IPv4 PXE for one boot without changing the default.
The disk boot reached the 1920×1080 greeter without PXE.
After USB login, Terminal reported the native Rust kernel. Text Editor
saved a second line to a file in `/home/cosmic`. After a cold power cycle,
HDMI showed `hatos-system-a` mounted read-only, `/data` mounted and an
Ethernet lease. No new PXE request appeared. On the second login both
lines reopened in Text Editor. Allow [several minutes for login](https://github.com/OpenHATOS/hatos/issues/424).

On 2026-12-14 the mini PC was reinstalled from NVMe with two fixes
([PR #435](https://github.com/OpenHATOS/hatos/pull/435)). Before them,
`sshd.service` exited at every boot because the kernel refused
`SO_REUSEADDR`, and COSMIC ignored the USB pointer because the input
classifier skipped `Handlers=event1`. After the reinstall, SSH key login as
`hatos` worked over Ethernet (Verified). The injector moved the pointer at
the greeter and in the logged-in session, and a click on the panel clock
opened the calendar (Verified on the Flint capture). A click on
**Applications** removed that panel button and opened no launcher
([#434](https://github.com/OpenHATOS/hatos/issues/434)). The installed payload
is a copy of the 2026-12-10 build; a fresh payload build stopped before the
greeter ([#433](https://github.com/OpenHATOS/hatos/issues/433)).

Disk boot is faster than iPXE. Resetting the injector about 20 seconds after
power-on once froze the machine on the firmware logo. The next power cycle,
without that reset, booted normally.

On 2026-12-20 the installed system reset during the `nproc` `execve` that
`cosmic-probe` runs. The cause was a 32 KiB per-CPU kernel stack that
overflowed into the GDT ([#590](https://github.com/OpenHATOS/hatos/issues/590),
[PR #591](https://github.com/OpenHATOS/hatos/pull/591), merged as `3f2460c`).
With a 64 KiB stack, `just smoke-x86-installer` passed all five cases. The
mini PC was then reinstalled from the checked installer. It booted from NVMe
to the COSMIC greeter, and a cold power cycle reached the greeter again with
no reset (Verified). A second reinstall carried the receiver settings (PR #593 forwarder,
PR #596 build fix, merged as `f17a1ae`). The mini PC logged in at the COSMIC greeter, with the
panel appearing about eight minutes after login. After a forced power cycle it returned to the
greeter with no reset loop, and the previous boot's log (13 records) reached the LAN receiver
(Verified). `otel-collector.service` still reports a journal export error on the device
([#595](https://github.com/OpenHATOS/hatos/issues/595)). The [mini PC runbook](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#live-installer)
has the details.

With a COSMIC session running, SSH remote commands used to crash the guest shell because the kernel
ran out of process slots ([#597](https://github.com/OpenHATOS/hatos/issues/597)). The COSMIC profile now
allows 128 process slots and 1,024 queued tasks, and `uname -a` over SSH worked on the mini PC at 3, 6
and 9 minutes after login (Verified).

## Limits and cautions

- Boot messages appear on HDMI until the desktop presents its first frame.
- Do not repartition or write to the NVMe drive without the owner's approval.
- The Flint shows only what the firmware or OS draws to HDMI.
- **HID input works on the mini PC (Verified 2026-12-11).** The injector's boot
  reports are valid: `/dev/hidraw*` read `00 00 53 00 00 00 00 00` for a Num Lock
  press, evdev emitted `EV_KEY` code 69, and typing through the injector logged
  in at the COSMIC greeter as `cosmic`, ran `uname -a` in COSMIC Terminal, and
  typed into and saved COSMIC Text Editor (`/home/cosmic/hatos.txt` became
  `HATOSbefore`). The earlier "no evdev events" result was a
  harness error: the helper read stdin to end-of-file before opening the port,
  so its "delayed" keys reset the injector only at the end; the guest shell has
  no `timeout`; and the `dd | od` output was read before `od` flushed. The helper
  now has `--delay` and `WAIT`, and its unit tests cover them. A reset still
  removes the event node the compositor holds, so make the new node writable by
  `seat` and let the compositor (re)open it before the first key.

## COSMIC on the mini PC (verified 2026-12-10)

The Linux fallback kernel plus the COSMIC payload from the VM image booted
over iPXE to a logged-in COSMIC session (cosmic-comp, panel, launcher, settings
daemon, applets). For the Rust kernel see the [separate hardware run](#display-modes-and-frame-copy-cost).

Things that broke on real hardware and how they were fixed:

- **Ac Loss Control** (BIOS: Advanced > AMD CBS > FCH Common Options > Ac Power
  Loss Options) is set to Always On. The machine powered on after a relay cycle.
- **Initramfs order.** Linux's unpacker drops entries whose parent directory is
  not yet listed (`dir /usr/share` before `dir /usr` loses the whole subtree).
  `scripts/order-initramfs-manifest.py` puts all `dir` entries first, sorted.
- **Ethernet.** The I225-V needs `CONFIG_IGC`, which in turn needs
  `CONFIG_PTP_1588_CLOCK` and `CONFIG_ETHTOOL_NETLINK`. `hatos-net` assigns the
  QEMU address 10.0.2.15 when `/proc/net/ip` is absent, so a static LAN address
  unit was used for SSH diagnosis.
- **Input.** The VM init tags `event0` as keyboard and `event1` as mouse. Here
  `event0` is a USB audio device, so the keyboard was tagged as a mouse and
  nothing typed. The init must classify devices from `/proc/bus/input/devices`.
  This change is only in a local scratch copy of `init.rs`; it still has to be
  merged into the VM image sources.
- **HID injector.** Opening the serial port resets the ESP32. Put all commands
  for one action in one helper run and use `--delay`/`WAIT` to order them around
  the reset and the compositor restart.
  The ESP32 keeps power from its UART cable when the mini PC is off, and its
  firmware can stay stuck after the mini PC power cycles: `STATUS` still says
  `usb=configured`, but every key or mouse command answers `usb write timeout`.
  Pulse the CH340 RTS line (the ESP32 EN pin) to hard-reset it once the HATOS
  kernel is running. The kernel then enumerates it again.
  COSMIC accelerates the pointer: send small `MOUSE` steps (about 20 counts)
  and expect the pointer to move about 1.9 times the counts sent.
- The first boot after a power cycle often restarts about 30 s after the kernel
  download; the second boot is stable. The cause is unknown.
- The Linux fallback session did not write to the disk. See the later
  [live installation](#live-installer) for the current layout.

## Rust x86-64 kernel on the mini PC (verified 2026-12-10)

`hatos-kernel-x86` (the `x86-uefi` feature) boots on this machine over iPXE and
runs its bring-up `/init`: it switches CR3, enters a ring-3 static musl ELF, and
prints `musl CRT, PID and mmap: PASS` and `/init exit=0`. This is the existing
bring-up payload only. It is not HATOS userspace or COSMIC. The kernel now has a
heap (the largest free region below 3 GiB, capped at 256 MiB; a 1 MiB probe read
back correctly on this machine) and it enumerates PCI through ports 0xCF8/0xCFC (`x86_64/pci.rs`), printing every
function at boot. The result matched Linux: I225-V 8086:15f3 at 04:00.0, NVMe
1d97:2263 at 01:00.0, GPU 1002:1638 at 05:00.0, xHCI 1022:1639 at 05:00.3 and
05:00.4. It also resets both xHCI controllers (version 1.1, 6 ports each) and powers
their ports (`x86_64/xhci.rs`): 05:00.3 reports one connected device and 05:00.4
two, matching Linux. It then sets up the device context array, command ring and an
event ring, runs the controller, and completes a No-Op command and an Enable Slot command (slot ID 1) on both. For the first connected port it then resets the
port, runs Address Device, reads 8 descriptor bytes to learn endpoint 0's packet
size, runs Evaluate Context, and reads the 18-byte device descriptor. On 05:00.4
this returned vendor and product 0d8c:0014 (the C-Media audio device), read by
the Rust kernel from real hardware. On 05:00.3 the first connected port is the
HID injector (full speed). It is read the same way: `dev=0 0x12090001 0x102ef`
is vendor 1209, product 0001, class 0xef, full speed, on port 1 of 05:00.3
(Verified on the Flint capture).

**The injector's USB state is the catch.** For a while the injector timed out on
every transfer, under both this kernel and the Linux fallback
(`usb 1-4: device descriptor read/64, error -110`, then `device not accepting
address`). Nothing in the kernel was wrong: retries, a 64-byte endpoint 0 and
several port resets changed nothing. The cause was the ESP32's own USB state. If
the ESP32 is reset (for example by opening its serial port) *before* the mini PC
applies USB power, it comes up wedged and never answers at address 0. Resetting
it *after* the mini PC is powered fixes it. So the working order is: power-cycle
the mini PC, wait about 20 seconds (iPXE is running), then reset the ESP32 (restart
the HID daemon), and only then let the kernel scan USB. Port status-change
events arrive first and must be skipped. There is no GPU driver, HID report
handling or NIC protocol stack yet.

### igc (I225-V) driver

The I225-V (`8086:15f3`, 04:00.0) uses persistent receive and transmit
rings with the kernel's smoltcp stack. The first probe only received a
DHCP offer. The [Ethernet test](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#igc-i225-v-driver)
now checks the lease and userspace I/O.

`just smoke-x86-rust-net` tests QEMU `igb` (82576) and VirtIO-net. QEMU
11.1.3 does not emulate the I225-V itself. On the mini PC, the same EFI
tested with `igb` obtained `192.168.1.149/24`, pinged Kudzu, resolved
`example.com` using the DHCP-provided DNS server and checked all 128 KiB
of an HTTP download. The Flint showed all four PASS lines and exit zero.

One interface is polled. `/proc/net/ip` reports the lease, gateway and
DNS server. This test does not configure the desktop resolver.

Two things were needed that a datasheet read would not suggest:

- The PCI bridge above the NIC had bus mastering off (command register 0x0003),
  which silently blocked the NIC's DMA. The transmit queue then never fetched a
  descriptor (head stayed 0, tail 1). The driver now sets bus mastering on every
  bridge whose bus range covers the device.
- A write-back threshold of 8 on an eight-entry ring would never report
  completion; the queues use 1.

- **Visibility.** The kernel mirrors its serial log to the UEFI GOP framebuffer
  (`x86_64/fb.rs`, 8x13 font from `font.rs`), because this machine has no COM1.
  The framebuffer must be below 4 GiB; here it is at 0xd0000000.
- **Link base.** The PE default image base is 5 GiB and this firmware loads
  images at their preferred base, which the kernel's 4 GiB identity map does not
  cover. `kernel/.cargo/config.toml` links the UEFI kernel at 0x10000000. Cargo
  reads that file from the working directory, so build from `kernel/`.

### NVMe driver (#386)

`x86_64/nvme.rs` drives the mini PC's NVMe controller (`1d97:2263`, 01:00.0)
through BAR0. It resets the controller, creates the admin queue and one I/O
queue pair, identifies the controller and namespace, and implements 512-byte
sector reads, writes and flushes as a `kernel_core::block::BlockDevice`.
Bring-up identifies the controller and namespace without touching the media.
On the mini PC the boot log prints `nvme 0000000000000100
sectors=000000003a91b2b0` (verified on the Flint capture): the controller at
01:00.0 and its 512-byte namespace were read, and no write was issued.

Only the embedded-root test uses `hatos.nvme-data=1`. Installed boot
selects `/data` automatically and refuses that flag. The kernel verifies the GPT header and
entry-array checksums and mounts only the partition named `hatos-data` with
the Linux filesystem type GUID. `/data/home` and `/data/var` are bound over `/home` and `/var`, as
with the VirtIO data volume.

The QEMU check builds a disposable 64 MiB NVMe disk in the installed layout
and boots the hardware build with that command line:

```sh
just smoke-x86-rust-nvme
```

It asserts the `/data` mount; the `/init` fixture then writes a file, calls
`fsync` (journal commit and device flush), reads it back and removes it. The
volume uses the pinned ext4 profile (`config/mke2fs.conf`,
`config/ext4-features.conf`); the kernel refuses features it does not
implement, including `64bit`, `csum_seed`, `dir_index` and `resize_inode`.
The driver polls one I/O queue pair. The installed kernel uses the primary
GPT and writes only to `hatos-data`.

### Build for the mini PC and what is verified

The physical-hardware code is behind the `x86-hardware` Cargo feature, so the
QEMU builds are unchanged. Build from `kernel/` (Cargo reads `.cargo/config.toml`
from the working directory, which sets the 0x10000000 link base):

```sh
N=build/x86-rust-kernel/netboot
CARGO_TARGET_DIR=$N/target HATOS_INITRAMFS_CPIO=$N/initramfs.cpio \
  cargo build --locked --release --target x86_64-unknown-uefi -p hatos-kernel \
  --features x86-hardware --bin hatos-kernel-x86
```

The branch merges the native multi-process x86 kernel (fork, exec, clone, epoll,
futex, Unix sockets, device files, VirtIO GPU scanout; baseline `0b22d8d` from
`x86/issue-351-cosmic-shell`). That work was verified under QEMU only. The
hardware files are `fb.rs` (GOP text console), `pcicfg.rs` (raw PCI config
access; the upstream `pci.rs` is VirtIO-only), `xhci.rs`, `igc.rs` and
`hwprobe.rs` (boot-time inventory).

| Requirement | State on the mini PC |
| --- | --- |
| HID reports | Verified: the xHCI driver enumerates the injector, including after an injector reset, and its keyboard and mouse reports drive the COSMIC session. |
| Storage | [Installed NVMe boot](#live-installer) on the mini PC. `just smoke-x86-installer` checks both system slots in QEMU; `just smoke-x86-rust-nvme` checks writes and flushes separately. |
| Network stack | Verified [Intel Ethernet](#igc-i225-v-driver): DHCP lease, ICMP echo, UDP DNS and TCP HTTP from userspace. |
| Display path | Verified [1920x1080 COSMIC login](#display-modes-and-frame-copy-cost) on the GOP framebuffer. Software rendering, no GPU acceleration. |
| Multi-process ABI | Verified by the COSMIC session above. |


## On-device rustup and cargo (research)

This section records research for running `rustup` in a COSMIC session on the
x86-64 Rust kernel and building crates there with `cargo`. Nothing in it is
implemented yet. The tracking issue is
[#412](https://github.com/OpenHATOS/hatos/issues/412). The facts below come
from the source tree (2026-12-12) and from host measurements with Rust 1.100.1.
The official musl `rustup-init` was **Not verified** on HATOS or on the host.

**Already in place.** COSMIC already runs dynamically linked musl programs on the Rust kernel.
The payload ships `/lib/ld-musl-x86_64.so.1` and `/usr/lib/libgcc_s.so.1`.
Threads, `fork`, vfork-style `posix_spawn`, futexes, epoll, `flock` and
`fcntl` locks, kernel DHCP, and DNS over UDP and TCP all work. `/home` is on the
persistent ext4 data volume.

**Linking without a C compiler (Verified on the host).** For the
`x86_64-unknown-linux-musl` target, this cargo setting links static programs,
including crates with proc-macro dependencies. It uses rustc's bundled musl
start files and `libc.a`, with no `cc` and no `PATH` change:

```toml
[target.x86_64-unknown-linux-musl]
linker = "rust-lld"
```

Dynamically linked output (`-C target-feature=-crt-static`) fails with
`unable to find library -lgcc_s` and `-lc`. GUI apps need it, because static
musl cannot `dlopen` the Wayland libraries. It needs musl's `libc.so`,
`Scrt1.o`, `crti.o` and `crtn.o`, and a `libgcc_s.so` link.

**Blockers in the x86 kernel:**

- Each process has a fixed 768 MiB address space (`USER_SIZE` in
  `x86_64/user.rs`). The rustc shared libraries alone are about 372 MB
  (`librustc_driver` 164 MB, `libLLVM` 208 MB). On a Linux host, a
  `--release -j1` build of `hatos-git` for musl ran rustc 234 times. Six runs
  peaked above 400 MB resident. `gix` peaked at 766 MB and the `hgit` binary
  at 808 MB. Most real crates would fail with `ENOMEM`
  ([#408](https://github.com/OpenHATOS/hatos/issues/408)).
- Only files in the boot archive are mapped in place. A mapping of any other
  file reads the whole file into private memory, so each rustc start copies
  the 372 MB of libraries from disk. A writable `MAP_SHARED` file mapping is
  rejected ([#409](https://github.com/OpenHATOS/hatos/issues/409)).
- The x86-64 Rust kernel supports `link`/`linkat` for rustc object files,
  `symlink`/`symlinkat` for rustup proxies, `utimensat` (including the
  descriptor form used by `futimens`) for Cargo fingerprints and `umask`
  for file creation on MemFs and ext4
  ([#410](https://github.com/OpenHATOS/hatos/issues/410)).
  Hard links must stay on one mount. `linkat` supports `AT_SYMLINK_FOLLOW`
  but does not accept `AT_EMPTY_PATH`. `sendfile` and `copy_file_range`
  return `ENOSYS`, so callers still need a conventional I/O fallback;
  `fallocate` supports mode 0, `FALLOC_FL_KEEP_SIZE`, and
  `FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE` with ext4 block reservation
  and hole punching ([#540](https://github.com/OpenHATOS/hatos/issues/540)).
  The stack and descriptor limits can be queried with `prlimit64`.
  Other resource classes return `EINVAL`.
  Hard-link aliases can miss parent-directory modification notifications
  ([#498](https://github.com/OpenHATOS/hatos/issues/498)), and a device alias
  in another directory can fail to open after its original name is removed
  ([#499](https://github.com/OpenHATOS/hatos/issues/499)).
- The initial build test used one CPU. The scheduler now runs sibling
  threads concurrently but still serializes processes.

**Payload gaps.** There is no CA bundle (`/etc/ssl/certs/ca-certificates.crt`),
nothing copies the DHCP DNS server into `/etc/resolv.conf`, and there is no
system cargo config, no musl link files and no `~/.cargo/bin` on the terminal
`PATH` ([#411](https://github.com/OpenHATOS/hatos/issues/411)). Install with
`rustup-init --default-host x86_64-unknown-linux-musl --profile minimal`,
because a glibc host toolchain cannot run on the payload. Crates whose build
scripts compile C (`ring`, `aws-lc-rs`, `*-sys`) also need a C compiler, which
requires a C/C++ ledger decision.

The AArch64 kernel cannot run dynamically linked programs yet
([#95](https://github.com/OpenHATOS/hatos/issues/95)), so this work starts on
x86-64.

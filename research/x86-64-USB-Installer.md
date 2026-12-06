# x86-64 Bootable Installer USB & `hatos-imager` Design

Research snapshot, December 6, 2026. Related: [x86-64 port plan](x86-64-Port).

This document outlines how to extend `hatos-imager` (`hatos-imager-core`, `hatos-imager-cli`, `hatos-imager-gui`) to create minimal, bootable UEFI USB drives for installing HATOS onto standard x86-64 desktops and laptops—**without** building or shipping a full live Linux distribution.

## Goals & Non-Goals

- **Goal:** Boot a standard x86-64 UEFI desktop/laptop from USB into a single-purpose fullscreen graphical installer that lets the user:
  1. Pick a target internal disk (excluding the installer USB itself)
  2. Review an explicit overwrite warning (model, serial, size, existing OS/partitions)
  3. Partition/format the target disk and copy/verify HATOS
  4. Remove the USB and reboot into HATOS
- **Non-Goals:** No live desktop environment, no squashfs live root, no X11/Wayland multi-app session, no legacy BIOS/CSM or `isohybrid`/`xorriso` ISO9660 hacks.

## 1. Recommended Boot Architecture: UEFI UKI + `simpledrm` + Iced Initramfs

| Approach | Footprint | Hardware Compatibility | Verdict |
| --- | --- | --- | --- |
| **UEFI UKI (`BOOTX64.EFI`) + `simpledrm` + Iced initramfs** | ~25–40 MiB | Excellent — NVMe, AHCI, eMMC, USB-C, I2C touchpads, any UEFI GOP display (no GPU drivers needed) | **Recommended.** Zero live root/squashfs, zero X11/systemd, reuses HATOS's Iced 0.14 + `tiny-skia` software renderer. |
| **Pure Rust UEFI app (`uefi-rs` + GOP + `BlockIO`)** | ~2–5 MiB | Poor on laptops — firmware `SimplePointer` rarely supports I2C touchpads, USB-C docks, or fast multi-GiB NVMe writes | Too fragile for standard laptops despite tiny size. |
| **Full Live ISO (squashfs + Wayland/X11 DE)** | 500 MiB–2 GiB | Excellent | Unnecessary bloat; violates the bare-minimum goal. |

### Why UKI + `simpledrm` fits HATOS
- **No bootloader needed:** UEFI firmware executes `\EFI\BOOT\BOOTX64.EFI` directly. A Unified Kernel Image (UKI) bundles an EFI-stubbed kernel (`CONFIG_EFI_STUB=y`), built-in command line, and a single compressed initramfs into one PE executable.
- **No GPU drivers needed:** `CONFIG_DRM_SIMPLEDRM=y` + `CONFIG_FB_SIMPLE=y` expose the UEFI GOP framebuffer on Intel, AMD, and NVIDIA hardware alike. HATOS's existing `iced_tiny_skia` software renderer (`crates/hatos-ui`) renders directly to `/dev/fb0` / DRM dumb buffers with zero GPU driver stack.
- **Kernel-swappable:** Starts with a stripped x86-64 Linux kernel (using a minimal config fragment on top of the clean `linux/` submodule) and can later swap to the future x86-64 HATOS Rust kernel without changing the USB layout or installer UI.

## 2. USB Drive Layout (Pure GPT + FAT32)

Modern x86-64 UEFI machines boot plain GPT disks with a FAT32 EFI System Partition (ESP). Keeping creation pure Rust avoids `xorriso` and works across Linux, macOS, and Windows:

```text
GPT Disk (USB Flash Drive)
├── LBA 0          Protective MBR (type 0xEE)
├── LBA 1..33      Primary GPT header + entries
├── Partition 1    FAT32 ESP (type C12A7328-F81F-11D2-BA4B-00A0C93EC93B, ~256–512 MiB)
│   ├── EFI/BOOT/BOOTX64.EFI      (UKI: kernel + installer initramfs)
│   └── hatos-installer.toml      (optional pre-configured defaults from hatos-imager)
├── Partition 2    Payload partition (FAT32 if compressed payload < 4 GiB; ext4/raw if larger)
│   ├── hatos-x86_64.img.gz       (or .img.zst) target OS image
│   └── hatos-x86_64.sha256       (verified before touching internal disk)
└── Last 33 LBAs   Backup GPT
```

## 3. How `hatos-imager` Creates the Installer USB

`hatos-imager-core` already reserves `MediaKind::UsbMassStorage` and `usb-disk` in `crates/hatos-imager-core/src/targets.rs`. Two complementary creation paths fit cleanly:

1. **Path 1 — Flash a prebuilt `hatos-installer-x86_64.img.gz`:**
   - Add target `x86_64-installer-usb` (`Arch::X86_64`, `MediaKind::UsbMassStorage`, min 4 GiB).
   - `hatos-imager-core` streams the prebuilt GPT+ESP+payload image through the existing single-descriptor `O_EXCL` writer, SHA-256 readback verifier, and `hatos-imager.toml` customization injector.
2. **Path 2 — Assemble the installer USB on the fly in pure Rust:**
   - Add a pure-Rust GPT crate (`gptman`, MIT/Apache-2.0 — compatible with `deny.toml`) alongside `fatfs` (already in `Cargo.lock`).
   - Given a `BOOTX64.EFI` UKI and any selected HATOS x86-64 target image, `hatos-imager-core` writes the protective MBR, GPT, FAT32 ESP, and payload directly onto the exclusive USB descriptor. Users can pair one installer UKI with any HATOS release or local build without downloading a monolithic ISO.

## 4. Bare-Minimum On-Device Graphical Installer Flow

Inside the UKI initramfs, PID 1 mounts `/proc`, `/sys`, `/dev` (`devtmpfs`), and `/sys/firmware/efi/efivars`, then launches a single fullscreen Iced 0.14 binary (`hatos-installer`) reusing `hatos-imager-core` and `hatos-fsprobe`:

1. **Target Disk Picker**
   - Enumerates internal disks (`/dev/nvme*n*`, `/dev/sd*`, `/dev/mmcblk*`) from `/sys/block`.
   - **Self-exclusion:** Identifies the installer USB by matching the mounted ESP/payload partition UUID (and `removable == 1` + USB transport) and refuses to list it as an install target.
   - Displays model, size, bus (`NVMe` / `SATA` / `eMMC`), and detected existing partitions/OSes via `hatos-fsprobe`.
2. **Explicit Overwrite Warning**
   - High-contrast confirmation screen showing the exact target disk model, serial, capacity, and partition list that will be erased, requiring explicit confirmation and full keyboard-only navigation (`Tab` / arrows / `Enter` / `Esc`).
3. **Partition, Format & Copy**
   - Unmounts/deactivates any discovered partitions or swap on the target disk.
   - Streams the target HATOS x86-64 image (or creates GPT: FAT32 ESP + ext4 root + swap + ext4 `/data`), expands `/data` to fill the disk, and applies any `hatos-imager.toml` customization carried on the USB.
   - Registers a UEFI NVRAM boot entry (`HATOS`) via `/sys/firmware/efi/efivars`, while also installing `\EFI\BOOT\BOOTX64.EFI` as fallback.
4. **Verify**
   - Syncs block caches (`fsync` / `sync`) and runs readback verification on the written range plus filesystem superblock checks via `hatos-fsprobe`.
5. **Remove USB & Reboot**
   - Prompts *"Remove the USB drive and press Reboot"*, then invokes `reboot(LINUX_REBOOT_CMD_RESTART)` (with Power Off as a secondary action).

## 5. Desktop & Laptop Hardware Considerations

- **UEFI Secure Boot:** Retail laptops ship with Secure Boot enabled and reject unsigned `BOOTX64.EFI`.
  - *Initial milestone:* Document disabling Secure Boot or enrolling a project MOK key.
  - *Release milestone:* Chainload via distro-signed `shimx64.efi` + signed UKI.
- **Laptop input fallback:** Enable `CONFIG_I2C_HID_ACPI`, `CONFIG_I2C_DESIGNWARE_PLATFORM`, `CONFIG_HID_MULTITOUCH`, and `CONFIG_USB_HID` in the installer kernel config, and keep every screen 100% keyboard-navigable.
- **Intel VMD / RST storage:** Enable `CONFIG_VMD=y`, `CONFIG_BLK_DEV_NVME=y`, `CONFIG_SATA_AHCI=y`, and `CONFIG_MMC_SDHCI_PCI=y` so NVMe drives behind Intel VMD remain visible.
- **HiDPI displays:** Auto-scale the Iced UI scale factor from the UEFI GOP framebuffer resolution (e.g. `1.5x`–`2.0x` above 1440p) so text and controls stay readable.
- **GPT backup header relocation:** When streaming a fixed-size GPT image onto a larger internal disk, relocate the backup GPT header to the actual last LBA (`gptman`) before rebooting so strict UEFI firmware accepts the partition table.

## 6. Phased Implementation Plan

1. **Phase A — Imager target & pure-Rust GPT builder:** Add `gptman` to `hatos-imager-core`, activate the `x86_64-installer-usb` target, and test pure-Rust GPT+FAT32 ESP USB generation under QEMU + OVMF (`qemu-system-x86_64 -bios OVMF.fd`).
2. **Phase B — Minimal UKI installer kernel & initramfs:** Add an x86-64 installer kernel config fragment (`EFI_STUB`, `SIMPLEDRM`, NVMe/AHCI/VMD/USB/I2C-HID) and build script producing `BOOTX64.EFI`.
3. **Phase C — `hatos-installer` Iced GUI crate:** Build the 5-step fullscreen Iced 0.14 installer reusing `hatos-imager-core` and `hatos-fsprobe`, verified end-to-end in QEMU + OVMF installing onto a virtual NVMe disk and rebooting into the installed system.

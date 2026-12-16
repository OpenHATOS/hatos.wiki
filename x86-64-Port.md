# Running HATOS on Kudzu-class x86-64 hardware

Research snapshot, with a December 10, 2026 [x86-64 development handoff](x86-64-Development-Handoff) for current build commands, qualification results, and the VM-to-hardware integration path.

The [optional COSMIC desktop plan](COSMIC-on-Ryzen) builds on the Linux lane and makes unattended network boot its first physical milestone.

**Verified:** The stock HATOS graphical target ran on pinned Linux 7.3.7
under QEMU/KVM with software rendering, SSH, USB input and clean
shutdown. See the [graphical spike results](#linux-737-graphical-qemukvm-spike).

Run `just smoke-x86-abi` to compare the same archive on Linux 7.3.7 and the Rust kernel in QEMU. The [x86-64 compatibility matrix and release procedure](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-linux-abi.md) record six matching cases out of twelve in the first comparison, including three stock programs. Hardware qualification and Pi regression tests remain separate.

Start with **HATOS userspace on upstream x86-64 Linux** in a remote QEMU/KVM
guest. Use the same userspace image to bring up a separate **bare-metal HATOS
Rust kernel** on virtual PC hardware. Test Kudzu's native peripherals last, on
a spare comparable PC if possible. A desktop that meets the first milestone
can run with CPU rendering and a firmware framebuffer. Native NVIDIA modesetting
and hardware acceleration are separate milestones.

## GitHub tracking

The [x86-64 HATOS port milestone](https://github.com/OpenHATOS/hatos/milestone/15)
tracks the work from virtual bring-up to physical validation.

| Work | Issue |
| --- | --- |
| Full x86-64 userspace on Linux, remote KVM, OVMF disk boot, and GUI | [#184](https://github.com/OpenHATOS/hatos/issues/184) |
| x86-64 bare-metal Rust kernel and Linux userspace ABI | [#185](https://github.com/OpenHATOS/hatos/issues/185) |
| Kudzu-class hardware and RTX 3060 validation | [#186](https://github.com/OpenHATOS/hatos/issues/186) |
| rustup and cargo on the x86-64 Rust kernel COSMIC desktop (research in [x86 mini PC](x86-Mini-PC#on-device-rustup-and-cargo-research)) | [#412](https://github.com/OpenHATOS/hatos/issues/412) |

Shared kernel test work is tracked in the
[POSIX conformance milestone](https://github.com/OpenHATOS/hatos/milestone/1)
and the [Linux ABI tests milestone](https://github.com/OpenHATOS/hatos/milestone/10).
See [#92](https://github.com/OpenHATOS/hatos/issues/92) for the conformance
harness, [#107](https://github.com/OpenHATOS/hatos/issues/107) for comparing
Linux and Rust guests, and [#140](https://github.com/OpenHATOS/hatos/issues/140)
for existing signal-frame work. The
[XP8 virtual-device issue](https://github.com/OpenHATOS/hatos/issues/171)
documents a related QEMU fixture approach.

## Target hardware

| Component | Observed on Kudzu | Implication |
| --- | --- | --- |
| CPU and firmware | Ryzen 7 5800X, 8 cores / 16 threads, AMD-V, about 62 GiB visible to Linux. MSI MPG X570 GAMING EDGE WIFI per DMI, firmware 1.D0. Linux booted in UEFI mode with Secure Boot disabled. | Use baseline x86-64 binaries, UEFI and ACPI. Test SMP separately from single-vCPU bring-up. |
| Display and HDMI audio | EVGA GeForce RTX 3060 GA106 `10de:2503`, audio `10de:228e`. The card is Kudzu's active boot VGA device and Linux uses the NVIDIA driver. Both functions share IOMMU group 27. | Use OVMF graphics in the VM. Do GPU passthrough only on a test host with an independent display or headless management and a spare target GPU. |
| Storage | Samsung 970 EVO and 980 PRO NVMe, AMD and ASMedia AHCI, USB media | Boot from an image file first. Use emulated NVMe to test the controller protocol, then use a dedicated USB SSD for the first physical boot. |
| Input | AMD PCI xHCI controllers | Use virtual USB keyboard and mouse for the Linux lane. The Rust kernel has an xHCI driver for USB HID boot keyboards and mice on root ports ([PR #393](https://github.com/OpenHATOS/hatos/pull/393)), verified on the [mini PC](x86-Mini-PC). External hubs are not supported. |
| Network | Realtek `10ec:8168` wired NIC (Linux `r8169`) and Intel AC 3168 `8086:24fb` (Linux `iwlwifi`) | Use virtio-net in QEMU. Prioritize wired Ethernet on hardware. Wi-Fi adds firmware and configuration work. |
| Audio | AMD and NVIDIA HD Audio controllers | Defer audio from the first boot. The Pi's PWM and HDMI audio drivers do not cover these controllers. |

## Build and boot milestones

1. **Headless HATOS on Linux.** Parameterize the guest package build and
   initramfs staging for `x86_64-unknown-linux-musl`. Include the guest tools
   and isolated `hatosctl` build. Give each architecture its own output and
   cache paths and verify ELF machine, interpreter and native libraries for
   every guest payload. Build an x86 `bzImage` from the pinned Linux
   submodule using a repo-owned config fragment and separate output directory.
   Enable initramfs, serial console, devtmpfs, proc/sysfs, ext4 and PCI virtio
   devices. Boot HATOS PID 1 with `console=ttyS0`, then verify the regular
   console, storage, network and SSH units. `hatos-net` currently applies
   QEMU user networking's fixed IPv4 settings, so add DHCP or explicit
   configuration for a physical LAN or a libvirt network. Replace hard-coded
   `/dev/ttyAMA0` diagnostic paths with a PC-compatible console path.
   [QEMU direct Linux boot](https://www.qemu.org/docs/master/system/linuxboot.html)
2. **Graphical HATOS on Linux.** Keep the existing Wayland and Iced layers.
   The current output maps a fixed 1024×768, two-bytes-per-pixel buffer with
   a 2048-byte stride at `/dev/fb0`. Query and validate geometry, pitch
   and pixel format before mapping, then convert from the compositor's
   software buffer as needed. Test Linux simpledrm with fbdev emulation
   over the EFI framebuffer, or add a DRM/KMS dumb-buffer backend for 2D
   virtio-gpu and native KMS. Exercise keyboard and mouse input, app switching,
   and display updates. Boot the resulting image from a FAT EFI System
   Partition with a Linux EFI stub plus loader or a unified kernel image.
   Use a fresh OVMF variable store to test removable-media boot discovery
   independently of QEMU's direct kernel loading.
   [QEMU virtio-gpu](https://www.qemu.org/docs/master/system/devices/virtio/virtio-gpu.html)
3. **Bare-metal HATOS on virtual PC hardware.** Build a UEFI loader for
   `x86_64-unknown-uefi` and an ELF kernel for `x86_64-unknown-none`. Pass
   the UEFI memory map, ACPI RSDP, framebuffer geometry and initramfs to the
   kernel and exit boot services. Replace the ARM startup and exception
   paths with x86 page tables, GDT/IDT/TSS, ring-3 entry, interrupt and timer
   handling, context switching, TLS and extended CPU state. Implement the
   x86-64 Linux syscall numbers, registers, return and signal conventions,
   and admit `EM_X86_64` ELF with the required initial stack and auxv.
   Audit architecture assumptions across the scheduler, VM, VFS and ioctl
   boundaries. Start with one CPU, serial and an in-memory root, then add
   SMP, PCI discovery and virtio block/net. Use GOP for the first software
   scanout and add a virtual input path before a desktop milestone. Keep
   existing Pi checks and smoke tests alongside the x86 jobs.
   [Rust bare-metal target](https://doc.rust-lang.org/rustc/platform-support/x86_64-unknown-none.html)
   [Rust UEFI target](https://doc.rust-lang.org/rustc/platform-support/unknown-uefi.html)
4. **Physical boot and NVIDIA.** Under Linux, build in or package drivers
   and firmware for the actual controllers, starting with USB, NVMe and
   wired Ethernet. On the bare-metal Rust lane, ACPI/PCIe, xHCI, NVMe and
   Realtek support are independent driver work. Try the RTX 3060's UEFI
   GOP output with CPU rendering first. It can supply an initial mode
   but exposes no native modesetting, hotplug, or acceleration after the
   firmware handoff. For Linux native KMS, evaluate Nouveau and GA106 GSP
   firmware, with Mesa NVK/Zink only if accelerated rendering is required.
   NVIDIA's open kernel modules still depend on Linux interfaces and matching
   GSP firmware and NVIDIA userspace. Those modules do not run on the HATOS
   kernel, and any NVIDIA userspace integration would need its own library
   compatibility and packaging work. Native NVIDIA support on the Rust
   kernel is a separate driver and graphics ABI project.
   [Linux Nouveau documentation](https://dri.freedesktop.org/docs/drm/gpu/nouveau.html)
   [Mesa NVK](https://docs.mesa3d.org/drivers/nvk.html)
   [NVIDIA open kernel modules](https://github.com/NVIDIA/open-gpu-kernel-modules/)

## Optional apps on native x86-64 QEMU

The native desktop can attach a writable VirtIO ext4 image for Hat Rack and user
data. Start the regular memory profile with
`just run-x86-rust-persistent build/x86-data.ext4`. Use
`just run-x86-rust-persistent-large build/x86-data.ext4` for the desktop memory profile (4 GiB of guest RAM since [PR #393](https://github.com/OpenHATOS/hatos/pull/393); 20 GiB before it).
The build guide shows how to create the data image.
[Native kernel build guide](https://github.com/OpenHATOS/hatos/blob/main/docs/kernel-build.md#experimental-x86-64-rust-kernel)

Tuido started its service and read back a saved todo after reboot. RustyWX
rendered its radar controls in an offline guest using the desktop memory profile, which was 20 GiB at the time.

The [mini PC updater](https://github.com/OpenHATOS/hatos/blob/main/docs/x86-mini-pc.md#signed-nvme-updates)
updates the inactive NVMe system slot under a fixed Rust EFI kernel. It
supports a signed HTTPS channel and an explicit private bench URL. On the
bench, QEMU tested rollback on reset and the mini PC confirmed a signed trial.
Updating the EFI and root together and qualifying physical Hat Rack systems
remain separate work. [Hat Rack RFC](Hat-Rack-RFC) · [Signed x86-64 updates #372](https://github.com/OpenHATOS/hatos/issues/372) · [Physical qualification #369](https://github.com/OpenHATOS/hatos/issues/369)

## Experimental Rust NVIDIA drivers

The December 2026 coverage concerns `nvdriver`, Eric Hartford and
contributors' out-of-tree Linux module (`nvidia_rs.ko`). Its MIT-licensed
Rust core is `no_std` and links through a Linux C shim. On Ampere it uses
NVIDIA GSP firmware and targets compatibility with NVIDIA's existing
userspace. The headline V100 bandwidth result used a higher HBM2 clock
and does not predict RTX 3060 performance.
[Upstream source](https://github.com/nvdriver/nvdriver)
[Release notes](https://github.com/nvdriver/nvdriver/releases)

- A community report on commit `40b15f12` verified GSP boot, telemetry,
  `nvidia-smi`, basic CUDA and teardown on an MSI GA106 RTX 3060
  (`10de:2504`). Kudzu uses the EVGA `10de:2503`. The report did not
  establish native display output. A separate GA106 issue records a hard
  freeze and subsequent mixed display and reboot results.
  [CUDA field report](https://github.com/nvdriver/nvdriver/issues/655)
  [GA106 freeze and follow-ups](https://github.com/nvdriver/nvdriver/issues/164)
- The upstream desktop demonstration used an RTX 3080 Ti and bridged to
  NVIDIA's stock modeset and DRM modules. GA106 R620 Vulkan/OpenGL and
  SR-IOV changes were reported in development branches. Both original PRs
  were closed without merge as the changes were split for review. Keep
  consumer vGPU outside the lab's dependencies.
  [Desktop demonstration](https://github.com/nvdriver/nvdriver#what-it-does-today)
  [GA106 rendering PR](https://github.com/nvdriver/nvdriver/pull/363)
  [GA106 vGPU PR](https://github.com/nvdriver/nvdriver/pull/364)
- Nova is the separate upstream Rust-for-Linux effort. Nova-Core handles
  device and GSP communication, and Nova-DRM provides the Linux graphics
  interface. Both are references for how to separate GPU initialization
  from display. For a native HATOS port, either codebase would need a new
  platform layer for PCI resources and MMIO, DMA and interrupts, firmware
  loading and scheduling, then a display path that HATOS can use.
  [Nova architecture](https://rust-for-linux.com/nova-gpu-driver)

Keep firmware scanout and software rendering as the first display
milestone. To evaluate `nvdriver`, use a disposable full Linux guest with
whole-device VFIO on a separate host with a spare GA106, a virtual console,
and a monitor on the card's output. Pin the driver commit, guest kernel,
GSP firmware and userspace versions. Check cold boot and reset, GSP
initialization, monitor detection, modesetting and scanout separately
from compute. Confirm any promising result against the stock Linux stack
on the same card before considering HATOS packaging.
[Community VFIO lab proposal](https://github.com/nvdriver/nvdriver/issues/630)

## Remote virtual lab

| Tool | Role |
| --- | --- |
| QEMU/KVM with Q35 and OVMF | Primary development and CI path on a spare Linux x86-64 host. Run serial smoke tests headlessly. Begin with 2 vCPUs and 2–4 GiB for the integration VM, then size from measurements. Use a named CPU model for repeatability and `-cpu host` on an AMD test host to exercise its CPU features. QEMU's `EPYC-Milan-v1` is a Zen 3-class profile worth evaluating where the host supports it. It does not reproduce a Ryzen 5800X or X570 board. [QEMU CPU profiles](https://www.qemu.org/docs/master/system/qemu-cpu-models.html) |
| QEMU TCG | Portable, slower fallback for early boot and kernel debugging where KVM is unavailable. Use a separate CPU profile. Run timing and SMP acceptance on KVM and hardware. [QEMU invocation](https://www.qemu.org/docs/master/system/invocation.html) |
| libvirt over SSH | Use for persistent VM management and remote serial or graphical access. `qemu+ssh://lab-host/system` is the URI shape. A host already running Proxmox can provide the managed console and VM lifecycle for the same QEMU/KVM approach. [libvirt remote access](https://libvirt.org/remote.html) |
| VFIO on a separate host | Test the real GA106 and HDMI audio functions, or a spare NIC or NVMe controller, once virtual paths work. Check IOMMU group ownership and device reset behavior. The guest sees the assigned hardware, but the firmware and motherboard still differ from Kudzu. [Linux VFIO](https://docs.kernel.org/driver-api/vfio.html) |

Build on the remote host or CI and transfer the kernel, initramfs and image
as versioned artifacts. Keep one immutable base disk, a disposable qcow2
overlay per run, and independent writable OVMF vars. Start with QEMU user
networking and an SSH port bound to loopback on the VM host. Reach it and the
graphical console through SSH, and collect serial logs and screenshots with
each run. The first image should have no host disk or host device attached.
A cloud VM is suitable for builds and TCG. For KVM on a cloud VM, verify
nested virtualization and usable `/dev/kvm` before choosing a provider.
[QEMU disk formats and overlays](https://www.qemu.org/docs/master/system/qemu-block-drivers.html)

Before booking Kudzu, require repeatable fresh OVMF disk boots, console and
SSH, data persistence across restart, graceful shutdown, and GUI/input smoke
tests on the kernel lane intended for hardware. Test the same image first on
a spare UEFI machine. For the first Kudzu session, boot a dedicated external
SSD from the one-time UEFI boot menu. Use stable labels for the HATOS disk
and verify that the installer and runtime avoid writes to the workstation's
internal drives. Confirm display, USB input, Ethernet and shutdown before
looking at acceleration, Wi-Fi or audio.

## Verified locally

### Linux 7.3.7 graphical QEMU/KVM spike

Built the pinned Linux source at `c75c928bb4af` as an x86-64 `bzImage` and
compiled the stock HATOS graphical service payload and Brush at HATOS
`907cebf` for static x86-64 musl. QEMU 11.1.3 used Q35, KVM, two vCPUs
and 1536 MiB. SeaBIOS direct boot with `vga=0x317` provided a Linux VESA
framebuffer at 1024×768, RGB565 and a 2048-byte pitch. HATOS rendered
with Iced and tiny-skia in software. The guest exposed no NVIDIA PCI
device or DRM render node.

![HATOS application launcher rendered by the x86-64 guest](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-q35-launcher.png)

- Public-key SSH through a loopback port forward reported the normal
  graphical target with active compositor, network and SSH services.
- The launcher passed the existing GUI pixel thresholds. A virtual USB
  tablet opened Notes, and the virtual keyboard entered the test phrase.
  [Notes screenshot](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-q35-notes.png)
- `hatosctl poweroff` powered the guest off through ACPI. The final
  smoke run exited zero.

The spike used a RAM-only root and no guest disk. The remaining work in
[#184](https://github.com/OpenHATOS/hatos/issues/184) includes an
OVMF/EFI disk boot, a framebuffer path for the UEFI graphics mode,
storage persistence, and repository build and smoke recipes. The
[USB installer design](https://github.com/OpenHATOS/hatos/wiki/x86-64-USB-Installer)
describes a separate proposed UEFI installer path. Bare-metal Rust
bring-up and physical hardware validation remain tracked in
[#185](https://github.com/OpenHATOS/hatos/issues/185) and
[#186](https://github.com/OpenHATOS/hatos/issues/186).

### Earlier OVMF PID 1 probe

Kudzu has QEMU 11.1.3, OVMF and working KVM access. A diskless Q35 guest
with one vCPU, 512 MiB and OVMF reached a static x86-64 musl Rust PID 1 on
the host's Fedora Linux kernel using `-kernel` and `-initrd`. The
installed Rust 1.100.0 toolchain also built the real `hatos-init` with
`CARGO_TARGET_DIR=build/x86-research cargo build --locked --target x86_64-unknown-linux-musl -p hatos-init`.
The stock binary entered its service-manager loop in the same VM with a
minimal initramfs containing the full-system marker and an empty research
target. Serial reported `HATOS system manager PID 1 target=research.target`.
This OVMF probe covered direct kernel boot and PID 1 startup with an empty target.

### OVMF EFI disk boot to HATOS PID 1

On December 8, 2026, QEMU 11.1.3 with Q35/KVM and fresh OVMF variables
booted the pinned Linux 7.3.7 EFI-stub kernel (`c75c928bb4af`) from the
fallback path `EFI/BOOT/BOOTX64.EFI` on a disposable SATA disk. The disk
was 128 MiB with a GPT and a 126 MiB FAT32 EFI System Partition starting
at LBA 2048. The kernel embedded the initramfs with static x86-64 musl
`hatos-init` built at `692a959`. Serial showed:

```text
BdsDxe: starting Boot0002 "UEFI QEMU HARDDISK QM00001 "
Kernel command line: console=ttyS0 rdinit=/init hatos.target=efi.target panic=5
HATOS system manager PID 1 target=efi.target
```

To reproduce, check out HATOS at `692a959` and initialize its pinned
Linux submodule. Download the four fixture files into `build/x86-efi/`
in the project checkout. Install the x86-64 musl Rust target for that
checkout's toolchain. The runner uses QEMU x86-64, KVM, OVMF, sfdisk,
dosfstools and mtools. Set `OVMF_DIR` if the firmware files are installed
elsewhere.

```sh
bash build/x86-efi/build.sh
timeout 50 bash build/x86-efi/run.sh
```

In another terminal, pass the run directory printed by the runner to
`python3 build/x86-efi/verify.py`. The verifier waits for the PID 1 marker
and stops that VM over its per-run QMP socket. The runner supplies the EFI
disk and firmware drives to QEMU. The probe's service target is empty.
Graphics, persistent storage and the normal service set have their own
checks in #201, #202 and #184.

[Kernel configuration](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi/linux.config) ·
[Build fixture](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi/build.sh) ·
[VM runner](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi/run.sh) ·
[Serial verifier](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi/verify.py) ·
[Issue #200](https://github.com/OpenHATOS/hatos/issues/200)

### Bare-metal Rust UEFI handoff, page tables, and timer

On December 8, 2026, a standalone freestanding Rust probe booted as
`EFI/BOOT/BOOTX64.EFI` on one QEMU 11.1.3 Q35/KVM vCPU under OVMF. It
obtained the EFI memory map, exited boot services, installed its own
four-level identity map and confirmed the new CR3 by reading it back.
A local APIC one-shot timer then entered the probe's interrupt gate
and returned to the main Rust code. Serial evidence from the VM:

```text
HATOS x86 probe: UEFI entry
HATOS x86 probe: ExitBootServices succeeded, map entries=0000000000000063
HATOS x86 probe: before CR3 switch
HATOS x86 probe: kernel CR3=000000005e2b2000
HATOS x86 probe: resumed after local APIC timer interrupt
```

The standalone probe establishes the handoff for [#204](https://github.com/OpenHATOS/hatos/issues/204).
It uses OVMF's low-memory EFI image and stack and a fixed xAPIC MMIO
address. The HATOS kernel integration, userspace ABI and PID 1 boot are
tracked in [#185](https://github.com/OpenHATOS/hatos/issues/185) and
[#205](https://github.com/OpenHATOS/hatos/issues/205).

Save the three fixture files under `build/x86-uefi-rust/`. From a HATOS
checkout with Rust 1.100.1 and the host tools listed in the EFI disk
probe, run:

```sh
rustup target add x86_64-unknown-uefi
rustc --edition=2024 --target x86_64-unknown-uefi -C panic=abort -C opt-level=2 -D warnings \
  -o build/x86-uefi-rust/BOOTX64.EFI build/x86-uefi-rust/probe.rs
timeout 50 bash build/x86-uefi-rust/run.sh
```

Pass the printed run directory to
`python3 build/x86-uefi-rust/verify.py` in another terminal to verify the
timer marker and stop that VM.

[Rust probe](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-rust/probe.rs) ·
[VM runner](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-rust/run.sh) ·
[Serial verifier](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-rust/verify.py) ·
[UEFI Boot Services specification](https://uefi.org/specs/UEFI/2.11/07_Services_Boot_Services.html)

### x86-64 Linux ABI and first HATOS init syscall

The December 8, 2026 ABI experiment extended the standalone Rust UEFI
probe with a static PIE ELF loader, a Linux-style initial stack and
auxiliary vector, ring 3, and a diagnostic syscall entry. It runs one
known test binary per VM and stops at its first syscall. Its fixed memory
map is for the experiment. The production HATOS kernel has yet to adopt
this x86-64 boot and userspace path.

| Fixture | Pinned Linux 7.3.7 | Standalone Rust probe |
| --- | --- | --- |
| ELF entry, argc/argv and auxv | Passed | Passed the fixture's stack checks and reached `write` (1) |
| TLS setup request | Passed | Reached `arch_prctl(ARCH_SET_FS)` (158). TLS setup unimplemented |
| Monotonic clock | Passed | Reached `clock_gettime` (228). Clock syscall unimplemented |
| Signal mask query | Passed | Reached `rt_sigprocmask` (14). Signal delivery and return remain unimplemented |
| Process identity | Passed for PID 1 | Reached `getpid` (39). PID reporting, exit, and process lifecycle remain unimplemented |
| Static musl program | Printed its success marker | Reached `arch_prctl(ARCH_SET_FS)` during startup |
| Stock `hatos-init` at `ae414a9` | Reached the minimal `efi.target` | Entered the ELF in ring 3 and stopped at `mmap(NULL, 344, PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS, ...)` (9) |

The Linux baseline ran the fixtures as init with an external initramfs.
The six fixture pairs passed the expected marker check under QEMU/KVM.
The full HATOS init diagnostic was confirmed under KVM with the initial
syscall probe, then repeated under TCG with argument capture after an
OVMF boot timed out under KVM. The observed blocker tells #185 which
x86-64 production path to prioritize once ring 3 works: connect the
x86 syscall entry to the VM mapping implementation, return to userspace,
and continue measuring musl startup.

To reproduce, use the Linux EFI disk fixture to build the reference
kernel. Download the seven linked source files into `build/x86-uefi-abi/`
and install Rust 1.100.1's x86-64 UEFI and musl targets. From the HATOS
checkout, run:

```sh
bash build/x86-uefi-abi/build.sh
python3 build/x86-uefi-abi/matrix.py
```

For the stock init diagnostic, build `hatos-init` for
`x86_64-unknown-linux-musl` at `ae414a9`. Re-run the fixture build with
`HATOS_INIT_BINARY` pointing at that binary, then run:

```sh
HATOS_QEMU_ACCEL=tcg HATOS_QEMU_CPU=max \
  HATOS_X86_ABI_EFI="$PWD/build/x86-uefi-abi/hatos-init.efi" \
  timeout 40 bash build/x86-uefi-abi/run.sh
```

The serial log is in the printed run directory. The fixed-layout probe
is intended for these known fixtures in a disposable x86-64 VM.

[Probe entry](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/probe.rs) ·
[ELF and ring-3 probe](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/user.rs) ·
[Syscall fixture](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/fixture.rs) ·
[musl fixture](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/musl.rs) ·
[Build script](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/build.sh) ·
[VM runner](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/run.sh) ·
[Comparison matrix](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-uefi-abi/matrix.py) ·
[Issue #205](https://github.com/OpenHATOS/hatos/issues/205)

### Repository Rust kernel boots static x86-64 musl init

Run `just smoke-x86-rust-uefi` with QEMU x86-64, OVMF, mtools, dosfstools
and the Rust `x86_64-unknown-uefi` and `x86_64-unknown-linux-musl` targets.
The recipe builds the experimental kernel, boots a static musl fixture as
PID 1 and checks a serial result and a zero exit. The fixture checks the
first byte of an anonymous mapping, writes to it and reads the result back.
The smoke leaves a per-run serial log under `build/x86-rust-kernel/`.

The kernel saves the ACPI root pointer before exiting UEFI boot services.
The OVMF smoke checks for a nonzero address after the page-table switch.
This tests the handoff only. It does not check ACPI table contents or
device discovery. See the [kernel boot guide](https://github.com/OpenHATOS/hatos/blob/12f80a6b79251502c71c3e4c91f445276f516be0/docs/kernel-build.md#experimental-x86-64-rust-kernel).

For stock HATOS PID 1, run `just smoke-x86-rust-desktop`. The QEMU smoke
boots to the launcher, opens Notes and checks keyboard input.

[PR #304](https://github.com/OpenHATOS/hatos/pull/304) ·
[Kernel port #185](https://github.com/OpenHATOS/hatos/issues/185) ·
[Desktop smoke #299](https://github.com/OpenHATOS/hatos/issues/299).

### HATOS desktop via OVMF simpledrm at two resolutions

The December 8, 2026 graphics experiment booted pinned Linux 7.3.7 from
a disposable EFI disk in QEMU/Q35 with OVMF and TCG. The EFI stub
selected each GOP mode using `video=efifb:WIDTHxHEIGHT-32`. Linux
simpledrm exposed a truecolor `/dev/fb0` through fbdev emulation. The
experimental adapter queried the Linux fbdev fixed and variable
attributes and checked mapped length against reported framebuffer memory.

| GOP mode | Pixel format | Pitch | Visible mapping | Evidence |
| --- | --- | --- | --- | --- |
| 1024×768 | XRGB8888 | 4096 B | 3,145,728 B | [Launcher](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-ovmf-1024x768-launcher.png) · [Notes typed](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-ovmf-1024x768-notes-typed.png) |
| 1280×800 | XRGB8888 | 5120 B | 4,096,000 B | [Launcher](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-ovmf-1280x800-launcher.png) · [Notes typed](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/images/x86-ovmf-1280x800-notes-typed.png) |

At each mode HATOS PID 1 launched the compositor and Iced launcher, and
the virtual USB tablet opened Notes. Keyboard input visibly changed the
text area. The adapter preserves the current 1024×768 RGB565 Wayland
canvas, scales it to the physical mode using nearest-neighbor sampling,
and expands to XRGB8888 on each presentation. This proves the simpledrm
path. The fixed RGB565 production framebuffer mapping still needs a
mode-aware backend for UEFI, and the prototype copies the whole frame
and stretches non-4:3 modes. The integration belongs in #184. No GPU
acceleration or physical target was involved.

To reproduce, use a HATOS checkout at `de19d10` with the pinned Linux
submodule initialized. Save the four fixture files under
`build/x86-efi-graphics/`. The archived source copy keeps the spike
patch separate from the checkout.

```sh
mkdir -p build/x86-efi-graphics/src
git archive HEAD | tar -x -C build/x86-efi-graphics/src
(cd build/x86-efi-graphics/src && patch -p1 < ../compositor.patch)
rustup target add x86_64-unknown-linux-musl
bash build/x86-efi-graphics/build.sh
python3 build/x86-efi-graphics/smoke.py
```

The smoke prints the actual queried modes and retains screenshots and
serial logs in the printed run directories.

[Adapter patch](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-graphics/compositor.patch) ·
[Build fixture](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-graphics/build.sh) ·
[Kernel config](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-graphics/linux.config) ·
[VM smoke](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-graphics/smoke.py) ·
[Issue #201](https://github.com/OpenHATOS/hatos/issues/201)

### OVMF label-based storage and recovery

The HATOS root preflight originally required AArch64 ELF, so otherwise
valid x86-64 root executables fell back to the initramfs console. With
the native ELF machine check, pinned Linux 7.3.7 booted an ext4 root by
`LABEL=hatos-root` and mounted `LABEL=hatos-data` writable.

| Q35/OVMF TCG run | Root | Data | Result |
| --- | --- | --- | --- |
| SATA | `/dev/sda1` read-only | `/dev/sda2` writable | Wrote and flushed the marker, then powered off through HATOS PID 1 |
| Same disk on virtio-blk | `/dev/vda1` read-only | `/dev/vda2` writable | Read the persisted marker and powered off |
| Missing storage disk | Initramfs | Absent | Serial recovery answered a command and HATOS powered off |

The EFI disk is separate from the disposable GPT data disk. The latter
contains two 64 MiB ext4 partitions. The storage target runs the normal
HATOS storage service with a fixture fstab and a serial console. The
proof reads mount metadata and syncs the marker in the data volume.

Save the five linked files into `build/x86-efi-storage/` in a checkout
with the fix for #202. Initialize the pinned Linux submodule and install
the x86-64 musl Rust target. Run:

```sh
bash build/x86-efi-storage/build.sh
bash build/x86-efi-storage/disk.sh
HATOS_QEMU_ACCEL=tcg python3 build/x86-efi-storage/smoke.py
```

Each case writes a serial log in the run directory it prints. The disk
builder resets the disposable storage fixture before a new matrix run.

[Issue #202](https://github.com/OpenHATOS/hatos/issues/202) ·
[Kernel config](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-storage/linux.config) ·
[Guest build](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-storage/build.sh) ·
[Disk builder](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-storage/disk.sh) ·
[Guest proof](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-storage/proof.rs) ·
[VM smoke](https://raw.githubusercontent.com/wiki/OpenHATOS/hatos/research/x86-efi-storage/smoke.py)

### Reproducible Linux x86-64 HATOS guest

Build and boot the full HATOS userspace with the pinned Linux kernel:

```sh
just run-x86-linux
just smoke-x86-linux
just smoke-x86-linux --accel tcg
```

The headless smoke ran under QEMU/KVM and QEMU/TCG on Kudzu. Each run
booted twice through OVMF from a fresh EFI variable store. On both
boots, the guest ran native x86-64 userspace, switched PID 1 to
read-only ext4, mounted writable data, answered SSH, and powered off
cleanly. The first boot checked the console target and wrote a data
file. The second boot read the same file back. The USB tablet opened
Notes and the USB keyboard rendered `hatosvm` on the desktop.

The guest uses software scanout through simpledrm at 1024×768. The
physical Ryzen target, unattended network boot, and COSMIC remain
separate milestones.

![HATOS Notes after USB keyboard input](images/x86-linux-notes.png)

[Implementation in PR #305](https://github.com/OpenHATOS/hatos/pull/305).

### Reproducible Rust x86-64 HATOS desktop

Run `just run-x86-rust-desktop` to build and open the stock HATOS desktop in
OVMF QEMU. Run `just smoke-x86-rust-desktop` for a headless boot that verifies
PID 1 reaches `graphical.target`, captures the launcher, opens Notes with the
virtual mouse, and verifies that typed text appears in the editor. Find the
serial log and screenshots in the reported `build/x86-rust-desktop/` guest
directory.

The test uses the x86-64 bare-metal Rust kernel, a static musl guest and a
RAM-only root. The existing compositor uses OVMF fbdev output and polled PS/2
keyboard and mouse events. The VM now uses four vCPUs and local APIC
timer preemption. `just smoke-x86-rust-uefi` checks that CPU-bound pthreads
observe four distinct hardware APIC IDs. The kernel runs one process at
a time but can dispatch several threads of that process in parallel.
See [x86 Mini PC](x86-Mini-PC) for installed NVMe, persistent data and
physical Ryzen results. The Linux guest also verifies SSH.

![HATOS Notes after PS/2 input on the Rust kernel](images/x86-rust-notes.png)

[Implementation in PR #312](https://github.com/OpenHATOS/hatos/pull/312).

### COSMIC login and text editing on the Rust kernel in QEMU

The optional COSMIC test boots the x86-64 Rust kernel and HATOS PID 1
under QEMU/KVM with OVMF, VirtIO graphics, and 8 GiB of guest RAM (since [PR #393](https://github.com/OpenHATOS/hatos/pull/393); earlier builds needed up to 48 GiB). Use
the [COSMIC VM build instructions](https://github.com/OpenHATOS/hatos/blob/b0ade0434afc82ea9dea42b8e2447ee8dc8d703a/docs/kernel-build.md#cosmic-login-and-editor-vm), then open the GTK console
with `just run-x86-cosmic`.

The COSMIC greeter authenticated the disposable user through greetd
and PAM as UID 1001. COSMIC Text Editor opened a newly created file.
The test typed a sentence and a newline, saved with Ctrl+S, and
verified all 40 bytes from inside the guest.

![Saved text in COSMIC on the HATOS Rust kernel](images/x86-cosmic-editor.png)

[Implementation and verification in the merged PR](https://github.com/OpenHATOS/hatos/pull/349).

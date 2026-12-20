# HATOS x86-64 development handoff

December 10, 2026 · [x86-64 port](x86-64-Port) · [Physical mini PC](x86-Mini-PC) · [COSMIC hardware plan](COSMIC-on-Ryzen)

The VM and mini PC can share the x86-64 musl userspace and the native kernel's Linux ABI work. They need separate boot, device, and graphics checks. Record the kernel, userspace, boot artifact hash, and target for each result.

| Lane | Verified result | Source |
| --- | --- | --- |
| Pinned upstream Linux in QEMU | OVMF/KVM and TCG, static musl userspace, SSH, read-only ext4 root, persistent data across two boots, USB input and the stock desktop | [PR #305](https://github.com/OpenHATOS/hatos/pull/305) |
| Native HATOS Rust in QEMU | OVMF boot to a static musl test init and the stock HATOS desktop. The stock graphical smoke uses a RAM root, firmware framebuffer and PS/2 input. Native Hat Rack ext4 tests cover a separate persistent profile. | [PR #312](https://github.com/OpenHATOS/hatos/pull/312), [native test commands](#build-and-test-the-vm) |
| COSMIC on native HATOS Rust in QEMU | Authenticated COSMIC session, all five core apps in one pinned image, ext4 persistence, and VirtIO GPU and sound | [Combined qualification #357](https://github.com/OpenHATOS/hatos/issues/357#issuecomment-7593988772) |
| Linux fallback on the physical mini PC | iPXE boot to the HATOS launcher. A later diagnostic userland image also reached an authenticated COSMIC desktop. | [Physical mini PC results](x86-Mini-PC#cosmic-on-the-mini-pc-verified-2026-12-10) |
| Native HATOS Rust on the physical mini PC | iPXE RAM boot to an authenticated COSMIC session with HATOS PID 1. USB login, Terminal and Text Editor verified at 1920x1080; Files previously verified at 800x600. The NVMe driver identifies the disk and, with `hatos.nvme-data=1`, mounts and flushes the `hatos-data` GPT partition (verified in QEMU). A separate musl fixture verified DHCP, ICMP, DNS and HTTP on the I225-V. No sound yet. | [Display measurements](x86-Mini-PC#display-modes-and-frame-copy-cost), [PR #393](https://github.com/OpenHATOS/hatos/pull/393), [Intel Ethernet](x86-Mini-PC#igc-i225-v-driver) |

[Live installer](x86-Mini-PC#live-installer), December 12: verified Iced
confirmation, cancellation and NVMe boot on the mini PC. Terminal and Text
Editor ran on the installed Rust kernel. A file saved in the editor
survived a cold boot. Put NVMe first in Aptio's fixed device priorities. QEMU
booted both read-only slots with no NIC and checked persistent home ownership.
On December 20 the reinstall after the 64 KiB kernel stack fix
([#590](https://github.com/OpenHATOS/hatos/issues/590)) reached the greeter from
NVMe on the first boot and again after a cold power cycle, with no reset loop.

## Build and test the VM

Install the Rust targets `x86_64-unknown-linux-musl` and `x86_64-unknown-uefi`. The recipes need QEMU x86-64, OVMF, dosfstools, mtools, and binutils. The Linux recipe also needs the pinned `linux/` submodule and the Linux kernel build tools. Set `OVMF_DIR` if the default firmware path differs on the host. Use matching OVMF code and variable images, with a writable copy of the variables for each guest.

From the repository root:

```sh
just build-x86-linux
just smoke-x86-linux
just smoke-x86-linux --accel tcg

just smoke-x86-rust-uefi
just smoke-x86-rust-desktop
just run-x86-rust-desktop
```

The Linux build produces `boot.efi`, `root.ext4`, and `data.ext4` under `build/x86-linux/`. The guest runner places the EFI stub at `EFI/BOOT/BOOTX64.EFI` and attaches the separate root and data volumes. Keep the upstream submodule clean and change the config fragment or image staging when adapting the guest.

The native Rust build embeds its initramfs in the EFI application. `just smoke-x86-rust-uefi` checks the Linux ABI from ring 3. `just smoke-x86-rust-desktop` additionally checks that the stock desktop renders, opens Notes with the mouse, and renders typed text. Keep both checks. Read the serial log and screenshots in the per-run artifact directory before diagnosing a black window. An OVMF splash, a scanout test pattern, and a working user desktop establish different stages of boot.

On the COSMIC topic branch, additional native probes include:

```sh
HATOS_X86_SMOKE_COSMIC_MEMORY=1 just smoke-x86-rust-uefi
HATOS_X86_SMOKE_VIRTIO_GPU=1 just smoke-x86-rust-uefi
HATOS_X86_SMOKE_VIRTIO_SOUND=1 just smoke-x86-rust-uefi
HATOS_X86_SMOKE_PCM_USERSPACE=1 just smoke-x86-rust-uefi
just smoke-rack-x86-native --full-disk --base-fallback
```

## Build the full COSMIC VM

The latest combined run used the local topic branch `x86/issue-351-cosmic-shell` in `/var/tmp/hatos-cosmic-vm`. The tested code baseline is `0b22d8d521dad713ee15278daa0e114b260cc1d4`. Documentation continued through `3768a80862418a322b3e8fdba4579b5fe80f8adb`. These refs were available in Kudzu's shared Git repository at handoff. The extended COSMIC changes were still local, so the commands below require that topic revision or its eventual merged equivalent. The earlier [merged editor milestone is PR #349](https://github.com/OpenHATOS/hatos/pull/349).

```sh
podman build -t localhost/hatos-cosmic-vm config/cosmic-vm
container=$(podman create localhost/hatos-cosmic-vm)
payload=$(mktemp -d)
podman export "$container" | tar -xf - -C "$payload" --no-same-owner
podman rm "$container"

bash scripts/build-cosmic-store.sh
HATOS_COSMIC_ROOT="$payload" HATOS_X86_RUST_DATA=1 \
    HATOS_COSMIC_STORE_BIN=build/x86-cosmic/store/hatos-cosmic-store-probe \
    just build-x86-cosmic

cargo run --locked --release -p hatos-image -- build-volume \
    --data-layout config/data-layout --out build/x86-cosmic/data.ext4
python3 scripts/hatos-x86-rust-desktop.py --cosmic \
    --data-disk build/x86-cosmic/data.ext4 --audio pipewire
```

The build prompts for the disposable `cosmic` login password. Use a fresh ext4 image on the first boot, then reuse it across reboots. The data-enabled EFI is `build/x86-cosmic/boot-data.efi`. The kernel mounts the volume at `/data` and binds its home and var trees at `/home` and `/var`. Use a separate writable image per concurrent VM. Use `--audio wav` to collect `virtio-sound.wav` in the guest artifact directory. Install the Store's trusted offline catalog for the COSMIC user before testing Store transactions.

The tested image used Alpine COSMIC 1.0.15-r0 packages, Mesa llvmpipe, one KVM vCPU, VirtIO graphics and sound, and 49,152 MiB of configured guest RAM. With Terminal and Store open after reboot, QEMU used about 10.4 GiB RSS. Two desktop VMs in Kudzu's memory-limited VM slice caused severe reclaim and prolonged firmware startup. For repeatable measurements, use one desktop guest at a time and record host RSS separately from configured guest RAM.

Since [PR #393](https://github.com/OpenHATOS/hatos/pull/393) the kernel sizes memory from the UEFI memory map and maps pages on first use, so the COSMIC VM is configured with 8 GiB of guest RAM. A logged-in session with the panel and dock used about 3 GiB of host memory. The 49,152 MiB figure above describes the earlier qualification build.

The qualification EFI SHA-256 was `ccabfad75b1dfda0e209700b40d4f5f5f66f2b9afd88c422fb778d04ecf66a68`. Results:

- **Desktop and recovery.** Verified password login, lock and unlock, logout, and second login. A forced system-bus startup failure reached the interactive HATOS serial recovery console. Console reads block unless opened with `O_NONBLOCK`.
- **Files and Edit.** Files opened a document in Edit. A 60-byte save matched the fixture byte for byte and remained readable after reboot.
- **Terminal.** Verified PTY resize, background and foreground jobs, Ctrl+C, and a second tab. BusyBox was used for the shell fixtures. The staged uutils `cat` aborted on an unimplemented SIGSEGV action until [PR #437](https://github.com/OpenHATOS/hatos/pull/437) (merged as [`3477118`](https://github.com/OpenHATOS/hatos/commit/3477118)): the kernel now accepts default dispositions for every catchable signal, and `cat` 0.13.0 reports a missing file with exit status 1 on the mini PC.
- **Media Player.** Opened a VP8/Vorbis/SubRip Matroska clip via the COSMIC file picker, rendered subtitles, and passed pause, resume, and seek. QEMU recorded 32 seconds of stereo PCM. A separate PipeWire run verified non-silent samples on both channels and active links to the host HDMI playback device.
- **Store.** The HATOS COSMIC Store adaptation installed and launched a signed Hat Rack fixture, upgraded it to 2.0.0, kept the upgrade across reboot, and removed it. Catalogs are signed and offline. The standard VM has networking disabled, and XWayland, the FUSE document portal, and guest PipeWire portal features remain unavailable. Host PipeWire playback uses QEMU's audio backend.

[Release record](https://github.com/OpenHATOS/hatos/issues/357#issuecomment-7593988772) · [Player controls](https://github.com/OpenHATOS/hatos/issues/355#issuecomment-7594134119) · [PipeWire result](https://github.com/OpenHATOS/hatos/issues/357#issuecomment-7594225591) · [Terminal result](https://github.com/OpenHATOS/hatos/issues/353#issuecomment-7594321525)

## Unify VM and hardware development

> **Update, December 10, 2026.** The hardware and VM kernels are now one line of code, merged to `main` in [PR #393](https://github.com/OpenHATOS/hatos/pull/393), and the full COSMIC session runs on the mini PC. The steps below are kept as the handoff record. Remaining hardware work is tracked in the milestone "x86-64 mini PC — installable desktop" ([#383](https://github.com/OpenHATOS/hatos/issues/383) to [#392](https://github.com/OpenHATOS/hatos/issues/392)).

1. Use the tested native kernel baseline for a fresh hardware integration branch and replay the physical commits. At handoff, the mini-PC branch was `x86/issue-184-linux-guest` in the shared amd worktree. Review the changes in `x86_64/pci.rs` and carry the physical boot hooks from `main.rs` into the current entry-module layout.
2. Keep a minimal hardware EFI alongside the desktop images. On the mini PC, the preferred PE image base was above the bring-up kernel's 4 GiB identity map. The physical branch sets `/base:0x10000000` in `kernel/.cargo/config.toml`. Build that branch from `kernel/` so Cargo reads the local config. The QEMU build scripts run from the repository root. Check the actual PE and runtime load addresses before changing the mapping. The mini PC has no COM1 cable, so preserve GOP diagnostics for the first boot.
3. Keep the physical Linux netboot config separate from the QEMU Linux config. The mini PC needs its actual NIC and storage drivers. Check initramfs ordering and classify input by device capabilities. USB enumeration on the bench assigns event numbers differently from the VM. Treat the I225-V DHCP offer, xHCI descriptors, and GOP diagnostics as bring-up results. Verify HID reports, complete IP configuration and socket I/O, and a usable display path on the hardware.
4. Reuse the same userspace and validation fixtures as the device drivers mature. Test a static musl init, PID 1 and process creation, IPC and PTYs, a display frame and input event, then the stock desktop and full COSMIC session. Keep emulated VirtIO results separate from physical GPU, USB, and network ones. Boot physical tests from recovery media or the bench's netboot setup and use disposable storage for write tests.
5. Record serial or GOP output, VM screenshots or physical HDMI capture, memory, and the active graphics and input backends alongside each revision. Keep the Linux fallback as a control for the same board and test fixture. HATOS COSMIC's current VM runs no guest NIC, so its serial log is local. The host OpenObserve check does not establish direct guest telemetry export.

Follow [#350](https://github.com/OpenHATOS/hatos/issues/350) for the combined COSMIC VM and [#358](https://github.com/OpenHATOS/hatos/issues/358) for hardware qualification. The pinned VM passed the primary workflows. Local and GitHub release gates are tracked separately from those runtime results.

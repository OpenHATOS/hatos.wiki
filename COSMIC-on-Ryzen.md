# Optional COSMIC desktop on Ryzen

Research and proposed plan, December 8, 2026.

> **Status, December 10, 2026.** COSMIC has since run on the physical mini PC in two ways: on the Linux fallback kernel, and on the HATOS Rust kernel with HATOS PID 1 (greeter, login, Terminal, Text Editor and Files; [PR #393](https://github.com/OpenHATOS/hatos/pull/393), merged 2026-12-11). See the [mini PC page](x86-Mini-PC#cosmic-on-the-hatos-rust-kernel-verified-2026-12-10). The plan below is kept as written. Follow-up work (native display mode, network, storage, installer, OTA, sound, SMP) is tracked in the milestone "x86-64 mini PC — installable desktop".

Build COSMIC as an opt-in x86-64 HATOS image profile on upstream Linux. HATOS PID 1 would supervise the system services and a separate COSMIC graphical session. The existing HATOS graphical target remains the default. The first physical milestone is unattended network boot on one dedicated Ryzen test machine.

## What is established

- The x86-64 QEMU/KVM spike ran HATOS PID 1, the stock HATOS desktop with software rendering, SSH, USB input, and clean shutdown on pinned Linux. Reproducible repository recipes and physical bring-up remain part of the [x86-64 port plan](x86-64-Port) and [issue #184](https://github.com/OpenHATOS/hatos/issues/184).
- Alpine ships x86-64 musl builds of the COSMIC compositor and session manager. The compositor package depends on GBM, libinput, libseat, libudev and other shared libraries. This is a packaging reference for HATOS. The Rust-kernel VM result below verifies HATOS PID 1 with VirtIO graphics. Native graphics qualification remains a hardware milestone. [Alpine compositor](https://pkgs.alpinelinux.org/package/v3.24/community/x86_64/cosmic-comp) · [Alpine session](https://pkgs.alpinelinux.org/package/edge/community/x86_64/cosmic-session)
- The reference machine in the port plan, Kudzu, has a Ryzen 7 5800X and an RTX 3060 (GA106) driving its display. Confirm the actual bench machine, wired NIC, firmware capabilities, display GPU PCI ID, and monitor connection before choosing drivers. An AMD GPU supported by `amdgpu` needs matching firmware and Mesa RadeonSI for EGL/GBM. For the recorded RTX 3060, evaluate Nouveau with matching firmware and Mesa's NVK/Zink path, or a compatible NVIDIA kernel module and matching userspace. Verify the latter's library and loader requirements before choosing it for a musl image. [Linux AMDGPU hardware guide](https://kernel.org/doc/html/v6.13/gpu/amdgpu/driver-misc.html) · [Mesa NVK](https://docs.mesa3d.org/drivers/nvk.html) · [NVIDIA open kernel modules](https://github.com/NVIDIA/open-gpu-kernel-modules/)

## Milestones

### 1. Establish unattended netboot on the target Ryzen machine

1. Confirm that the firmware can boot from the selected wired NIC. Set the dedicated bench to boot from the network by default after one-time setup. Use UEFI HTTP Boot to chainload iPXE where firmware supports it, or use DHCP/PXE with TFTP to load the UEFI iPXE binary. Scope the boot configuration to the bench and distinguish firmware clients from iPXE clients to avoid a chainload loop. Record Secure Boot requirements for the chosen boot chain. [iPXE UEFI HTTP Boot](https://ipxe.org/appnote/uefihttp) · [iPXE chainloading](https://ipxe.org/howto/chainloading) · [iPXE Secure Boot](https://ipxe.org/secboot)
2. Start with a small known-good x86-64 Linux kernel and RAM-only initramfs over HTTP. Confirm that the NIC works after firmware hands off to Linux. Then boot a minimal HATOS PID 1 image and verify console, a wired IPv4 address, and SSH. Include the target NIC driver and firmware in the early boot payload as needed, and use DHCP or an explicit bench configuration in place of QEMU-specific network settings.
3. Publish immutable, revisioned kernel and root artifacts with hashes. Use a per-machine boot script to select one complete revision. Stage and verify the artifacts before switching the boot script atomically. Start with an initramfs root. If the desktop outgrows a practical initramfs, keep early boot small and fetch and verify a separate read-only root image. Keep development boots independent of the machine's internal disks.
4. Give automation a way to reboot the machine after publishing and a separate way to reset or power-cycle it after a failed boot. Select and test the recovery mechanism the actual bench supports. Require an SSH or console marker containing the expected revision by a bounded deadline. On failure, restore the last known-good boot selection and reset the machine. Collect boot logs or console output outside the guest so a hang can still be diagnosed.

**Acceptance:** Cold boot the bench from the network, publish a second revision and boot it remotely, then intentionally fail the health check and recover the previous revision. Verify the running revision and retain the logs for each run. The cycle after initial setup requires no local keyboard, removable media, or on-site power cycle.

#### Virtual rehearsal

On December 8, 2026, QEMU Q35 and OVMF booted the pinned Linux 7.3.7
HATOS guest by PXEv4 on a virtual virtio NIC. QEMU supplied DHCP and
TFTP. OVMF fetched an EFI image carrying the full HATOS initramfs.
The guest reached the graphical target and SSH, and shut down cleanly.
The RAM-root test attached no guest disk. SSH confirmed that
`/sys/class/block` was empty.

A separate run exercised deployment and recovery with two EFI images
and a fixed root/data disk. The host changed the published TFTP
selection and reset the VM through QMP. SSH reported the candidate's
unique command-line marker. A missing release produced `PXE-E23`.
Restoring the last healthy selection and resetting restored SSH.

The physical milestone still requires the Ryzen firmware, its wired
NIC, an out-of-guest reset mechanism, and a test on the actual network.
[PXE selection and recovery](https://github.com/OpenHATOS/hatos/issues/298#issuecomment-7531801825) · [Diskless boot](https://github.com/OpenHATOS/hatos/issues/298#issuecomment-7531875929).

### 2. Complete the reproducible x86-64 Linux guest profile

Parameterize guest builds and root staging for `x86_64-unknown-linux-musl`. Use the pinned Linux source with an x86 configuration and separate build outputs. Add local build and smoke recipes for QEMU/KVM with OVMF, plus a way to build the same revision for netboot. Verify PID 1, USB input, networking, recovery console, shutdown, and storage when enabled. Reuse the x86-64 port work and track hardware results against [issue #186](https://github.com/OpenHATOS/hatos/issues/186).

### 3. Verify native graphics on the physical bench

Use the netboot profile to iterate on kernel DRM/KMS, GPU firmware and matching userspace. Require working display modesetting, hardware-backed EGL/GBM, correct input enumeration and session device access. Record the active renderer and GPU so software rendering cannot satisfy the acceleration check. Test physical monitor output and USB keyboard and mouse before pulling in the full desktop.

### 4. Package and supervise the optional COSMIC session

Pin a coherent package set from a single Alpine release or reproducible snapshot. Include the musl loader, libraries, graphics drivers, fonts, XKB data, icons and desktop assets that the session needs. Record versions, licenses and redistribution requirements. Keep writable user configuration separate from the read-only system image.

Add a proposed `cosmic.target` and a session launcher that creates a per-user runtime directory, starts D-Bus, and runs the desktop as an ordinary user. Evaluate libseat with seatd and add a login/session service if COSMIC features require one. Use the existing HATOS service conflict mechanism to hand off the seat between the console, HATOS compositor and COSMIC. Tie service readiness to a working session and verify teardown releases the display and input devices. Keep startup policy in units and session code.

### 5. Qualify the desktop profile on the reference hardware

Netboot into COSMIC, launch a terminal and file manager, test display and input, persist user settings across reboot, and recover the console after logout or startup failure. Measure idle memory, time to usable desktop and interaction under load before defining hardware support. Verify the greeter, screen lock, audio, portals and XWayland before advertising them. Test HATOS UI applications as Wayland clients and account for launcher actions that expect the HATOS compositor's launch socket.

### Rust-kernel COSMIC VM result

See the [x86-64 development handoff](x86-64-Development-Handoff) for the tested five-app image, persistent ext4 workflow, and physical integration baseline. The editor test below records the earlier merged milestone.

The optional QEMU/KVM image runs COSMIC on the x86-64 HATOS Rust kernel
and HATOS PID 1 with VirtIO graphics. It verified graphical password
login, creation of an empty file, editing in COSMIC Text Editor, and
an exact 40-byte readback after saving.

Follow the [VM build and launch instructions](https://github.com/OpenHATOS/hatos/blob/b0ade0434afc82ea9dea42b8e2447ee8dc8d703a/docs/kernel-build.md#cosmic-login-and-editor-vm) to reproduce the
test. The image stores the test home directory in RAM. The Ryzen bench
and the upstream Linux profile are tracked in [issue #300](https://github.com/OpenHATOS/hatos/issues/300).

The [persistent COSMIC data VM](https://github.com/OpenHATOS/hatos/blob/main/docs/kernel-build.md#cargo-in-the-cosmic-data-vm) includes the CA bundle, musl linker files and Cargo configuration. Use `--network` for user-mode VirtIO Ethernet. A host-built dynamic Rust program ran in QEMU. Installing the Rust toolchain in the guest is separate work. When reusing an Alpine payload, check that `test -s "$payload/etc/ssl/certs/ca-certificates.crt"` succeeds. The preserved COSMIC 1.0.15 export already includes this file.

## References

- [System76 COSMIC desktop source and components](https://github.com/pop-os/cosmic-epoch)
- [HATOS x86-64 port and verified QEMU/KVM results](x86-64-Port)
- [Existing Raspberry Pi U-Boot network workflow](https://github.com/OpenHATOS/hatos/blob/main/docs/uboot-network.md)
- [HATOS service and target management](https://github.com/OpenHATOS/hatos/blob/main/docs/services.md)

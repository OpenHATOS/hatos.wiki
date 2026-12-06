# Sonim XP8: HATOS port research and plan

Research snapshot: December 6, 2026. Delivery is tracked in the [Sonim XP8 HATOS port milestone](https://github.com/kerryhatcher/hatos/milestone/14) and the [HATOS Roadmap](https://github.com/users/kerryhatcher/projects/5). Estimates and proposed work below are planning guidance, not a claim that HATOS already runs on the phone.

## Goal and recommended approach

Bring HATOS userspace and its compositor to the Sonim XP8 (XP8800) as a rugged touchscreen handheld, while retaining the Raspberry Pi 3 B as a supported target. Start with the XP8 project's existing device-specific Linux kernel and microSD boot chain. HATOS already targets the AArch64 Linux ABI and has a Linux fallback, so this path can reuse existing phone hardware support. A port of the HATOS bare-metal Rust kernel to Qualcomm SDM630 is a separate, much larger effort.

Start with a functional QEMU `virt` handheld for userspace development, then verify real boot, display, input and hardware on the phone. QEMU `virt` is a generic virtual platform, not an SDM630 model. VM success cannot establish Qualcomm boot-chain, panel, GPU, modem, charging, thermal or suspend behavior. [QEMU `virt` documentation](https://www.qemu.org/docs/master/system/arm/virt.html)

## Existing work and sources

- [XP8800 OS and bring-up repository](https://github.com/kerryhatcher/xp8800): bootloader and microSD work, Linux device tree and patches, hardware test reports, Rust applications, and an append-only project worklog. Its [virtual XP8 research](https://github.com/kerryhatcher/xp8800/blob/7e0ccbcaeba3be7fabd4f30586bdfe3e8499829e/docs/virtual-xp8-research.md) is a design proposal, not a completed emulator.
- [XP8 hardware reference repository](https://github.com/kerryhatcher/XP8) and [published hardware reference](https://www.kerryhatcher.com/xp8/): boot chain, display, touch, power and wireless research. The [mainline Linux status](https://www.kerryhatcher.com/xp8/mainline-linux/) distinguishes SoC-level support from board-level results.
- [XP8 draft blog post](https://github.com/kerryhatcher/www.kerryhatcher.com/blob/XP8-blog-post/src/content/posts/2026-11-28-saving-a-sonim-xp8-from-the-landfill.md): development history, webcam and switchable-USB test bench, boot failure investigation and application work.
- [HATOS](https://github.com/kerryhatcher/hatos): Rust userspace, PID 1, Wayland compositor and Iced UI, plus Raspberry Pi and Linux/QEMU build and test infrastructure.

## Existing phone status

The XP8800 project reports that this unit's unlocked boot chain starts U-Boot and a customized Linux kernel from microSD. Its reports describe working native display, multitouch, GPU, Wi-Fi, Bluetooth, speakers, cameras and basic charging. The later XP8 work also reports LTE IPv4 data and tethering, plus Rust handheld software. These are results reported by that project, not HATOS port results. LTE data does not establish voice or SMS support.

Open work includes CPU frequency scaling, deep sleep, faster charging, microphone/headset routing and full phone service. The panel's initial bias enable depends on boot firmware, and the project documents an attached-USB boot reset and other board-specific constraints. Consult the [device status and quirks](https://www.kerryhatcher.com/xp8/mainline-linux/) and [boot-chain notes](https://www.kerryhatcher.com/xp8/boot-chain/) before hardware work.

The XP8800 project records unit-specific backup and recovery rules: protect modem/NV partitions, keep `rmtfs` read-only with verified RAM copies, preserve the stock recovery path, and follow that project's current operator-approval instructions before touching the phone. Do not copy unit-specific private data into a VM or publication.

## Feasibility and effort

The existing XP8 Linux work makes a HATOS userspace port practical, but it does not remove integration work. The estimates below are rough, incremental efforts for one experienced systems developer; they assume the existing build and phone tests can be reproduced. Hardware and graphics problems can change them substantially.

| Milestone | Indicative effort | Main unknowns |
| --- | --- | --- |
| HATOS userspace boots on existing XP8 Linux | 1–3 weeks | Root filesystem, PID 1 mounts and service readiness, recovery and logs |
| Interactive HATOS graphical prototype | 3–8 additional weeks | Display backend, touch, portrait geometry, text input and physical keys |
| Useful connected handheld | 2–4 additional months | Power and audio, Wi-Fi/LTE integration, suspend, update and recovery reliability |
| Dependable voice and SMS | Several further months; high uncertainty | Modem services, call audio, carrier and suspend testing |
| HATOS Rust kernel on XP8 | Many months to years | Qualcomm platform drivers, display, storage, power, wireless and modem; parity is uncertain |

HATOS's current compositor assumes a 1024 × 768, two-byte-per-pixel framebuffer and fixed mapping. Its input path handles tablet-style pointer coordinates; the Wayland seat advertises keyboard and pointer and does not advertise touch. The XP8's display path and actual touch events need explicit handling. Graphics acceleration also requires assessing the XP8 Mesa/GLES stack and dynamically loadable libraries against HATOS's static-musl approach. See [display and touch issue #164](https://github.com/kerryhatcher/hatos/issues/164) and [XP8 graphics notes](https://www.kerryhatcher.com/xp8/mainline-linux/).

## QEMU spike: tested results

On December 6, 2026, QEMU 11.1.3 on an x86-64 host booted a minimal `virt` kernel built from the existing XP8800 Linux source at `1bb1c307`, with pre-existing XP8 modifications and a separate VM configuration. Four emulated Cortex-A53 CPUs, 1 GiB RAM and a 1080 × 1920 virtio GPU were used. A synthetic initramfs mounted the basic virtual filesystems and ran an existing statically linked XP8 framebuffer shell once. The guest detected the framebuffer, keyboard and tablet; the shell exited successfully and a QMP screenshot showed its six-tile portrait UI. Its precise binary source revision was not established. No input interaction was tested.

A second test used the older postmarketOS Sony Pioneer proof-of-concept root filesystem found in the XP8800 pmbootstrap workspace. A **partial, private disposable copy** omitted inaccessible root-only files, password databases, SSH host keys and home/root contents; ownership was normalized to root. Its `fstab` was changed for the virtual root disk, script execution was enabled in the VM kernel, and the first-boot password wizard was masked. With QEMU snapshot mode, no network and no physical disk, Linux 7.2.15 mounted the ext4 copy and systemd reached **Basic System** and **Login Prompts** within 55 seconds. Multi-User System was not reached before timeout; nftables, zram swap and QRTR TFTP failed. Login, the XP8 graphical session and real hardware services were not verified.

These are two distinct tests: the screenshot was from the static shell in a synthetic initramfs, not from the copied postmarketOS rootfs. Neither booted HATOS. Scratch artifacts are local development files, not a reproducible release or a publishable phone image. See [spike results in #171](https://github.com/kerryhatcher/hatos/issues/171#issuecomment-7465577491).

## Implementation plan

1. **Establish the phone baseline — [#162](https://github.com/kerryhatcher/hatos/issues/162).** Pin the XP8 kernel, patches, device trees, firmware and boot chain; document licensing, recovery and the existing hardware test process.
2. **Create the VM — [#171](https://github.com/kerryhatcher/hatos/issues/171).** Build a separate AArch64 Linux `virt` kernel/configuration and reproducible `just` launch path. Boot HATOS initramfs with serial and QMP, then add disposable virtio storage, isolated networking, a portrait virtio GPU and keyboard/tablet. Construct a complete sanitized XP8-derived rootfs where needed, preserving ownership and using a VM-specific service profile. Do not reuse real modem/NV data. Start with the 2D graphics backend; verify actual framebuffer geometry and format before adding acceleration. [QEMU virtio GPU documentation](https://www.qemu.org/docs/master/system/devices/virtio/virtio-gpu.html)
3. **Boot HATOS userspace — [#163](https://github.com/kerryhatcher/hatos/issues/163).** Build and stage a device-specific root filesystem, verify PID 1 and services, and demonstrate the microSD path with recovery on approved hardware.
4. **Implement display, touch and handheld session — [#164](https://github.com/kerryhatcher/hatos/issues/164), [#165](https://github.com/kerryhatcher/hatos/issues/165).** Support actual framebuffer or KMS geometry and format, orientation and touch events; adapt portrait layout, text input and physical-key handling. A VM tablet click is not evidence of multitouch or real-panel operation.
5. **Add VM tests — [#172](https://github.com/kerryhatcher/hatos/issues/172).** Model boot and service checks on the Pi QEMU smoke tests. Exercise portrait rendering and input with bounded timeouts, QMP screenshots, serial logs, clean teardown and disposable state. Keep hardware-only checks separate.
6. **Integrate device capabilities — [#166](https://github.com/kerryhatcher/hatos/issues/166), [#167](https://github.com/kerryhatcher/hatos/issues/167).** Integrate Wi-Fi and LTE data, battery, charging, audio and power management while retaining the modem data protections and recording unverified capabilities.
7. **Validate and assess next scope — [#168](https://github.com/kerryhatcher/hatos/issues/168), [#169](https://github.com/kerryhatcher/hatos/issues/169).** Exercise recovery, reliability and real-device behavior; document limitations and firmware provenance. Separately assess voice/SMS and the Rust-kernel path with staged go/no-go criteria.

The native dependencies on the issues record delivery ordering. VM work and the phone baseline can begin independently; a VM cannot replace the physical verification required for release readiness.

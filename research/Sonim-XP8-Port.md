# Sonim XP8: HATOS port research and plan

Research snapshot: December 6, 2026. Delivery is tracked in the [Sonim XP8 HATOS port milestone](https://github.com/kerryhatcher/hatos/milestone/14) and the [HATOS Roadmap](https://github.com/users/kerryhatcher/projects/5). Estimates and proposed work below are planning guidance, not a claim that HATOS already runs on the phone.

## Goal and recommended approach

The goal is a HATOS phone stack, including the HATOS bare-metal Rust kernel, PID 1, services, compositor and applications, while retaining Raspberry Pi 3 B support. Replace the host OS layers progressively and measure parity against the existing XP8 Linux system. The XP8 project's known-working device-specific Linux kernel and microSD boot chain are the **initial proof-of-concept baseline**, not the final kernel. They provide a hardware reference and a recovery and comparison path while HATOS userspace and then the Rust kernel are brought up.

'Full stack' here is the long-term direction for software HATOS can replace; it does not assume that Qualcomm's mask-ROM boot code, signed platform firmware, TrustZone/hypervisor, modem or DSP firmware can be replaced. Inventory those boundaries and investigate alternatives independently, retaining required firmware where replacement is unavailable or unproven. The goal is to minimize and document those dependencies, not silently claim they have been removed.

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
| HATOS Rust kernel on XP8 | Many months to years | Qualcomm platform drivers, display, storage, power, wireless and modem; full parity is uncertain |
| Replace remaining boot and peripheral firmware where possible | Unknown; research dependent | Signed boot chain, TrustZone, modem/DSP firmware, documentation and access restrictions |

HATOS's current compositor assumes a 1024 × 768, two-byte-per-pixel framebuffer and fixed mapping. Its input path handles tablet-style pointer coordinates; the Wayland seat advertises keyboard and pointer and does not advertise touch. The XP8's display path and actual touch events need explicit handling. Graphics acceleration also requires assessing the XP8 Mesa/GLES stack and dynamically loadable libraries against HATOS's static-musl approach. See [display and touch issue #164](https://github.com/kerryhatcher/hatos/issues/164) and [XP8 graphics notes](https://www.kerryhatcher.com/xp8/mainline-linux/).

## Full-stack target and platform boundaries

| Layer | Initial proof of concept | Long-term HATOS direction | Evidence and open questions |
| --- | --- | --- | --- |
| Applications and session | HATOS apps alongside the working XP8 Linux environment | HATOS handheld applications, compositor and session | Touch, portrait, keyboard, physical keys and accessibility must be verified on the phone. |
| PID 1 and services | Bring up HATOS PID 1 and service management on Linux; use existing XP8 integration where needed | HATOS-owned services and policy, replacing Linux-distribution integration incrementally | Network, radio, sensor, audio, power and update interfaces need documented contracts and tests. |
| OS kernel and drivers | Known-working XP8 Linux kernel, device tree and board patches | HATOS bare-metal Rust kernel with SDM630/XP8 platform support and the Linux ABI needed by HATOS userspace | No Rust-kernel XP8 boot has been demonstrated. Reuse architecture-independent kernel and userspace code, and replace Pi-specific devices with board-specific implementations. Keep Linux available for comparison and recovery. |
| Boot chain | Existing unlocked XP8 firmware, ABL and U-Boot microSD chain | HATOS-compatible loading and recovery; investigate replacing later boot stages where permitted | PBL is mask ROM. XBL/UEFI and secure components start before the OS; their replaceability and signing requirements need evidence. Preserve protected partitions and the recovery path. [XP8 boot chain](https://www.kerryhatcher.com/xp8/boot-chain/) |
| Peripheral and secure firmware | Existing Qualcomm/device firmware and required helper services | Replace or minimize dependencies where technically and legally feasible; document all retained components | Wi-Fi currently depends on modem startup and helpers; GPU, modem and DSP paths use device firmware, and secure-world access has restrictions. Replacing the OS kernel alone does not replace this firmware. [Wireless](https://www.kerryhatcher.com/xp8/wireless/) · [stock firmware](https://www.kerryhatcher.com/xp8/stock-firmware/) · [security](https://www.kerryhatcher.com/xp8/security/) |

### Rust-kernel research and bring-up sequence

1. **Record the Linux reference.** Capture boot handoff, device tree, memory and reserved regions, interrupt routing, clock/power requirements, storage layout, display/input behavior, userspace interfaces and known failure modes. Pin the sources and tests; use results as acceptance criteria, not as evidence that a new driver works.
2. **Build an isolated platform foundation.** Define an SDM630 platform boundary in the Rust kernel, preserve Pi support, and prove safe handoff from the existing loader, exception levels, memory map, timer, interrupt controller and a recoverable debug channel. Establish a non-destructive boot and rollback process before physical experiments.
3. **Boot core userspace.** Add CPU/SMP, memory management, system calls and the block/storage support needed for a HATOS initramfs or microSD root. Demonstrate the same HATOS binaries, PID 1, service readiness and recovery against both kernels. Investigate a firmware-provided framebuffer as an early display only if its lifetime and resources are proven.
4. **Replace hardware support in layers.** Bring up pin control, clocks, interconnect and power domains, PMIC buses and regulators; then panel/display and touch, buttons and battery/charging. Progress to USB, audio, Wi-Fi/Bluetooth, sensors, cameras and modem interfaces as each dependency is understood. Exact order depends on hardware evidence and service needs. GPU acceleration and modem/DSP communication are substantial independent projects.
5. **Compare and harden.** Test functionality, faults, suspend/thermal, data integrity, security, recovery and performance against the Linux baseline. Retain Linux as a fallback until equivalent requirements pass on the actual phone. Treat unavailable firmware or inaccessible secure-world functionality as explicit limits, not successful replacements.
6. **Review firmware replacement separately.** Inventory provenance, licenses, signing, interfaces, update responsibilities and replaceability for every boot and peripheral component. Explore later-stage replacements only after recovery is proven; do not assume OEM keys or access to locked-down stages. Phone bootloader changes and protected partitions remain governed by the XP8800 project's current safety and approval rules.

The QEMU `virt` VM can validate architecture-independent code, ABI, userspace, simulated input and selected virtual drivers. It does not execute the XP8's Qualcomm hardware or its firmware path. Hardware-in-the-loop tests, captured logs and explicit recovery procedures are required for each phone-specific milestone. Scope and sequencing for the Rust-kernel and voice/SMS work start with [#169](https://github.com/kerryhatcher/hatos/issues/169); additional implementation issues should be created as the platform inventory and interfaces become concrete.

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
7. **Validate the Linux proof of concept and plan replacement — [#168](https://github.com/kerryhatcher/hatos/issues/168), [#169](https://github.com/kerryhatcher/hatos/issues/169).** Exercise recovery, reliability and real-device behavior; document limitations and firmware provenance. Inventory and plan voice/SMS and Rust-kernel bring-up against this baseline.
8. **Replace the kernel and expand coverage.** Follow the Rust-kernel sequence above from safe boot through core userspace and phone-specific drivers. Split concrete implementation and test work into issues as interfaces are established. Maintain a tested Linux fallback until the Rust kernel meets the applicable phone acceptance criteria.
9. **Minimize remaining firmware dependencies.** Investigate replacement of later boot stages and peripheral firmware independently, and document retained components, restrictions and recovery. The mask-ROM and signed/secure components cannot be assumed replaceable.

The native dependencies on the issues record delivery ordering. VM work and the phone baseline can begin independently; a VM cannot replace the physical verification required for release readiness.

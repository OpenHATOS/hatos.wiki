# Switch and roll back app generations

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #340](https://github.com/OpenHATOS/hatos/issues/340)

CLI and Iced generation switching passed in Rust-kernel QEMU. Rollback restored the prior PID and frame and preserved user data.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

Worktree `the local spike checkout 340` on `spike/340-generations`.
Local commit `41d67b3`.
The prototype boots a private RAM initramfs on HATOS's AArch64 Rust kernel with
QEMU's Raspberry Pi 3 B machine. [Issue #340](https://github.com/OpenHATOS/hatos/issues/340)

## Method

The v2 tree stages next to v1 while processes still use v1. The only activation
writer publishes `/spike340/active` by same-filesystem rename. An optional GUI
request reads that selector once, parses the selected generation's #339
desktop entry, and spawns the fixed executable from the same tree. The
compositor tracks GUI instances by generation, with Wayland admission still
tied to the exact spawned PID. Rollback activates the saved v1 selection.

The real CLI exits after printing its version. A separate v1 process pins its
working directory and reopens the v1 asset and CLI after every switch.
The GUI executable carries #339's embedded Iced resources, and the probe
compares fingerprints from the rendered version caption. The user-file check
covers bytes written both before and after activation.

## Reproduction

From the worktree with the sibling #339 fixtures and session launcher built:

```sh
just smoke-packaging-spike340-cli
just smoke-packaging-spike340-gui
just check
```

See `spike340/README.md` for dependencies and path overrides. The smoke commands
record source binary SHA-256 hashes and QEMU serial logs under
`build/spike340/`.

## Evidence

CLI smoke passed with the original #339 ARM64 binaries. New selections reported
v1, v2 and v1. Live PID 3 reopened the v1 asset in all three phases. The probe
also rejected activation before v2 was staged and checked both user-file
writes survived rollback.

The integrated smoke passed with both real #339 CLI and Iced programs and
#339's current stock ARM64 launcher. The host matched both fixture startup
lines against the expected version, PID and generation-specific executable
path. The guest checked that the v1 desktop entry bytes were restored and
the v2 process remained live after rollback.

| Phase | New CLI | Resolved GUI registration | GUI PID | Subtitle fingerprint |
| --- | --- | --- | ---: | --- |
| Start v1 | v1 | Optional Fixture 339 (v1) | 7 | `385e925d9f1f630b` |
| Activate v2 | v2 | Optional Fixture 339 (v2) | 10 | `307ed7e72e28fe9b` |
| Roll back to v1 | v1 | Optional Fixture 339 (v1) | 7, resumed | `385e925d9f1f630b` |

The runner's SHA-256 hashes for all four fixtures match #339's `SHA256SUMS`.
`just check` exited successfully, including 1,913 userspace nextest passes,
kernel checks and 113 Python tests. An earlier exploratory run using a
December 4 launcher binary timed out after spawning v1. The current #339
stock launcher completed the sequence.

Evidence in the worktree:

- `build/spike340/cli-final.log` and `cli.serial.log`
- `build/spike340/gui-stock.log` and `gui-stock.serial.log`
- `build/spike340/check.log`

The documented GUI recipe rebuilt the kernel and compositor and booted with
the same fixture hashes and stock launcher as the passing run. It reached the
v1 fixture startup marker but had yet to present its v1 frame when the
redundant rerun was stopped at the coordinator's request. The cause of the
variable Wayland startup remains undetermined. Its partial serial trace is
`build/spike340/gui-rerun.serial.log`. The full passing run invoked
`python3 spike340/run.py --gui --launcher ../339/build/spike339/stock/hatos-ui`
after building the same kernel and compositor.

## Scope

The isolated initramfs keeps application generations and `/data` RAM-backed.
The probe exercises in-boot rollback. Durability across reboot or power loss,
retired-generation collection, the stock launcher grid, and physical Pi
verification are outside this experiment. The relevant
[Package Management Research wiki](https://github.com/OpenHATOS/hatos/wiki/Package-Management-Research)
result is drafted in `spike340/README.md` for the installation and recovery
section. The Pi 3 B system update page covers the separate OS update flow.

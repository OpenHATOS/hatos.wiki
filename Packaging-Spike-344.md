# Measure package update cost on the Pi 3 B

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #344](https://github.com/OpenHATOS/hatos/issues/344)

Six physical Pi runs passed. GUI update and rollback took 54.60–54.94 s of guest time with 26.56 MB peak measured allocation.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

The real #339 CLI and Iced GUI executable fixtures passed isolated staging, activation and rollback over wired Ethernet on December 9, 2026. All selections matched the original fixture hashes. The CLI also executed on all three selections.

| Fixture | Trials | Received gzip bytes | SSH sent bytes | Guest update + rollback | Host SSH wall | Peak ext4 allocation | Peak live Rust heap |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| CLI | 3 | 203,957 | 206,808 | 2.74–2.82 s | 11.02–11.16 s | 1,028,096 B | 151,379 B |
| GUI | 3 | 5,126,384 | 5,132,232 | 54.60–54.94 s | 67.53–67.79 s | 26,562,560 B | 151,382 B |

Ranges span completed trials. The measured phases below use medians.

| Fixture | Receive and sync | Stage | Activate selector | Restore selector | Two generations after cache eviction |
| --- | ---: | ---: | ---: | ---: | ---: |
| CLI | 0.656 s | 1.225 s | 0.448 s | 0.434 s | 819,200 B |
| GUI | 13.499 s | 31.093 s | 0.454 s | 0.446 s | 21,430,272 B |

Verified the scratch directory was absent after cleanup. The first recursive cleanup failed with `Invalid seek`. The SSH server rejected the first explicit cleanup command at its 4 KiB command limit. A shorter loop removed the known files and directories under the original scratch path. The SSH client timed out before the scratch root was removed. A follow-up command removed the remaining helper and empty root, then verified absence.

## Comparison and packaging defaults

The historical generation 5 full OS update transferred **94,655,035 bytes** and took about **15 minutes** to fetch, verify, stage and read back on the physical Pi 3 B. The CLI and GUI archive payloads were **0.215%** and **5.416%** of that release, respectively. Together they total **5,330,341 bytes** or **5.631%** of the image download. Different transports, media and verification paths make this a scale comparison. The historic run did not provide comparable updater RSS and trial-tree allocation figures. [Historical full-image acceptance checks](https://github.com/OpenHATOS/hatos/blob/8243a81/docs/system-updates.md#acceptance-checks)

- **Compression.** Use gzip level 6 as the measured starting point for these fixtures. In host sizing, Zstandard level 3 increased the CLI payload from 203,957 to 217,454 bytes and reduced GUI v2 from 5,126,384 to 5,069,062 bytes, a 57,322-byte saving for the GUI. Zstandard decode time and memory on this Pi remain unmeasured. Sizing CSV (`344/spike344/shared-sizes.csv`)
- **Cache.** Retain the compressed download through verification and activation, then discard it when the installed generation has been validated. The cached archive accounted for 204,800 allocated bytes for CLI and 5,128,192 bytes for GUI. Including the incoming executable and temporary selector, allocation rose 614,400 bytes above the CLI v1 baseline and 15,843,328 bytes above the GUI v1 baseline. GUI staging took longer than receiving the archive. The stages combine several operations, so these results do not isolate decode, hashing or SD costs.
- **Rollback.** Budget for one prior installed generation and scratch headroom for the incoming executable, compressed archive and metadata. After archive eviction, two retained generations occupied 819,200 bytes for CLI and 21,430,272 bytes for GUI. Preserving the prior executable made rollback a selector change with no download. Package catalogs, dependencies and user data could change these budgets.

## Method and limits

- The pinned SSH wrapper reached the Pi over the host's carrier-up Ethernet interface. The guest reported the AArch64 Rust kernel, `eth0` and read-write ext4 on `/dev/mmcblk0p4` at `/data`. The test used one unique directory on that partition.
- Each trial seeded the real #339 v1 executable before timing. A static AArch64 helper received and cached the gzip level 6 v2 executable, counted and hashed the bytes, decoded and verified v2, synced the files and directories, and staged it beside v1. The helper checked that staging left v1 selected. It then selected v2 and restored v1 by atomic selector renames. Every selection read back and matched the full executable SHA-256. The CLI also ran and printed v1, v2, then v1. The GUI test verified the real Iced executables and their selections without opening a window or registering with the stock desktop.
- Guest elapsed time starts at receipt and ends after verifying the restored executable. Host wall time covers the full SSH session, including setup and teardown, baseline checks and archive deletion. Both exclude the seed transfer and final scratch cleanup. SSH counters include protocol overhead and exclude TCP retransmissions and packet headers. An in-flight host TCP snapshot on GUI trial 3 already showed 5,370,622 payload bytes sent, including 235,808 retransmitted bytes. That snapshot is a lower bound on TCP payload for that session. Complete Ethernet frame totals were unavailable. TCP snapshot (`344/spike344/evidence/gui-3-tcp-sample.txt`)
- Peak storage is the sum of ext4 inode allocation counters while the two versions, cache and both selector files coexist. It excludes filesystem-wide metadata, the journal and write amplification. The helper sat outside the measured trial trees.
- The physical `getrusage` probe failed and the guest exposed no `VmHWM` in `/proc/self/status`. The helper's allocator tracked peak live requested Rust heap as a proxy. This includes a reusable 64 KiB buffer and gzip state. It excludes stacks, allocator overhead, SSH, child processes and the kernel's buffers and caches.
- The historical comparison includes authentication, OS release staging and SD readback over a different delivery path. This executable-only spike has no production package signatures, dependencies or desktop catalog. It does not establish power-loss durability or system-wide memory and disk costs.

## Evidence

Runner and reproduction notes (`344/spike344/README.md`) · Fixture hashes (`344/spike344/evidence/fixture-sha256.txt`) · Physical mount and interface (`344/spike344/evidence/preflight.stdout`) · Host route (`344/spike344/evidence/host-route.txt`) · Run and exit status log (`344/spike344/evidence/run.log`) · Per-trial measurements (`344/spike344/evidence/results.csv`) · Cleanup verification (`344/spike344/evidence/cleanup-final.stdout`)

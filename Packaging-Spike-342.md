# Check app compatibility after a base OS slot rollback

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #342](https://github.com/OpenHATOS/hatos/issues/342)

Direct A/B slot compatibility and migration tests passed. Signed staging retries timed out before a trial was armed.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

[Issue #342](https://github.com/OpenHATOS/hatos/issues/342) was exercised at HATOS revision `8243a81`. Reproduction is in spike342/README.md (`342/spike342/README.md`).

## Runtime setup

The stock image builder made a disposable ab1 SD image. A and B mounted their physical ext4 roots read-only and reused one writable ext4 p4. The same HATOS build populated both roots, with compatibility level 1 in A and level 2 in B stored in each root's `/etc/hatos/spike342-base`. These levels model a base requirement without introducing a real OS ABI difference.

The harness used QEMU raspi3b direct kernel boots and supplied `hatos.root=LABEL=hatos-root-a` or `hatos.root=LABEL=hatos-root-b` to the Rust kernel. PID 1 mapped these to p2 and p3. Both B runs used explicit p3 boots, bypassing the selector and its trial watchdog. The runtime A returns used explicit p2 boots on the same card. A disposable service ran after the storage service and reported via serial. The initial exploratory SSH boot reached switched root but stalled before the SSH banner. A shell-based serial probe then timed out during service startup. The passing run used the standalone musl probe.

The probe installed the original #339 ARM64 musl CLI binaries and compared the p4 copies byte-for-byte with the source files. It used #340's activation idea by replacing a single p4 selector file via same-filesystem rename. The base compatibility check ran before the separate app data check. The test wrapped the real CLI executables with fixture-specific compatibility and data parsing; the CLIs themselves only report their version.

## Guest results

All five guest runs passed and powered off cleanly. They used the same `card.img`. The guest mount table reported `179:2 / / ro,noatime - ext4 /dev/mmcblk0p2 ro` on A and `179:3 / / ro,noatime - ext4 /dev/mmcblk0p3 ro` on B. Every boot reported `179:4 / /data rw,noatime - ext4 /dev/mmcblk0p4 rw`.

| Boot | Active on p4 | What the guest observed |
| --- | --- | --- |
| A · seed | v1 | Compared both installed binaries with their root copies. Ran v1 and read `v1\|note=keep-me`. |
| B · activate | v2 | Selected and ran v2. It read the original record. |
| A · fallback | v2 | Selected retained v1 and ran it against the original record. With v1 temporarily parked, reported `selected=none reason=base-incompatible` and launched no optional CLI. |
| B · migrate | v2 | Replaced the legacy record with `{"schema":2,"note":"keep-me"}`, read it back and ran v2. |
| A · after migration | v2 | Selected retained v1 for the base, reported `launch-blocked=data-schema selected=v1`, and launched no CLI. The JSON record survived with the note intact. |

The aggregate run log (`342/build/spike342/run.log`) records the exact boot commands, fixture SHA-256 values, mount rows and guest output. Each phase has its own serial log in the same directory. The host harness exited 0.

## Signed-selector baseline

The separate baseline log (`342-baseline.log`) is from `just smoke-ab-update-fixture` in `pkg-342-baseline` (`t110k`). That test uses `hatos-boot` and a signed staged update to exercise watchdog fallback. It built and signed the release and reported running and confirmed A. The SSH stream to `hatosctl update stage -` timed out after 600 seconds before a trial was armed. The compatibility results above come from the explicit boots on the other card.

## Data recovery implication

Keep a separate app-data recovery policy for destructive or incompatible format changes. A base/app version match can still leave an old program unable to open persistent data. An upgrade that needs older-slot recovery must keep the prior format readable, or establish an independently restorable data checkpoint and define how to handle writes made after it. The evidence covers a controlled migration and clean guest shutdowns. Power-loss durability, a general resolver, and production migration and backup support are outside the spike.


## Local-p4 signed-selector attempt

The signed-selector experiment used a sparse clone at `342/build/spike342-local-stage/card.img`; the baseline card and signed bundle were retained. The bundle SHA-256 was `33eb0fc9122597d1d82f5c55b5ec93d25c44fd862a7c4bd661bde2bca2cff905`. It was inserted offline into the clone's p4 at `/var/lib/hatos/updates/release.hrel` using `hatos-image extract` and `debugfs`, then written back with sparse `dd`. `debugfs dump` recovered the file with the same SHA-256.

The stock smoke `Guest` and `hatos-boot` flow booted the cloned card and serial confirmed `loaded slot a` with the expected A kernel size. Kernel output reached switched root; network and storage units exited successfully, and PID 1 started `hatos-sshd`. SSH never became reachable, so the bounded `Guest.wait_ssh` readiness loop could not obtain initial `update status`; `hatosctl update stage` and `trial` were therefore not run. The QEMU process was stopped after this transport stall. This is a transport/service-startup blocker, not a signed-stage or selector result. The cloned card, embedded bundle, debugfs logs, and serial evidence are under `342/build/spike342-local-stage/`.


### Bounded serial-probe retry

Following the SSH stall, a static ARM64 Rust probe and a `console=true`, `kind="simple"` service were added only to p2 on the local-stage clone. The selected `spike342-local-stage.target` ran that service after `storage.service`. The probe used the existing local p4 bundle path and atomically persisted an `attempted` marker before invoking the ordinary `hatosctl update stage /data/var/lib/hatos/updates/release.hrel`, preventing a stage loop after any reset. Each update command had a 240-second deadline.

The probe printed its phase and status to serial. `stage` reached its 240-second deadline; `status` then exited 0 and reported running A, confirmed A, generation 0, trial none, staged none, and last trial none. The probe skipped `trial` because staging did not succeed, then requested poweroff. Storage teardown was clean and the Rust kernel powered off; QEMU exited 0. No trial was armed, so this run did not observe the watchdog fallback. The signed bytes embedded in p4 still matched the source before this guest run; the static probe binary read back from p2 matched its build artifact. Serial and host-run output, timeout result, fixture source, p2 filesystem image, and clone are retained under `342/build/spike342-local-stage/`.

This bounded run therefore establishes that the no-SSH serial path starts and can invoke `hatosctl`, while processing/staging this 94,876,276-byte bundle did not finish within 240 seconds. It does not establish whether stage would subsequently pass its service-readiness gate or write slot B. No further retry was made.

# Packaging spike reports

The [Hat Rack RFC](Hat-Rack-RFC) specifies the proposed app packaging and activation workflow.

These experiments informed the proposed HATOS package system. [Package management research](Package-Management-Research) · [Packaging milestone](https://github.com/OpenHATOS/hatos/milestone/19) · [Tracking issue #338](https://github.com/OpenHATOS/hatos/issues/338)

| Issue | Report | Outcome |
| --- | --- | --- |
| [#339](https://github.com/OpenHATOS/hatos/issues/339) | [Run optional apps from the SD data partition](Packaging-Spike-339) | Linux SD-root and isolated Rust QEMU runs passed. Regular Rust SD-root launcher startup and the physical GUI run remain open. |
| [#340](https://github.com/OpenHATOS/hatos/issues/340) | [Switch and roll back app generations](Packaging-Spike-340) | CLI and Iced generation switching passed in Rust-kernel QEMU. Rollback restored the prior PID and frame and preserved user data. |
| [#341](https://github.com/OpenHATOS/hatos/issues/341) | [Test app activation through power loss and full disk](Packaging-Spike-341) | The VM cut matrix and full-disk recovery passed. Physical SD power interruption still requires a disposable card. |
| [#342](https://github.com/OpenHATOS/hatos/issues/342) | [Check app compatibility after a base OS slot rollback](Packaging-Spike-342) | Direct A/B slot compatibility and migration tests passed. Signed staging retries timed out before a trial was armed. |
| [#343](https://github.com/OpenHATOS/hatos/issues/343) | [Compare APK with a minimal HATOS package manifest](Packaging-Spike-343) | Both backends staged the shared fixtures. APK caught a path conflict at apply, while the manifest caught it during planning. |
| [#344](https://github.com/OpenHATOS/hatos/issues/344) | [Measure package update cost on the Pi 3 B](Packaging-Spike-344) | Six physical Pi runs passed. GUI update and rollback took 54.60–54.94 s of guest time with 26.56 MB peak measured allocation. |
| [#345](https://github.com/OpenHATOS/hatos/issues/345) | [Verify signed package catalogs online and offline](Packaging-Spike-345) | Host tests passed for signed catalog refresh, resume, rotation, expiry and disconnected install. HATOS guest integration and physical clock provisioning remain unverified. |

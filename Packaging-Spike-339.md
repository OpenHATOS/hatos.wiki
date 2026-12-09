# Run optional apps from the SD data partition

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #339](https://github.com/OpenHATOS/hatos/issues/339)

Linux SD-root and isolated Rust QEMU runs passed. Regular Rust SD-root launcher startup and the physical GUI run remain open.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

[OpenHATOS/hatos #339](https://github.com/OpenHATOS/hatos/issues/339) at HATOS revision `8243a81`. Linux is the pinned stable submodule at `c75c928bb4af01748aa107d9fb254e7ac79c49a9`.

## Fixture interface

From `the local spike checkout 339`, build with `spike339/build-fixtures.sh`. Outputs are `build/spike339/fixtures/v1/optional-cli`, `build/spike339/fixtures/v2/optional-cli`, and the corresponding `optional-gui` files. These are ARM64 musl binaries. The CLI takes no arguments and prints its version. The GUI is the repository's Iced Notes client with a version label, with fonts and icons embedded. It expects the compositor's ordinary Wayland launcher environment and emits its version, PID, role, and executable path on serial.

The disposable guest stores the fixtures in `/usr/local/libexec/optional-339`. The same files are visible under `/data/var/lib/hatos/usr-local/libexec/optional-339`. The launcher discovers `/usr/local/share/applications/optional-339.desktop` at startup. The stock launcher and compositor independently check a compiled allowlist, and the compositor selects `/bin/hatos-ui` for stock roles. A descriptor can appear in the launcher without authorizing its program.

The spike's session change adds a single known ID and directs that ID to the fixed persistent GUI executable path. It keeps the ordinary launcher request, compositor spawn, child PID admission, and Wayland focus path. The descriptor supplies the tile metadata. Its `Exec` field documents the experimental path. The prototype uses the compiled mapping to select the program. It does not implement a general installed-app catalog.

## Reproduction

Build the two fixture versions first, then run `spike339/build-session.sh` to generate the experimental launcher and compositor in `build/spike339/session`. Both scripts use an archived copy of the checked-out revision for source edits. The pinned Linux source is required for the Linux build. Use fresh disposable image paths because the harness installs both fixture versions and replaces the root filesystem's session binaries.

```sh
HATOS_SD_IMAGE="$PWD/build/spike339/rust.img" just sd-image-rust
HATOS_SD_IMAGE="$PWD/build/spike339/linux.img" just sd-image-linux
python3 spike339/run-qemu.py rust --port 29339 --ram-root
python3 spike339/run-qemu.py linux --port 29340
```

For the passing Rust isolation matrix, run `python3 spike339/rust-p4-isolated.py v1` and `python3 spike339/rust-p4-isolated.py v2` after preparing the matching spare-card images below. It boots a writable copy of the prepared image twice with a small test init and dispatches the same request as the regular launcher. The prepared image stays offline. The main harness installs through SSH, checks p4 device numbers and execute flags through guest mountinfo, checks file mode, size, and bind-mount inode identity in the guest, and executes the CLI through both p4 paths. After shutdown it extracts sparse p4 and verifies both executables and the descriptor byte-for-byte using SHA-256. It drives the launcher through QEMU USB keyboard input, records serial and framebuffer screenshots, checks the stock session, then checks the experimental GUI and persistence after shutdown and reboot. It requires QEMU, the standard HATOS cross-build prerequisites, debugfs from e2fsprogs, and Tesseract for framebuffer text checks. Run the commands from this checkout.

## Results

QEMU 11.1.3, `raspi3b`, with separate disposable images.

- Linux fallback stock SD root passed the CLI v1, p4 hash, launcher discovery, and stock launch restriction checks. QEMU reported read-only ext4 p2 for `/` and writable ext4 p4 for `/data` and `/usr/local`. After reboot, both CLI paths printed the expected v1 marker. The optional launcher tile appeared and could not start the fixture. The same keyboard path started the built-in Console.
- Stock Rust SD root switched to p2 and mounted storage, then PID 1 killed the compositor twice after `WAYLAND COMPOSITOR READY` and before `APP START: launcher`. The run timed out waiting for launcher focus. See `rust-sdroot-stock-timeout.serial.log`. The alternate Rust run boots the full base from initramfs, starts the standard HATOS graphical target, and uses the SD image's real ext4 p4 through the standard fstab and bind mounts. This run reached the launcher and displayed the optional tile.
- Large SSH readback was unreliable. Linux reported a hash mismatch for a streamed GUI file. Offline debugfs recovered all 10,705,016 original bytes and the expected SHA-256. Rust timed out downloading even the smaller CLI. The original traces are `linux-stock-ssh-download-failure.log` and `rust-ramroot-ssh-download-failure.log`. Offline p4 hashes matched for both v1 installs.

The Linux prototype passed both GUI versions through the regular virtual keyboard, launcher, compositor child admission and Wayland focus. The screenshot OCR confirmed the version labels. The guest reported p4-backed executable paths and matched host hashes after the v1 to v2 install and clean reboot. See `linux-verify.log`, `linux-prototype-v1-v1.ppm`, and `linux-prototype-v2-reboot-v2.ppm`.

Rust CLI v1 and v2 ran successfully through both the `/usr/local` bind and the direct p4 path. Each stored file matched its original hash. The stock Rust launcher on an initramfs base displayed the optional tile and retained the stock launch restriction. A keyboard-driven isolated v1 run started the GUI process from p4 and timed out before it received Wayland focus. The socket-driven isolated runs rendered both GUI versions and received Wayland focus, then repeated successfully after a clean kernel poweroff and boot of each image. The reboot screenshots show the expected versions and PIDs, and the offline p4 hashes match. The isolated probe substitutes a small test init for the normal system manager, uses stock storage mounting, and sends the same app ID to the experimental compositor's normal launch socket. It keeps the normal compositor child admission, Iced client, and Wayland surface and focus paths.

| Kernel and base | CLI v1 and v2 from p4 | Iced v1 and v2 from p4 | Persistent registration and executables |
| --- | --- | --- | --- |
| Linux fallback, normal read-only SD p2 | Pass | Pass through launcher keyboard input with the prototype | Pass after root rebuild and clean reboot |
| Rust, isolated initramfs base and real SD p4 | Pass | Pass through the compositor's normal launch socket | Pass after clean poweroff and repeat boot of each image |
| Rust, normal read-only SD p2 | Graphical run stopped before fixture checks | Compositor reached ready message but launcher startup stalled | p4 mounted, end-to-end run incomplete |

Primary evidence is `linux-verify.log`, `rust-v1-final.log`, and `rust-v2-final.log` in `build/spike339`. The Rust reboot screen and serial files share prefixes `rust-p4-v1-reboot-socket` and `rust-p4-v2-reboot-socket`. One first v2 boot log received overlapping output from two trials. Use the single-process v2 reboot capture for serial attribution. `rust-installed-v1.serial.log` records the spare-image SD-root QEMU trial, which also missed launcher focus within the harness's 120-second window. The mounting policy needed no execute-flag change in either passing configuration.

## Physical spare-card probe

Prepared `build/spike339/pi3-optional-v1.img` and `build/spike339/pi3-optional-v2.img` with the matching fixtures installed on p4. Both passed e2fsck, readback SHA-256 and image probe checks. The extended compositor readiness deadline is a test-image setting. See `spike339/PI-PROBE.md` and `build/spike339/pi-images.log`. The bench was left with the other workstream. Physical GUI results are pending an approved spare card and bench handoff.

# Test app activation through power loss and full disk

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #341](https://github.com/OpenHATOS/hatos/issues/341)

The VM cut matrix and full-disk recovery passed. Physical SD power interruption still requires a disposable card.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

[Issue #341](https://github.com/OpenHATOS/hatos/issues/341) builds on
[#340](https://github.com/OpenHATOS/hatos/issues/340). These runs cover
the QEMU portion of the issue with native HATOS Rust ext4. The physical SD
power-cut checklist remains open.

## Setup

- QEMU 11.1.3, `raspi3b`, with the HATOS AArch64 Rust Image and DTB from the
  #340 worktree at `61a183b250b5cf4d89fdd43f353c2f8102cd0c8d`. The #341
  worktree started at `8243a8159e48839366fdcf350987ca82308b3c29`.
- Each case starts with a fresh clone of a 32 MiB raw SD image. A 16 MiB
  ext4 filesystem with a 4 MiB internal journal occupies MBR partition 4.
  The formatter uses the repository's pinned HATOS features, 4 KiB blocks,
  and zero reserved blocks to make exhaustion predictable. The guest
  explicitly mounts `/dev/mmcblk0p4` read-write and verifies its mountinfo.
- The #339 CLI binaries are real static AArch64 executables. The #340
  generation layout is adapted to include an installed manifest and asset
  alongside each executable. A single read of `active` selects the manifest
  and launch path. The guest compares binary bytes against the fixture,
  executes the SD copy and verifies exact stdout and exit status, checks the
  asset, and checks that separate user data survived.

## Full disk and retry

The guest filled the filesystem until ENOSPC after 11,857,920 bytes, shrank
the filler by 32 KiB, then attempted to stage v2. The executable write
returned ENOSPC with a 28,672-byte partial file. The installed manifest and
runnable version still reported v1 and no pending pointer existed. The guest
called reboot, the emulated watchdog reset the machine, and the same QEMU
process booted the unchanged SD image. It verified v1 and the partial stage
before removing the filler and failed stage. The retry synchronized and
activated v2. A second guest-initiated watchdog reboot verified v2 again.
The final cleanly unmounted ext4 partition passed read-only `e2fsck -fn`.
See `341/build/spike341/full.serial.log` and `full-clean.fs.log`.

## Host kills and recovery

| Cut after | QEMU cache | Recovery | Recovered staging state |
| --- | --- | --- | --- |
| First 4 KiB of CLI staging, before stage sync | directsync | v1 | Partial stage absent |
| Pending pointer and parent synced, before rename | directsync | v1 | Complete v2 and pending pointer present |
| Rename returned, before explicit parent sync | directsync | v2 | Pending pointer absent |
| Parent sync returned after rename | directsync | v2 | Pending pointer absent |
| Rename returned with old pointer open, before explicit parent sync | directsync | v1 | Complete v2 and pending pointer present |
| Parent sync returned after rename with old pointer open | directsync | v2 | Pending pointer absent |
| Rename returned, before explicit parent sync | writeback | v2 | Pending pointer absent |
| Parent sync returned after rename | writeback | v2 | Pending pointer absent |
| Parent sync returned with old pointer open and checkpoint deferred | directsync | v2 | Pending pointer absent after replay |

Every cut parks PID 1 at a serial marker. The host sends SIGKILL and checks
exit status `-9`, then cold boots the unmodified raw SD image in a new
QEMU process. Each guest recovery validates the
installed manifest, executable and asset against the active generation,
then unmounts. A read-only host filesystem check follows.

All nine crash images had ext4's `needs_recovery` flag. With checkpoint
deferral enabled and the old pointer held open, the dirty snapshot held
v1 at the filesystem home blocks and a nonempty journal. The guest
mounted the unchanged SD image and recovered v2. This demonstrates the
activation being recovered from the committed journal.
See `post-sync-held-deferred-after-kill.fs.log` and the matching
`*-recover.serial.log` under `341/build/spike341/`.

## Sync and limits

The transaction synchronizes payload files, the staging directory, and its
parent after moving the staged tree into the final generation name. It then
writes and synchronizes `active.pending`, synchronizes its parent, atomically
renames it over `active`, and synchronizes the parent again. Any failed sync
stops the probe. The pending record is ignored as an activation source.

On the HATOS Rust kernel, file and directory fsync on ext4 synchronize the
volume. JBD2 orders payload data before metadata commit and ordinarily
checkpoints committed metadata. The default kernel can also commit the rename
internally when replacing an unheld final-link inode before reclaiming the
victim. The first post-rename v2 observation includes this internal commit.
Holding a descriptor on the old pointer avoids the inline orphan-reclamation sync.
That control recovered v1 before the explicit directory sync and v2 after
it. The kernel also commits aged transactions in the background and
performs a sync on guest reboot. The reboot trials and hard cuts exercise
different failure modes.

Directsync avoids the host page cache and requests synchronous backing writes.
Writeback leaves the host page cache available. Killing QEMU leaves the host
OS and backing device online in both modes. The SDHOST flush path waits for
command completion and card-ready status. These trials cannot measure how a
physical card handles removal of power during a transfer, volatile cache
loss, flash translation, or torn or reordered writes. Physical SD validation
and the Linux fallback remain separate evidence for the research decision gate.

## Reproduction

Use the probe README (`341/spike341/README.md`) and sources in `341/spike341/`.
The result logs, SD images, extracted partitions and artifact checksums are
under `341/build/spike341/`. `*-after-kill.ext4` preserves the pre-recovery
state. `*-clean.fs.log` records the host's read-only checks.

The standalone VM logs above predate the serial prompt extension. The
build inputs and checksums for the Pi image are under its scratch directory.

The affected wiki section is
[Installation, activation and recovery](https://github.com/OpenHATOS/hatos/wiki/Package-Management-Research#installation-activation-and-recovery).
The draft wiki update would record the VM activation and disk-full retry
observations, including the Rust rename path's internal sync and the
separate physical SD durability gate.

## Physical Pi 3 B follow-up

The self-contained scratch image has stock Raspberry Pi boot files in a
64 MiB FAT32 p1 and the existing 16 MiB journaled ext4 fixture in p4. The
image is 128 MiB. FAT32 includes an empty `DATA` directory so HATOS can
mount its legacy boot-safe data view without creating a directory during
a cut trial. The runner checks for a byte-identical FAT partition before
and after recovery. Its standalone `config.txt` selects the 64-bit
`kernel8.img`, external initramfs, and PL011 UART with `disable-bt`. The
guest starts in `spike341=serial`. After mounting and identifying p4 it waits
at `SPIKE341 READY serial:` for an operator to arm one case. The first boot
of a fresh image can use `inspect` to verify v1 and unmount cleanly. After
inspection, reboot before arming a cut. The probe requires a fresh v1 baseline before starting each cut.

### Prepare and verify the regular image

On a Linux build host, use Python 3.11 or newer, Rust with the
`aarch64-unknown-linux-musl` target and `aarch64-linux-gnu-gcc`, e2fsprogs
(`mke2fs`, `e2fsck`, `dumpe2fs`, `debugfs`), dosfstools (`mkfs.fat`,
`fsck.fat`), mtools (`mcopy`), `curl` for firmware retrieval, and
`qemu-system-aarch64` for rehearsal. Use the real #339 fixture executables,
the sibling #340 Rust Image and QEMU DTB as listed in the probe README.
There is no need for root or host mounts to build or rehearse the image.

From the #341 worktree, after preparing the #339 and #340 inputs:

```sh
mkdir -p build/spike341/pi-firmware/overlays
firmware_rev=676efed1194de38975889a34276091da1f5aadd3
for name in bootcode.bin start.elf fixup.dat bcm2710-rpi-3-b.dtb overlays/disable-bt.dtbo; do
  curl --fail --silent --show-error --location \
    "https://raw.githubusercontent.com/raspberrypi/firmware/${firmware_rev}/boot/${name}" \
    --output "build/spike341/pi-firmware/${name}" || exit 1
done
PYTHONDONTWRITEBYTECODE=1 python3 spike341/pi-image.py \
  --firmware build/spike341/pi-firmware --name pi-rehearsal --qemu
(cd build/spike341/pi-rehearsal && sha256sum -c image.sha256)
```

The firmware pin is [Raspberry Pi firmware 1.20250915](https://github.com/raspberrypi/firmware/releases/tag/1.20250915).
The generator checks each filesystem, reads every boot file back from the
assembled FAT partition, and writes whole-image and boot-file SHA-256
manifests. QEMU boots the kernel and initramfs extracted from that partition
using the HATOS QEMU DTB and the extracted command line. Raspberry Pi
VideoCore firmware loading, the physical UART path, and SD power cuts require
the authorized bench run.

The prepared handoff image is
pi3-spike341.img (`341/build/spike341/pi-handoff/pi3-spike341.img`). Its
SHA-256 is `52f53229dae3e891c5013ce8815286c8fc88053bd123d0f1b64934d12434d5c3`.
Its serial logs and extracted ext4 evidence are in
`341/build/spike341/pi-handoff/`. All six serial-selected cuts passed on
clones of that exact image. The staging and pre-rename cuts recovered v1.
The plain post-rename cut recovered v2. With the old pointer held open,
the pre-sync cut recovered v1 and the post-sync cut recovered v2. The
plain post-sync cut also recovered v2. Each clean extraction passed
`e2fsck -fn`, and the FAT boot partition stayed byte-for-byte identical.

The serial full-disk rehearsal on the handoff image also passed with
QEMU writeback, the cache mode used for this guest reboot case. Staging
hit ENOSPC with a 28,672-byte partial executable. The runner sent `full`
at each of the three serial prompts and verified both watchdog reboots,
v1 recovery, successful v2 retry, and clean ext4. An earlier directsync
run on the first Pi-layout image reached the 150-second host timeout
during the filler write. The six hard-cut rehearsals on the handoff
image all used directsync.

### Handoff after a spare card is confirmed

- Use an approved, disposable microSD card with at least 128 MiB usable
  capacity, a host card reader, and a raw image writer with access to the
  identified card. Verify the scratch image against `image.sha256` before
  writing, and reimage that same disposable card from the verified baseline
  before each cut. Keep the demo card out of the workflow. Capture the Pi
  revision, card make/model/capacity and firmware hash with the results.
- On the Pi 3 Model B, capture PL011 UART at 115200 baud, 8 data bits, no
  parity, one stop bit, and no flow control using a separately powered 3.3 V
  UART adapter. Pi pin 8 TX goes to adapter RX, pin 10 RX goes to adapter TX,
  and pin 6 is shared ground. The adapter's power pin stays disconnected.
  The serial host needs access to the adapter and a terminal/logger such as
  `picocom` with util-linux `script`. Set `SPIKE341_UART` to the adapter's
  verified stable by-id path before recording:

  ```sh
  export SPIKE341_UART
  script -q --flush -c 'picocom --baud 115200 --flow n --parity n --databits 8 --stopbits 1 "$SPIKE341_UART"' case.serial.log
  ```

- Wait for `SPIKE341 READY serial:`, enter exactly one case command, and cut
  Pi power on its matching `SPIKE341 CUT <case>` line. Record the time or
  latency from marker to power removal. Keep the UART logger powered across
  the cut. A manual cut is sufficient for a first pass. The userspace
  phase parks, but ext4 can commit aged transactions at around five seconds,
  so a slow cut may preserve a rename before the explicit directory sync.
- Restore power with the **same** SD contents. At the prompt, enter
  `inspect` and log `SPIKE341 VERIFIED` and `SPIKE341 PASS clean-unmount`.
  Preserve the log on any mount, verification, or unmount failure. If an
  on-disk investigation is needed, capture a read-only copy of the
  disposable card to a regular image before any repair. The ext4 partition
  begins at sector 133120 and is 32768 sectors long at 512 bytes per sector.
  The following commands work on an existing regular-file capture. Retain
  that capture for comparison.

  ```sh
  dd if=case-card-readback.img of=case-p4.ext4 bs=512 skip=133120 count=32768
  dumpe2fs -h case-p4.ext4
  e2fsck -fn case-p4.ext4
  ```

- For a separate full-disk pass on a fresh image, enter `full`. After each
  guest-initiated watchdog reboot, enter `full` again at the prompt. The
  expected sequence is v1 with staging ENOSPC, v1 after reboot and v2 after
  reclaim and retry, then v2 after the second reboot. Capture all three
  prompts and the final clean-unmount marker.

| UART command | Cut phase | Acceptable recovery |
| --- | --- | --- |
| `staging` | First 4 KiB of v2 written | Complete v1 |
| `pre-rename` | Pending pointer and directory synced, before replacement | Complete v1 |
| `post-rename` | Replacement returned, before explicit directory sync | Complete v1 or v2 |
| `post-sync` | Explicit parent-directory sync returned | Complete v2 |
| `post-rename-held` | Old pointer kept open, replacement returned before explicit directory sync | Complete v1 or v2, recording cut latency |
| `post-sync-held` | Old pointer kept open, explicit parent-directory sync returned | Complete v2 |

A valid recovery has one selected generation, matching manifest, executable
bytes and output, asset contents, and intact separate user data. A mixed
generation, missing active pointer, unexpected old state after a successful
post-rename sync, or failed ext4 recovery is a failure. Physical media
availability and authorization remain the handoff dependencies.

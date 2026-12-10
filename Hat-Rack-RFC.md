# Hat Rack RFC

- **Status** — Implemented for x86-64 QEMU; physical qualification open
- **Command** — `rack`
- **Target** — First-party HATOS apps on x86-64 musl
- **Tracking** — [Packaging milestone](https://github.com/OpenHATOS/hatos/milestone/19) · [Implementation tracker #359](https://github.com/OpenHATOS/hatos/issues/359) · [Packaging spike reports](Packaging-Spike-Reports)

## Summary

Hat Rack is the HATOS package manager for optional CLI and Wayland apps. It installs verified packages into generations on persistent ext4 storage. An administrator can activate a complete generation and restore a previous one. HATOS continues to deliver the kernel, base userspace, and privileged system services through its signed A/B updater. [Pi 3 B system updates](Pi-3-B-System-Updates)

The first release uses a signed, offline catalog, statically linked executables, and private assets. Its package format has declarative launch metadata. Shared runtime dependencies, install hooks, third-party publishing, and network catalogs are deferred. The first implementation should demonstrate a full lifecycle with the versioned CLI and Iced fixtures from the packaging spikes.

## Tested implementation

The x86-64 implementation accepts signed offline catalogs and installs optional
CLI and Wayland apps on persistent ext4. The format and command reference
documents trust provisioning, package production, and the current CLI.
[Hat Rack format and commands](https://github.com/OpenHATOS/hatos/blob/main/docs/hat-rack-format.md)

The native x86 QEMU smoke exercised reboot recovery, low-space refusal and retry,
and app selection across base API levels. The stock launcher rendered the
GitHub-built RustyWX package in an offline native guest with the 20 GiB memory
profile. The GitHub-built Tuido package started its service and recovered a
saved todo after reboot. [Implementation PR](https://github.com/OpenHATOS/hatos/pull/373)

## User interface

| Command | Proposed behavior |
| --- | --- |
| `rack search <query>` | Search the imported catalog without contacting a network. |
| `rack info <id>` | Show the selected version, available versions, compatibility, and publisher. |
| `rack list` | Show installed apps from the effective generation. Identify fallback or disabled apps when relevant. |
| `rack import <bundle>` | Verify and make a signed local catalog and its packages available. Import leaves app selection unchanged. |
| `rack install <id>[@<version>]` | Add an app to the requested set and build a new generation. |
| `rack upgrade [<id>]` | Without an ID, update the installed apps to the highest compatible versions in the selected catalog. With an ID, update only that app and commit a complete new generation. |
| `rack remove <id>` | Remove the app from the next generation. Preserve its user data. |
| `rack history` | Show retained generations, their base compatibility, and the effective generation. |
| `rack rollback [<generation>]` | Activate an eligible retained generation. Without an argument, choose the previous eligible generation. Show the whole app-set change before applying. |
| `rack verify` | Check installed payloads and launcher registrations against the effective generation manifest. |
| `rack gc` | Reclaim unreferenced objects after showing the proposed reclamation. |

For each mutation, `--plan` emits the proposed changes without writing state. `--json` exposes an explicit output schema version for automation. A plan identifies the active generation, catalog digest, artifacts, compatibility result, download bytes, and estimated additional disk use. Apply verifies that the plan inputs still match under the writer lock. Stale plans require replanning. An unchanged app set is a successful no-op. Errors distinguish invalid input, trust failure, incompatibility, insufficient capacity, stale plans, and I/O failure. Exact output fields and exit codes must be documented before the first release.

## Package and catalog format

The proposed v1 package is a gzip-compressed tar archive containing a UTF-8 JSON manifest and a `payload/` tree. App IDs are stable lowercase ASCII identifiers with digits and hyphens allowed after the first letter. Versions use SemVer with an integer packaging revision for rebuilds of the same version. Catalog precedence uses SemVer precedence, then packaging revision. A catalog must reject ambiguous precedence and any attempt to publish different bytes under the same app ID, version, revision, and target.

| Manifest field | Required content |
| --- | --- |
| `schema_version`, `id`, `version`, `revision` | Format and immutable release identity. |
| `target`, `base_api` | Target triple and inclusive minimum and maximum HATOS app API levels. The running base publishes its own app API level. |
| `files` | Payload-relative paths, sizes, SHA-256 digests, and allowed modes for regular files. Directories are implicit. |
| `entry_points` | CLI command names and optional Wayland launcher entries, each bound to a declared executable inside the payload. |
| `licenses`, `source_revision` | SPDX license expressions and source provenance. |

Limit v1 archives to regular files and directories. The installer rejects duplicate entries, path traversal, links, special nodes, unexpected files, reserved bits, and paths or executable names that collide in the assembled generation. Extract only into a private staging directory. Apply archive and decoded-size bounds before making the result visible. Packages cannot write anywhere outside their own payload tree. Build tooling must normalize archive metadata and ordering and record input versions so identical inputs produce identical payloads.

A signed local catalog binds each release to the complete archive's digest and byte length. Its envelope also authenticates the repository ID, monotonically increasing catalog revision, and expiry. Use a maintained verification implementation and an initial trust anchor provisioned separately from a bundle. A signature authenticates exact catalog bytes. Retain the highest accepted revision per repository across imports and app rollbacks. Expiry and freshness apply to catalog imports and new installs. Already accepted generations may run or be restored offline according to local recovery policy. Document the signed encoding, clock prerequisite, and key rotation procedure before distributing the first signed catalog.

The v1 resolver selects exact catalog records for explicitly requested apps. It handles compatibility, version selection, and conflicts. Every selected version is pinned in the generation by archive digest. Evaluate a maintained TUF client before enabling HTTPS refresh, including expiry with an unset clock, key rotation, interrupted downloads, and offline import. [Signed catalog spike](Packaging-Spike-345)

## Storage and launch

Use a manager-owned directory on executable persistent ext4, proposed as `/var/lib/hatos/rack`, which resides on the data partition on SD-root HATOS. Allow one writer. The active record selects a generation manifest, which contains the requested app set, exact package digests, and the CLI and GUI launch maps. Store payloads in immutable directories identified by digest. Generations reference those payloads and may share unchanged files by reference. Installed-state enumeration derives from the generation manifest.

A CLI dispatcher resolves a command against one effective generation and starts its mapped executable. The compositor and session read declarative app registration from that same generation. The compositor admits a graphical client through its existing supervised launch mechanism. It resolves the app ID to a validated executable and tracks the launched instance against that generation. This replaces the prototype's hard-coded fixture mapping. PID 1 continues to manage system services through existing units. App configuration and mutable user data live in persistent per-app directories outside the package store. [SD app execution spike](Packaging-Spike-339) · [Generation activation spike](Packaging-Spike-340)

A launch must pin its chosen generation before reading or executing payload files. Keep the pin for the session or process lifetime, including any descendants that can still open the payload. Until dependable pin tracking exists, defer reclamation for any generation that might still be in use. An update leaves existing app processes on their current payload. Later launches resolve the new effective generation.

## Transaction and recovery

1. Resolve and preflight against one verified catalog. Validate names, base compatibility, ownership, and capacity, budgeting for the incoming archive, its decoded payload, metadata, and the retained rollback generation.
2. Under the writer lock, recheck the plan and stage only missing payloads on the same filesystem as the eventual store. Verify hashes, lengths, paths, and launcher records. Sync payload files and directories and write the new generation manifest. Sync the store and generation parent directories before publishing references to them.
3. Write and sync a pending active record. Atomically rename it over the active record on the same filesystem, then sync the containing directory. Acknowledge success only after the final sync succeeds. An I/O error after rename has an uncertain commit outcome. Re-read and validate the active record before retrying or deleting anything.
4. On startup, validate the active record and referenced generation before serving launches. Ignore incomplete staging and pending records. Recover an eligible retained generation if the active one cannot be used. If none is eligible, expose an empty optional-app set and keep the base usable. Surface the reason in `rack list` and `rack history`. Automatic fallback does not rewrite the operator's requested generation.
5. Keep at least the current generation and one prior usable generation, plus anything pinned by a launcher or process. Reclaim archives and staged objects only when they are unreferenced and no transaction needs them. If capacity is insufficient, fail planning and show the required space. Keep the rollback copy.

Base compatibility and app data compatibility are separate checks. After an OS slot rollback, the effective generation must be compatible with the running base. An earlier app binary may still be incompatible with data written by a later version. Apps shipping through v1 must preserve backward-readable data across supported rollbacks or block the older launch and provide a separate recovery procedure. No automatic data migration or restoration is performed by `rack rollback`. [Ext4 recovery spike](Packaging-Spike-341) · [Base-slot rollback spike](Packaging-Spike-342)

## Implementation gates

1. **Host tooling.** Specify the byte-level signed format and package limits. Build reproducible artifacts for both CLI and Iced versions. Exercise import, planning, version selection, signature and digest checks, conflicts, and low-space refusal.
2. **Guest app lifecycle.** Install, upgrade, remove, and roll back both fixtures through normal `rack` entry points. Verify CLI dispatch, launcher registration, active process lifetime, user data preservation, exact hashes, and base-slot fallback in QEMU with both kernels.
3. **Physical release gate.** On disposable x86-64 storage, launch a CLI app and a Wayland app through the normal Rust persistent-root path, then repeat after reboot. Exercise power cuts during staging and activation, check coherent recovery and ENOSPC retry, and measure throughput, allocation and memory. Exercise a signed base OS trial and rollback with shared app storage once the x86-64 update path is available. [Physical qualification #369](https://github.com/OpenHATOS/hatos/issues/369) · [Signed x86-64 base updates #372](https://github.com/OpenHATOS/hatos/issues/372)
4. **Distribution follow-up.** Once the local workflow is proven, add a signed network catalog with a maintained client, repository-specific trust, rotation, freshness, bounded resumable downloads, and verified offline bundles.

## Why this scope

APK supplied working dependency and publishing tools and used less host memory than the Python fixture. Its dry run missed a file collision that apply rejected. The proposed native format is small enough for a curated first-party catalog, and HATOS needs to own activation and session integration with either backend. Revisit APK if third-party packaging or shared dependencies become requirements. [APK comparison](Packaging-Spike-343)

The QEMU spikes demonstrated generation switching, process retention, and ext4 recovery, but isolated Rust success does not establish the normal Rust SD-root GUI path or actual power-loss durability. On the Pi, the Iced payload trial peaked at 26.56 MB of allocation with the gzip cache and both installed versions; it measured staging and selection without launching the GUI. The direct A/B runtime compatibility checks passed, while the signed staging retry timed out before a trial was armed. Those results describe the original Pi feasibility work. The x86-64 implementation and its physical gate are tracked above. [Spikes and evidence](Packaging-Spike-Reports)

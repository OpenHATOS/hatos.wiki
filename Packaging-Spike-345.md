# Verify signed package catalogs online and offline

[All packaging spike reports](https://github.com/OpenHATOS/hatos/wiki/Packaging-Spike-Reports) · [Issue #345](https://github.com/OpenHATOS/hatos/issues/345)

Host tests passed for signed catalog refresh, resume, rotation, expiry and disconnected install. HATOS guest integration and physical clock provisioning remain unverified.

The report records the commands and evidence from the local spike checkout. Paths to fixture sources, logs and images are references to those local artifacts.

One TUF verification model worked over loopback HTTP and disconnected local
media. The same python-tuf client validated the root chain, timestamp,
snapshot, targets catalog, and payload evidence through both transports.
Offline installation additionally required an independently provisioned
root and a credible UTC clock within the metadata validity window.

This was host-side fixture verification at HATOS revision
`8243a8159e48839366fdcf350987ca82308b3c29` on x86-64 Linux with
python-tuf 7.0.1. The fixture app was a statically linked musl CLI built in two
versions. The bundle used a local directory as removable media. No physical Pi
or HATOS guest was exercised. [Issue #345](https://github.com/OpenHATOS/hatos/issues/345) ·
[Parent #338](https://github.com/OpenHATOS/hatos/issues/338) ·
[Package Management Research](https://github.com/OpenHATOS/hatos/wiki/Package-Management-Research)

| Scenario | Observed result |
| --- | --- |
| Catalog verification and interrupted transfer | The provisioned v1 root authenticated the v1 metadata chain over loopback HTTP. The server closed a 150,760-byte response after 4,096 bytes. cURL returned 18 and left a partial file. The retry sent `Range: bytes=4096-` and received HTTP 206 with the remaining 146,664 bytes. The client promoted the file only after TUF verified the complete signed length and SHA-256. |
| Standard rotation | The online client started its next refresh with persisted root v1. It accepted root v2 signed by both the old and new root keys and verified the v2 targets catalog with the new targets key. The offline bundle carried the same versioned root history and current signed metadata. |
| Unset and expired time | The fixture clock gate rejected the Unix epoch before refresh. With that gate disabled, the control accepted the metadata at the epoch, demonstrating that the expiry check depends on the supplied time. At the signed timestamp expiry boundary, 2026-12-16 00:00 UTC, python-tuf rejected the catalog. A retry at the fixture's known-good time, 2026-12-10 00:00 UTC, succeeded. |
| Disconnected installation | The network namespace exposed only loopback, administratively down, with empty IPv4 and IPv6 route tables. The client with an empty trust store failed even though the bundle carried root metadata. With the independent v1 anchor and known-good injected time, the verifier authenticated the v2 catalog and staged the 150,760-byte payload, installed it into a scratch tree, and ran it. It printed `fixture app v2`. |

## Provisioning and limits

- Provision a repository-specific trusted root through the OS image or an
  authenticated operator process. A bundle for clients on an older trusted
  root needs every intermediate root through the current version. Preserve
  the client's trusted metadata state across refreshes.
- Verify that the Pi has a credible current UTC time before catalog refresh,
  then apply the same signed expiration checks online and offline. Provision
  time before disconnecting if it can be kept across the install, or supply it
  through a trusted local time source or operator procedure at install time.
  The fixture's independently set time floor only detects grossly old time.
  HATOS documents that its SD staging flow seeds the Pi clock at staging time.
  That seed can be stale on later boots. The source of current offline Pi time
  still needs guest and hardware validation. [HATOS telemetry clock notes](https://github.com/OpenHATOS/hatos/blob/8243a81/docs/telemetry.md)
- Include the metadata chain and every artifact needed for offline
  installation. Refresh an expired bundle using the normal publication
  process. In this fixture the timestamp was the shortest-lived role and
  determined the usable window.
- Resume was handled by cURL outside python-tuf and exercised against one
  stable publication. The fixture covered a single executable with no package
  resolver, no HATOS activation, and no SD durability or guest footprint
  measurement. The Wiki's “Proposed package and repository contract” and
  “First implementation and decision gates” are the relevant sections for
  recording these host results if incorporated into the packaging research.

## Reproduce and inspect

From the issue checkout, use the prerequisites and commands in the
fixture README (`345/spike345/README.md`). It pins the Python dependencies and
generates fresh disposable signing keys each run. Read the
HTTP and rotation log (`345/spike345/evidence/online.log`),
offline and clock log (`345/spike345/evidence/offline.log`),
installed ELF and hashes (`345/spike345/evidence/installed.log`), and
tool versions (`345/spike345/evidence/environment.log`).

# Raspberry Pi 3 B system updates

HATOS installs signed OS updates into an inactive system slot. The Pi boots a
candidate once under a watchdog. If an operator confirms it after the required
services are ready, that slot becomes the default. The shared data partition
stays mounted across updates.

## Provision a demo card

Build and flash an `ab1` SD card with the Pi 3 B firmware and the demo
publisher's Ed25519 public key. Follow the repository's flashing and data
restore procedure. Set up persistent SSH credentials, connect wired Ethernet,
and set the Pi's UTC clock before using HTTPS. [Card provisioning and data restore](https://github.com/OpenHATOS/hatos/blob/main/docs/storage.md#the-ab-ab1-layout)

## Update and recover

Run these commands on the Pi in order. Reconnect after `trial` and confirm
within the watchdog window. Check the slot after each reboot.

```sh
hatosctl update status
hatosctl update check
hatosctl update fetch
hatosctl update trial
hatosctl update confirm
hatosctl update status
```

The confirmation window defaults to 120 seconds after kernel watchdog handoff.
Fetch time depends on the wired connection and SD card. The generation 5 bench
fetch, including verification and readback, took about 15 minutes.
[Public demo channel](https://updates.openhatos.org/channels/demo/rpi3b/ab1.json)

If a trial hangs, the watchdog returns the Pi to the previous confirmed slot.
Use `hatosctl update rollback` to roll back explicitly. The generation floor
stays in place after rollback. The boot selector, Pi firmware, device tree and
FAT partition are installed during provisioning. Use serial recovery for boot
files. [Full update guide](https://github.com/OpenHATOS/hatos/blob/main/docs/system-updates.md) ·
[Serial recovery](https://github.com/OpenHATOS/hatos/blob/main/docs/uboot-network.md)

## Managed signing keys

Provision the offline root's public key for a managed deployment. Install a
root-signed policy over an authenticated connection with
`hatosctl update trust trust.json`. Higher policy epochs rotate or revoke the
release signing key. Keep the offline root and the delegated private signing
key off the R2 publisher. [Signing key procedures](https://github.com/OpenHATOS/hatos/blob/main/docs/system-updates.md#manage-release-signing-keys)

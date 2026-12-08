#!/usr/bin/env python3
"""Exercise HATOS root selection and persistence on disposable VM disks."""
import argparse
import os
import re
from pathlib import Path
import socket
import subprocess
import tempfile
import time


OUT = Path("build/x86-efi-storage").resolve()
OVMF = Path(os.getenv("OVMF_DIR", "/usr/share/edk2/ovmf"))
ESP_OFFSET = 2048 * 512


def run(*args, **kwargs):
    return subprocess.run(args, check=True, **kwargs)


def esp_disk(run_dir, baseline):
    disk = run_dir / "efi.raw"
    partition = run_dir / "esp.fat"
    with disk.open("wb") as fd:
        fd.truncate(128 << 20)
    with partition.open("wb") as fd:
        fd.truncate(126 << 20)
    run("sfdisk", disk, input=b"label: gpt\nstart=2048,size=258048,type=U\n",
        stdout=subprocess.DEVNULL)
    run("mkfs.fat", "-F", "32", partition, stdout=subprocess.DEVNULL)
    run("mmd", "-i", partition, "::/EFI", "::/EFI/BOOT")
    kernel = OUT / ("baseline.bzImage" if baseline else "linux/arch/x86/boot/bzImage")
    run("mcopy", "-i", partition, kernel,
        "::/EFI/BOOT/BOOTX64.EFI")
    run("dd", f"if={partition}", f"of={disk}", "bs=1M", "seek=1",
        "conv=notrunc,sparse", "status=none")
    return disk


def vm_boot(mode, storage, baseline=False):
    path = Path(tempfile.mkdtemp(prefix=f"{mode}-", dir=OUT))
    disk = esp_disk(path, baseline)
    variables = path / "vars.fd"
    variables.write_bytes((OVMF / "OVMF_VARS.fd").read_bytes())
    serial = path / "serial.sock"
    accel = os.getenv("HATOS_QEMU_ACCEL", "kvm")
    cpu = "host" if accel == "kvm" else "max"
    args = [
        "qemu-system-x86_64", "-machine", f"q35,accel={accel}", "-cpu", cpu,
        "-smp", "1", "-m", "1536", "-display", "none", "-nic", "none",
        "-monitor", "none", "-no-reboot",
        "-serial", f"unix:{serial},server=on,wait=on",
        "-drive", f"if=pflash,format=raw,readonly=on,file={OVMF / 'OVMF_CODE.fd'}",
        "-drive", f"if=pflash,format=raw,file={variables}",
        "-drive", f"if=none,id=efi,format=raw,file={disk}",
        "-device", "ide-hd,drive=efi,bootindex=0",
    ]
    if mode != "missing":
        args += ["-drive", f"if=none,id=storage,format=raw,file={storage}"]
        args += ["-device", f"{'virtio-blk-pci' if mode == 'virtio' else 'ide-hd,bus=ide.1'},drive=storage"]
    print(f"{mode}: {path}", flush=True)
    with (path / "qemu.log").open("wb") as errors, (path / "serial.log").open("wb") as log:
        with subprocess.Popen(args, stdout=errors, stderr=errors) as vm:
            try:
                with socket.socket(socket.AF_UNIX) as sock:
                    for _ in range(50):
                        try:
                            sock.connect(str(serial))
                            break
                        except (FileNotFoundError, ConnectionRefusedError):
                            time.sleep(0.1)
                    else:
                        raise RuntimeError(f"serial socket unavailable: {serial}")
                    sock.settimeout(1)
                    data = bytearray()

                    def expect(marker, deadline_seconds=30):
                        deadline = time.monotonic() + deadline_seconds
                        while marker not in data and time.monotonic() < deadline:
                            try:
                                chunk = sock.recv(65536)
                            except TimeoutError:
                                continue
                            if not chunk:
                                break
                            log.write(chunk)
                            log.flush()
                            data.extend(chunk)
                        if marker not in data:
                            raise RuntimeError(f"{marker!r} missing from {path}/serial.log")

                    if baseline or mode == "missing":
                        expect(b"HATOS system manager PID 1 target=console.target")
                        expect(b"hatos>")
                        expect(b"starting recovery")
                        if baseline:
                            expect(b"expected a static little-endian AArch64 ELF64 executable")
                        sock.sendall(b"echo x86-recovery-responded\n")
                        expect(b"\r\nx86-recovery-responded\r\n")
                    else:
                        expect(b"HATOS PID 1 running from switched root")
                        expect(b"HATOS system manager PID 1 target=storage-probe.target")
                        expect(b"hatos>")
                        sock.sendall(b"/bin/storage-proof\n")
                        marker = b"marker survived" if mode == "virtio" else b"marker written"
                        expect(marker)
                        expected_root = rb"/dev/vda1 " if mode == "virtio" else rb"/dev/sd[a-z]1 "
                        if not re.search(expected_root, data):
                            raise RuntimeError(f"expected {expected_root!r} in mount proof")
                    sock.sendall(b"/bin/hatosctl poweroff\n")
                    expect(b"Power down")
                    if vm.wait(timeout=10) != 0:
                        raise RuntimeError("VM exited unsuccessfully")
            finally:
                if vm.poll() is None:
                    vm.terminate()
                    vm.wait(timeout=10)


parser = argparse.ArgumentParser()
parser.add_argument("--baseline", action="store_true")
opts = parser.parse_args()
if opts.baseline:
    vm_boot("sata", OUT / "baseline.raw", baseline=True)
else:
    for mode in ["sata", "virtio", "missing"]:
        vm_boot(mode, OUT / "storage.raw")

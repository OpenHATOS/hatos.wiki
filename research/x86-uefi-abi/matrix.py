#!/usr/bin/env python3
"""Compare first syscall entry with successful fixture execution on pinned Linux."""
import os
from pathlib import Path
import subprocess
import sys
import time

OUT = Path("build/x86-uefi-abi").resolve()
LINUX = Path(os.getenv("HATOS_X86_LINUX_IMAGE", "build/x86-efi/linux/arch/x86/boot/bzImage")).resolve()
CASES = {"elf": 1, "tls": 158, "clock": 228, "signal": 14, "process": 39, "musl": 158}


def expect(log, marker, vm):
    deadline = time.monotonic() + 30
    try:
        while time.monotonic() < deadline:
            if log.exists() and marker in log.read_text(errors="replace"):
                return
            if vm.poll() is not None:
                break
            time.sleep(0.1)
        raise RuntimeError(f"{marker!r} missing from {log}: {log.read_text(errors='replace')[-2000:]}")
    finally:
        if vm.poll() is None:
            vm.terminate()
        vm.wait(timeout=5)


for case, syscall in CASES.items():
    if len(sys.argv) > 1 and case not in sys.argv[1:]:
        continue
    elf = OUT / f"{case}.elf"
    manifest = OUT / f"{case}.list"
    cpio = OUT / f"{case}.cpio"
    manifest.write_text(f"file /abi-fixture {elf} 755 0 0\n")
    subprocess.run(["python3", "scripts/pack-initramfs.py", manifest, cpio], check=True)
    linux_log = OUT / f"{case}-linux.log"
    linux_pass = "HATOS ABI musl fixture: PASS" if case == "musl" else "HATOS ABI fixture: PASS"
    linux = subprocess.Popen([
        "qemu-system-x86_64", "-machine", "q35,accel=kvm", "-cpu", "host",
        "-smp", "1", "-m", "1536", "-display", "none", "-nic", "none",
        "-monitor", "none", "-no-reboot", "-serial", f"file:{linux_log}",
        "-kernel", LINUX, "-initrd", cpio, "-append", "rdinit=/abi-fixture",
    ], stderr=subprocess.DEVNULL)
    expect(linux_log, linux_pass, linux)

    env = os.environ | {"HATOS_X86_ABI_EFI": str(OUT / f"{case}.efi")}
    with subprocess.Popen(["bash", OUT / "run.sh"], env=env, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, text=True) as rust:
        run = Path(rust.stdout.readline().strip())
        rust_log = run / "serial.log"
        try:
            expect(rust_log, f"first syscall={syscall:016x}", rust)
        finally:
            if rust_log.is_file():
                (OUT / f"{case}-rust.log").write_text(rust_log.read_text(errors="replace"))
    print(f"{case}: Linux PASS, Rust reached syscall {syscall}", flush=True)

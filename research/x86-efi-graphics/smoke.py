#!/usr/bin/env python3
"""Run the EFI scanout adapter at two OVMF resolutions."""
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import sys
import tempfile
import time

OUT = Path("build/x86-efi-graphics").resolve()
OVMF = Path(os.getenv("OVMF_DIR", "/usr/share/edk2/ovmf"))


def run(*argv, **kwargs):
    return subprocess.run(argv, check=True, stdout=subprocess.DEVNULL, **kwargs)


def verify(mode):
    root = Path(tempfile.mkdtemp(prefix=f"{mode}-", dir=OUT))
    disk, esp = root / "boot.raw", root / "esp.fat"
    with disk.open("wb") as handle:
        handle.truncate(128 << 20)
    with esp.open("wb") as handle:
        handle.truncate(126 << 20)
    run("sfdisk", disk, input=b"label: gpt\nstart=2048,size=258048,type=U\n")
    run("mkfs.fat", "-F", "32", esp)
    run("mmd", "-i", esp, "::/EFI", "::/EFI/BOOT")
    run("mcopy", "-i", esp, OUT / f"{mode}.efi", "::/EFI/BOOT/BOOTX64.EFI")
    run("dd", f"if={esp}", f"of={disk}", "bs=1M", "seek=1", "conv=notrunc,sparse", "status=none")
    variables = root / "vars.fd"
    shutil.copyfile(OVMF / "OVMF_VARS.fd", variables)
    serial = root / "serial.log"
    qmp = root / "qmp.sock"
    accel = os.getenv("HATOS_QEMU_ACCEL", "tcg")
    cpu = "host" if accel == "kvm" else "max"
    argv = [
        "qemu-system-x86_64", "-machine", f"q35,accel={accel}", "-cpu", cpu,
        "-smp", "2", "-m", "1536", "-display", "none", "-nic", "none",
        "-vga", "std", "-monitor", "none", "-no-reboot",
        "-serial", f"file:{serial}", "-qmp", f"unix:{qmp},server=on,wait=off",
        "-drive", f"if=pflash,format=raw,readonly=on,file={OVMF / 'OVMF_CODE.fd'}",
        "-drive", f"if=pflash,format=raw,file={variables}",
        "-drive", f"if=none,id=efi,format=raw,file={disk}",
        "-device", "ide-hd,drive=efi,bootindex=0",
        "-device", "qemu-xhci", "-device", "usb-kbd", "-device", "usb-tablet",
    ]
    print(f"{mode}: {root}", flush=True)

    with (root / "qemu.log").open("w") as output, subprocess.Popen(argv, stdout=output, stderr=output) as vm:
        try:
            def expect(*markers):
                deadline = time.monotonic() + 60
                while vm.poll() is None and time.monotonic() < deadline:
                    if serial.exists() and all(
                        part in (log := serial.read_text(errors="replace")) for part in markers
                    ):
                        return log
                    time.sleep(0.2)
                raise RuntimeError(f"missing {markers!r} in {serial}")

            log = expect(f"UEFI FRAMEBUFFER: {mode} XRGB8888", "APP FOCUS: launcher",
                         "INPUT DEVICE READY: QEMU QEMU USB Tablet",
                         "INPUT DEVICE READY: QEMU QEMU USB Keyboard")
            info = next(line for line in log.splitlines() if "UEFI FRAMEBUFFER:" in line)
            print(info, flush=True)
            with socket.socket(socket.AF_UNIX) as sock:
                sock.settimeout(5)
                sock.connect(str(qmp))
                with sock.makefile("rwb") as wire:
                    json.loads(wire.readline())

                    def command(name, **arguments):
                        wire.write(json.dumps({"execute": name, "arguments": arguments}).encode() + b"\n")
                        wire.flush()
                        while True:
                            message = json.loads(wire.readline())
                            if "error" in message:
                                raise RuntimeError(message)
                            if "return" in message:
                                return message["return"]

                    def capture(name):
                        shot = root / f"{name}.ppm"
                        command("screendump", filename=str(shot))
                        magic, dimensions, levels, pixels = shot.read_bytes().split(b"\n", 3)
                        assert magic == b"P6" and levels == b"255"
                        assert dimensions.decode() == mode.replace("x", " ")
                        assert len(pixels) == 3 * int(mode.split("x")[0]) * int(mode.split("x")[1])
                        return pixels

                    command("qmp_capabilities")
                    time.sleep(0.5)
                    launcher = capture("launcher")
                    def click(x, y):
                        command("input-send-event", events=[
                            {"type": "abs", "data": {"axis": "x", "value": round(x / 1023 * 32767)}},
                            {"type": "abs", "data": {"axis": "y", "value": round(y / 767 * 32767)}},
                        ])
                        time.sleep(0.2)
                        for down in [True, False]:
                            command("input-send-event", events=[
                                {"type": "btn", "data": {"button": "left", "down": down}},
                            ])
                            time.sleep(0.1)

                    click(200, 440)
                    expect("APP FOCUS: notes")
                    click(310, 260)
                    time.sleep(0.6)
                    initial_notes = capture("notes-empty")
                    for key in "hatosvm":
                        command("human-monitor-command", **{"command-line": f"sendkey {key} 60"})
                        time.sleep(0.25)
                    width, height = map(int, mode.split("x"))

                    def text_region(pixels):
                        left, right = 65 * width // 1024, 150 * width // 1024
                        top, bottom = 167 * height // 768, 198 * height // 768
                        return b"".join(pixels[(y * width + left) * 3:(y * width + right) * 3]
                                      for y in range(top, bottom))

                    text = text_region(initial_notes)
                    for _ in range(20):
                        time.sleep(0.3)
                        typed_notes = capture("notes-typed")
                        if sum(a != b for a, b in zip(text, text_region(typed_notes))) > 200:
                            break
                    else:
                        raise RuntimeError(f"Notes text area did not redraw after typing in {root}")
                    assert launcher != initial_notes
                    command("quit")
            assert vm.wait(timeout=10) == 0
        finally:
            if vm.poll() is None:
                vm.terminate()
                vm.wait(timeout=10)


for resolution in sys.argv[1:] or ("1024x768", "1280x800"):
    verify(resolution)

import json
import socket
import sys
import time
from pathlib import Path

run = Path(sys.argv[1])
serial = run / "serial.log"
marker = "HATOS x86 probe: resumed after local APIC timer interrupt"
deadline = time.monotonic() + 30
while time.monotonic() < deadline:
    if serial.exists() and marker in serial.read_text(errors="replace"):
        break
    time.sleep(0.1)
else:
    raise SystemExit(f"Missing {marker} in {serial}")

print(marker)
with socket.socket(socket.AF_UNIX) as client:
    client.settimeout(5)
    client.connect(str(run / "qmp"))
    with client.makefile("rwb") as stream:
        json.loads(stream.readline())
        for name in ("qmp_capabilities", "quit"):
            stream.write(json.dumps({"execute": name}).encode() + b"\n")
            stream.flush()
            while True:
                reply = json.loads(stream.readline())
                if "return" in reply:
                    break
                if "error" in reply:
                    raise RuntimeError(reply)

#!/usr/bin/env bash
set -euo pipefail

out=$PWD/build/x86-uefi-abi
ovmf=${OVMF_DIR:-/usr/share/edk2/ovmf}
run=$(mktemp -d "$out/boot.XXXXXX")
esp_offset=$((2048 * 512))
esp_sectors=$((126 * 1024 * 1024 / 512))
image=$run/uefi.raw
truncate -s 128M "$image"
printf 'label: gpt\nstart=2048, size=%s, type=C12A7328-F81F-11D2-BA4B-00A0C93EC93B\n' "$esp_sectors" |
    sfdisk "$image" > "$run/partition.log"
mkfs.fat -F 32 --offset=2048 "$image" "$((esp_sectors / 2))" > "$run/fat.log"
mmd -i "$image@@$esp_offset" ::/EFI ::/EFI/BOOT
mcopy -i "$image@@$esp_offset" "${HATOS_X86_ABI_EFI:-$out/BOOTX64.EFI}" ::/EFI/BOOT/BOOTX64.EFI
mdir -i "$image@@$esp_offset" ::/EFI/BOOT > "$run/esp.log"
cp "$ovmf/OVMF_VARS.fd" "$run/vars.fd"
printf '%s\n' "$run"
exec qemu-system-x86_64 -machine "q35,accel=${HATOS_QEMU_ACCEL:-kvm}" -cpu "${HATOS_QEMU_CPU:-host}" -smp 1 -m 1536 \
    -display none -nic none -monitor none -no-reboot \
    -serial "file:$run/serial.log" -qmp "unix:$run/qmp,server=on,wait=off" \
    -drive "if=pflash,format=raw,readonly=on,file=$ovmf/OVMF_CODE.fd" \
    -drive "if=pflash,format=raw,file=$run/vars.fd" \
    -drive "if=none,id=esp,format=raw,file=$image" -device ide-hd,drive=esp,bootindex=0

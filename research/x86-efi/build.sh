#!/usr/bin/env bash
set -euo pipefail
out=$PWD/build/x86-efi
src=${HATOS_LINUX_SRC:-$PWD/linux}
mkdir -p "$out/linux"
cat > "$out/efi.target" <<'TARGET'
description = "HATOS UEFI boot probe"
requires = []
TARGET
cat > "$out/initramfs.list" <<LIST
dir /dev 755 0 0
nod /dev/console 600 0 0 c 5 1
dir /etc 755 0 0
dir /etc/hatos 755 0 0
dir /etc/hatos/units 755 0 0
dir /proc 755 0 0
dir /run 755 0 0
dir /sys 755 0 0
file /init $out/hatos-init 755 0 0
file /etc/hatos/full-system $PWD/config/full-system 644 0 0
file /etc/hatos/units/efi.target $out/efi.target 644 0 0
LIST
CARGO_TARGET_DIR="$out/target" cargo build --locked --target x86_64-unknown-linux-musl -p hatos-init
strip -o "$out/hatos-init" "$out/target/x86_64-unknown-linux-musl/debug/hatos-init"
python3 scripts/pack-initramfs.py "$out/initramfs.list" "$out/initramfs.cpio"
cp "$(dirname "$0")/linux.config" "$out/seed.config"
printf 'CONFIG_INITRAMFS_SOURCE="%s/initramfs.cpio"\n' "$out" >> "$out/seed.config"
make -C "$src" O="$out/linux" ARCH=x86 KCONFIG_ALLCONFIG="$out/seed.config" allnoconfig
make -C "$src" O="$out/linux" ARCH=x86 -j"${JOBS:-8}" bzImage

#!/usr/bin/env bash
set -euo pipefail
out=$PWD/build/x86-efi-storage
src=${HATOS_LINUX_SRC:-$PWD/linux}
cargo_out=${HATOS_X86_TARGET_DIR:-$out/target}
bins=$cargo_out/x86_64-unknown-linux-musl/debug
mkdir -p "$out/linux" "$out/root"/{boot,bin,data,dev,etc/hatos/units,proc,run,sbin,sys,tmp}
CARGO_TARGET_DIR="$cargo_out" cargo build --locked --target x86_64-unknown-linux-musl \
    -p hatos-init -p hatos-console -p hatos-shell -p hatos-mount -p hatosctl
strip -o "$out/root/sbin/init" "$bins/hatos-init"
for tool in hatos-console hatos-shell hatos-mount hatosctl; do
    strip -o "$out/root/bin/$tool" "$bins/$tool"
done

cp config/units-initramfs/{console.service,console.target} "$out/root/etc/hatos/units/"
cp config/units/storage.service "$out/root/etc/hatos/units/"
cat > "$out/root/etc/hatos/units/storage-probe.target" <<'TARGET'
description = "Storage validation console"
requires = ["storage.service", "console.service"]
TARGET
sed '/^conflicts =/d' config/units/console.service > "$out/root/etc/hatos/units/console.service"
cat > "$out/root/etc/fstab" <<'FSTAB'
LABEL=hatos-data /data ext4 defaults,noatime 0 2
FSTAB
printf 'HATOS read-only root marker\n' > "$out/root/etc/storage-probe"

cat > "$out/initramfs.list" <<LIST
dir /bin 755 0 0
dir /dev 755 0 0
nod /dev/console 600 0 0 c 5 1
dir /etc 755 0 0
dir /etc/hatos 755 0 0
dir /etc/hatos/units 755 0 0
dir /proc 755 0 0
dir /run 755 0 0
dir /sys 755 0 0
dir /tmp 1777 0 0
file /init $out/root/sbin/init 755 0 0
file /bin/hatos-console $out/root/bin/hatos-console 755 0 0
file /bin/hatos-shell $out/root/bin/hatos-shell 755 0 0
file /bin/hatosctl $out/root/bin/hatosctl 755 0 0
file /etc/hatos/units/console.target $PWD/config/units-initramfs/console.target 644 0 0
file /etc/hatos/units/console.service $PWD/config/units-initramfs/console.service 644 0 0
LIST
python3 scripts/pack-initramfs.py "$out/initramfs.list" "$out/initramfs.cpio"
cp "$(dirname "$0")/linux.config" "$out/seed.config"
printf 'CONFIG_INITRAMFS_SOURCE="%s/initramfs.cpio"\n' "$out" >> "$out/seed.config"
make -C "$src" O="$out/linux" ARCH=x86 KCONFIG_ALLCONFIG="$out/seed.config" allnoconfig
make -C "$src" O="$out/linux" ARCH=x86 -j"${JOBS:-8}" bzImage

#!/usr/bin/env bash
set -euo pipefail
out=$PWD/build/x86-efi-graphics
kout=${HATOS_X86_EFI_KERNEL_OUT:-$out/linux}
src=${HATOS_LINUX_SRC:-$PWD/linux}
target=${HATOS_X86_TARGET_DIR:-$out/target}
env CARGO_TARGET_DIR="$target" cargo build --manifest-path "$out/src/Cargo.toml" --locked \
    --target x86_64-unknown-linux-musl -p hatos-init -p hatos-compositor -p hatos-ui
for exe in hatos-init hatos-compositor hatos-ui; do
    strip -o "$out/$exe" "$target/x86_64-unknown-linux-musl/debug/$exe"
done
mkdir -p "$kout"
sed '/^after =/d; /^conflicts =/d; /^\[service\]/a console = true' \
    config/units/compositor.service > "$out/compositor.service"
printf 'description = "Graphical spike"\nrequires = ["compositor.service"]\n' > "$out/graphical.target"
cat > "$out/guest.list" <<LIST
dir /bin 755 0 0
dir /dev 755 0 0
nod /dev/console 600 0 0 c 5 1
dir /etc 755 0 0
dir /etc/hatos 755 0 0
dir /etc/hatos/units 755 0 0
dir /proc 755 0 0
dir /sys 755 0 0
dir /run 755 0 0
dir /tmp 1777 0 0
file /init $out/hatos-init 755 0 0
file /etc/hatos/full-system $PWD/config/full-system 644 0 0
file /etc/hatos/units/compositor.service $out/compositor.service 644 0 0
file /etc/hatos/units/graphical.target $out/graphical.target 644 0 0
file /bin/hatos-compositor $out/hatos-compositor 755 0 0
file /bin/hatos-ui $out/hatos-ui 755 0 0
LIST
printf '%s\n' 'dir /usr 755 0 0' 'dir /usr/share 755 0 0' \
    'dir /usr/share/applications 755 0 0' >> "$out/guest.list"
for app in "$PWD"/config/applications/*.desktop; do
    printf 'file /usr/share/applications/%s %s 644 0 0\n' "${app##*/}" "$app" >> "$out/guest.list"
done
python3 scripts/pack-initramfs.py "$out/guest.list" "$out/guest.cpio"
for mode in 1024x768 1280x800; do
    sed '/^CONFIG_INITRAMFS_SOURCE=/d; /^CONFIG_CMDLINE=/d' "$out/linux.config" > "$out/seed.config"
    printf 'CONFIG_INITRAMFS_SOURCE="%s/guest.cpio"\n' "$out" >> "$out/seed.config"
    printf 'CONFIG_CMDLINE="console=ttyS0 rdinit=/init hatos.target=graphical.target video=efifb:%s-32 panic=5"\n' "$mode" >> "$out/seed.config"
    make -C "$src" O="$kout" ARCH=x86 KCONFIG_ALLCONFIG="$out/seed.config" allnoconfig
    make -C "$src" O="$kout" ARCH=x86 -j"${JOBS:-8}" bzImage
    cp "$kout/arch/x86/boot/bzImage" "$out/$mode.efi"
done

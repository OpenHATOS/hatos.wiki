#!/usr/bin/env bash
set -euo pipefail
out=$PWD/build/x86-efi-storage
rustc --edition=2024 --target x86_64-unknown-linux-musl -C strip=symbols -D warnings \
    -o "$out/root/bin/storage-proof" "$out/proof.rs"
features=$(cat config/ext4-features.conf)
for volume in root data; do
    image=$out/$volume.fs
    rm -f "$image"
    truncate -s 64M "$image"
    options=()
    if [[ $volume == root ]]; then
        options=(-d "$out/root")
    fi
    MKE2FS_CONFIG=$PWD/config/mke2fs.conf mke2fs -q -F -t ext4 -b 4096 -I 256 \
        -L "hatos-$volume" -O "none,$features" "${options[@]}" "$image"
done
rm -f "$out/storage.raw"
truncate -s 132M "$out/storage.raw"
printf 'label: gpt\nstart=2048,size=131072,type=linux\nstart=133120,size=131072,type=linux\n' |
    sfdisk "$out/storage.raw" > "$out/storage-partitions.log"
dd if="$out/root.fs" of="$out/storage.raw" bs=1M seek=1 conv=notrunc,sparse status=none
dd if="$out/data.fs" of="$out/storage.raw" bs=1M seek=65 conv=notrunc,sparse status=none

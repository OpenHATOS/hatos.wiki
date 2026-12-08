#!/usr/bin/env bash
set -euo pipefail
out=$PWD/build/x86-uefi-abi
for case_name in elf tls clock signal process; do
    HATOS_ABI_CASE="$case_name" rustc --edition=2024 --target x86_64-unknown-linux-musl \
        -C panic=abort -C opt-level=2 -C link-self-contained=no -C link-arg=-nostartfiles \
        -D warnings -o "$out/$case_name.elf" "$out/fixture.rs"
done
rustc --edition=2024 --target x86_64-unknown-linux-musl -C panic=abort -C strip=symbols \
    -D warnings -o "$out/musl.elf" "$out/musl.rs"
if [[ -n ${HATOS_INIT_BINARY:-} ]]; then
    strip -o "$out/hatos-init.elf" "$HATOS_INIT_BINARY"
fi
for case_name in elf tls clock signal process musl hatos-init; do
    [[ -f "$out/$case_name.elf" ]] || continue
    HATOS_X86_ELF="$out/$case_name.elf" rustc --edition=2024 --target x86_64-unknown-uefi \
        -C panic=abort -C opt-level=2 -D warnings -o "$out/$case_name.efi" "$out/probe.rs"
done

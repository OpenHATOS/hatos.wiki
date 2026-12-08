//! Static x86-64 musl-target ELF with no startup shim. Each variant first
//! validates the Linux initial stack, then issues one selected syscall.
#![no_std]
#![no_main]

use core::{
    arch::{asm, naked_asm},
    panic::PanicInfo,
};

#[unsafe(naked)]
#[unsafe(no_mangle)]
unsafe extern "C" fn _start() -> ! {
    naked_asm!("mov rdi, rsp", "call {entry}", "ud2", entry = sym entry);
}

unsafe fn syscall(number: u64, arguments: [u64; 4]) -> i64 {
    let result: i64;
    // SAFETY: Linux x86-64 syscall calling convention. Each probe supplies
    // the matching arguments, and pointed-to values live across the call.
    unsafe {
        asm!("syscall", inlateout("rax") number => result, in("rdi") arguments[0],
             in("rsi") arguments[1], in("rdx") arguments[2], in("r10") arguments[3],
             lateout("rcx") _, lateout("r11") _, options(nostack));
    }
    result
}

extern "sysv64" fn entry(stack: *const u64) -> ! {
    // SAFETY: Entry RSP points to argc followed by a null-terminated argv,
    // envp and auxv, supplied by the Linux kernel or equivalent probe.
    unsafe {
        let argc = stack.read();
        if argc == 0 || argc > 128 || stack.add(argc as usize + 1).read() != 0 {
            exit(11);
        }
        let mut cursor = stack.add(argc as usize + 2);
        while cursor.read() != 0 {
            cursor = cursor.add(1);
        }
        cursor = cursor.add(1);
        let mut seen = 0;
        loop {
            let tag = cursor.read();
            let data = cursor.add(1).read();
            match (tag, data) {
                (0, _) => break,
                (3, value) if value != 0 => seen |= 1,
                (4, 56) => seen |= 2,
                (5, value) if value != 0 => seen |= 4,
                (6, 4096) => seen |= 8,
                (9, value) if value != 0 => seen |= 16,
                _ => {}
            }
            cursor = cursor.add(2);
        }
        if seen != 31 {
            exit(12);
        }

        let mut buffer = [0_u64; 2];
        let ptr = buffer.as_mut_ptr() as u64;
        let ok = match env!("HATOS_ABI_CASE") {
            "elf" => true,
            "tls" => syscall(158, [0x1002, ptr, 0, 0]) == 0,
            "clock" => syscall(228, [1, ptr, 0, 0]) == 0 && buffer[1] < 1_000_000_000,
            "signal" => syscall(14, [0, 0, ptr, 8]) == 0,
            "process" => syscall(39, [0; 4]) == 1,
            _ => false,
        };
        if !ok {
            exit(13);
        }
        let marker = b"HATOS ABI fixture: PASS\n";
        syscall(1, [1, marker.as_ptr() as u64, marker.len() as u64, 0]);
    }
    exit(0)
}

fn exit(status: u64) -> ! {
    // SAFETY: exit takes a status and no pointers.
    unsafe {
        syscall(60, [status, 0, 0, 0]);
    }
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    exit(14)
}

//! Single-vCPU QEMU/OVMF bring-up probe for HATOS issue #204.
#![no_std]
#![no_main]

use core::{
    arch::{asm, naked_asm},
    panic::PanicInfo,
    ptr::{addr_of, addr_of_mut, write_volatile},
    sync::atomic::{AtomicU8, Ordering},
};

const INVALID_PARAMETER: usize = (1 << 63) | 2;
const TIMER_VECTOR: usize = 0x40;
const APIC_BASE: usize = 0xfee0_0000;
const FOUR_GIB: usize = 1 << 32;

type GetMemoryMap =
    unsafe extern "efiapi" fn(*mut usize, *mut u8, *mut usize, *mut usize, *mut u32) -> usize;
type ExitBootServices = unsafe extern "efiapi" fn(usize, usize) -> usize;

#[repr(C, align(8))]
struct MemoryMap([u8; 65536]);

#[repr(C, align(4096))]
struct PageTables([[u64; 512]; 6]);

#[repr(C, packed)]
struct DescriptorTable {
    limit: u16,
    base: u64,
}

static mut MEMORY_MAP: MemoryMap = MemoryMap([0; 65536]);
static mut TABLES: PageTables = PageTables([[0; 512]; 6]);
static mut IDT: [[u64; 2]; 256] = [[0; 2]; 256];
static TIMER_FIRED: AtomicU8 = AtomicU8::new(0);

#[unsafe(no_mangle)]
extern "efiapi" fn efi_main(image: usize, system_table: *const u8) -> usize {
    serial_init();
    serial("HATOS x86 probe: UEFI entry\r\n");

    // SAFETY: OVMF supplies a valid 64-bit EFI_SYSTEM_TABLE. Its BootServices
    // field is at byte 96. EFI_BOOT_SERVICES has a 24-byte header followed by
    // pointers in specification order (GetMemoryMap index 4, ExitBootServices index 26).
    let (get_map, exit_boot_services) = unsafe {
        let boot_services = system_table.add(96).cast::<*const u8>().read();
        (
            boot_services.add(56).cast::<GetMemoryMap>().read(),
            boot_services.add(232).cast::<ExitBootServices>().read(),
        )
    };

    for _ in 0..3 {
        let (mut size, mut key, mut entry_size, mut version) = (65536, 0, 0, 0);
        // SAFETY: The caller owns the writable map buffer and all output slots.
        // Its static backing remains in the loaded image after boot services exit.
        let status = unsafe {
            get_map(
                &mut size,
                addr_of_mut!(MEMORY_MAP).cast(),
                &mut key,
                &mut entry_size,
                &mut version,
            )
        };
        if status != 0 || size == 0 || entry_size == 0 {
            fail("GetMemoryMap failed or returned an empty map");
        }
        // SAFETY: The map key is from the latest successful GetMemoryMap call.
        let status = unsafe { exit_boot_services(image, key) };
        if status == 0 {
            // SAFETY: The VM now owns the boot-services memory map. Disable
            // maskable interrupts before replacing firmware CPU tables.
            unsafe { asm!("cli", options(nomem, nostack)) };
            serial("HATOS x86 probe: ExitBootServices succeeded, map entries=");
            serial_hex((size / entry_size) as u64);
            serial("\r\n");
            enter_kernel();
        }
        if status != INVALID_PARAMETER {
            fail("ExitBootServices failed");
        }
    }
    fail("memory map key kept changing");
}

fn enter_kernel() -> ! {
    let root = addr_of_mut!(TABLES).cast::<u64>();
    let stack: usize;
    let cr4: u64;
    // SAFETY: Register reads have no side effects. This runs at CPL0 in OVMF.
    unsafe {
        asm!("mov {}, rsp", out(reg) stack, options(nomem, nostack, preserves_flags));
        asm!("mov {}, cr4", out(reg) cr4, options(nomem, nostack, preserves_flags));
    }
    if cr4 & (1 << 12) != 0
        || stack >= FOUR_GIB
        || root as usize + size_of::<PageTables>() > FOUR_GIB
        || enter_kernel as *const () as usize >= FOUR_GIB
        || addr_of!(MEMORY_MAP) as usize >= FOUR_GIB
        || addr_of!(IDT) as usize >= FOUR_GIB
    {
        fail("requires OVMF four-level paging and a low-memory image and stack");
    }

    serial("HATOS x86 probe: before CR3 switch\r\n");
    // SAFETY: TABLES occupies six aligned writable pages in the identity-mapped
    // EFI image. The four page directories cover the first 4 GiB with 2 MiB
    // supervisor pages. The checked code, stack, and tables stay mapped.
    unsafe {
        root.write(root.add(512) as u64 | 3);
        for directory in 0..4 {
            let table = root.add((directory + 2) * 512);
            root.add(512 + directory).write(table as u64 | 3);
            for entry in 0..512 {
                let physical = ((directory * 512 + entry) as u64) << 21;
                let cache_flags = if directory == 3 { 0x18 } else { 0 };
                table.add(entry).write(physical | 0x83 | cache_flags);
            }
        }
        asm!("mov cr3, {}", in(reg) root, options(nostack, preserves_flags));
    }
    let active: usize;
    // SAFETY: Reading CR3 at CPL0 leaves the page tables unchanged.
    unsafe { asm!("mov {}, cr3", out(reg) active, options(nomem, nostack, preserves_flags)) };
    if active != root as usize {
        fail("CR3 readback did not match probe table");
    }
    serial("HATOS x86 probe: kernel CR3=");
    serial_hex(active as u64);
    serial("\r\n");
    start_timer();
    // SAFETY: The probe's IDT is active and the timer handler preserves
    // registers. The flag is set before returning from the interrupt.
    unsafe { asm!("sti", options(nomem, nostack)) };
    while TIMER_FIRED.load(Ordering::Acquire) == 0 {
        core::hint::spin_loop();
    }
    serial("HATOS x86 probe: resumed after local APIC timer interrupt\r\n");
    halt()
}

fn start_timer() {
    let low: u32;
    let high: u32;
    let cs: u16;
    // SAFETY: Reads the architectural APIC-base MSR and current code selector.
    unsafe {
        asm!("rdmsr", in("ecx") 0x1b_u32, out("eax") low, out("edx") high, options(nostack));
        asm!("mov {0:x}, cs", out(reg) cs, options(nomem, nostack, preserves_flags));
    }
    let apic = u64::from(high) << 32 | u64::from(low);
    if apic & !0xfff != APIC_BASE as u64 || apic & 0xc00 != 0x800 {
        fail("requires OVMF xAPIC at 0xfee00000");
    }
    let handler = timer_interrupt as *const () as u64;
    let idt = addr_of_mut!(IDT).cast::<[u64; 2]>();
    let idtr = DescriptorTable {
        limit: 4095,
        base: idt as u64,
    };
    // SAFETY: interrupts are disabled, and the IDT and APIC MMIO addresses are
    // mapped by the probe tables. Keep other legacy/LAPIC IRQ sources masked.
    unsafe {
        idt.add(TIMER_VECTOR).write([
            (handler & 0xffff)
                | (u64::from(cs) << 16)
                | (0x8e_u64 << 40)
                | ((handler & 0xffff_0000) << 32),
            handler >> 32,
        ]);
        asm!("lidt [{}]", in(reg) &idtr, options(readonly, nostack, preserves_flags));
        outb(0x21, 0xff);
        outb(0xa1, 0xff);
        for offset in [0x320, 0x330, 0x340, 0x350, 0x360, 0x370] {
            write_volatile((APIC_BASE + offset) as *mut u32, 1 << 16);
        }
        write_volatile((APIC_BASE + 0x80) as *mut u32, 0);
        write_volatile((APIC_BASE + 0xf0) as *mut u32, 0x1ff);
        write_volatile((APIC_BASE + 0x3e0) as *mut u32, 0x3);
        write_volatile((APIC_BASE + 0x320) as *mut u32, TIMER_VECTOR as u32);
        write_volatile((APIC_BASE + 0x380) as *mut u32, 2_000_000);
    }
}

#[unsafe(naked)]
unsafe extern "C" fn timer_interrupt() {
    // SAFETY: Called only through the CPL0 interrupt gate. Preserve RAX,
    // acknowledge the xAPIC interrupt and return using the hardware frame.
    naked_asm!(
        "push rax",
        "mov byte ptr [rip + {flag}], 1",
        "mov eax, 0xfee000b0",
        "mov dword ptr [rax], 0",
        "pop rax",
        "iretq",
        flag = sym TIMER_FIRED,
    );
}

unsafe fn outb(port: u16, value: u8) {
    // SAFETY: The caller selects a VM I/O device register and runs at CPL0.
    unsafe {
        asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack, preserves_flags))
    };
}

fn serial_init() {
    // SAFETY: QEMU COM1 uses the standard 16550 I/O range.
    unsafe {
        outb(0x3f9, 0);
        outb(0x3fb, 0x80);
        outb(0x3f8, 1);
        outb(0x3f9, 0);
        outb(0x3fb, 3);
    }
}

fn serial(value: &str) {
    for byte in value.bytes() {
        // SAFETY: QEMU COM1 line status and transmit registers.
        unsafe {
            let mut status: u8;
            loop {
                asm!("in al, dx", in("dx") 0x3fd_u16, out("al") status, options(nomem, nostack, preserves_flags));
                if status & 0x20 != 0 {
                    break;
                }
            }
            outb(0x3f8, byte);
        }
    }
}

fn serial_hex(mut value: u64) {
    let mut ascii = [b'0'; 16];
    for digit in ascii.iter_mut().rev() {
        *digit = b"0123456789abcdef"[(value & 15) as usize];
        value >>= 4;
    }
    if let Ok(ascii) = core::str::from_utf8(&ascii) {
        serial(ascii);
    }
}

fn fail(message: &str) -> ! {
    serial("HATOS x86 probe failed: ");
    serial(message);
    serial("\r\n");
    halt()
}

fn halt() -> ! {
    loop {
        // SAFETY: Giving up the single VM CPU after reporting the result.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    fail("panic")
}

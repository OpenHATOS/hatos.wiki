//! ELF entry and first-syscall diagnostics for known test binaries in a disposable VM.
use super::{DescriptorTable, FOUR_GIB, IDT, fail, serial, serial_hex};
use core::{
    arch::{asm, naked_asm},
    ptr::{addr_of_mut, copy_nonoverlapping},
};

const USER_BASE: usize = 0x4000_0000;
const USER_SIZE: usize = 16 * 1024 * 1024;
const STACK_SIZE: usize = 256 * 1024;
const PAGE_SIZE: usize = 4096;
const HUGE_PAGE_SIZE: usize = 2 * 1024 * 1024;
const ELF: &[u8] = include_bytes!(env!("HATOS_X86_ELF"));

#[repr(C, align(4096))]
struct Backing([u8; USER_SIZE]);

#[repr(C, align(16))]
struct KernelStack([u8; 32768]);

static mut USER: Backing = Backing([0; USER_SIZE]);
static mut KERNEL_STACK: KernelStack = KernelStack([0; 32768]);
static mut GDT: [u64; 7] = [0; 7];
static mut TSS: [u8; 104] = [0; 104];

pub(super) struct Entry {
    instruction: u64,
    stack: u64,
}

fn read<const N: usize>(offset: usize) -> [u8; N] {
    ELF.get(offset..offset + N)
        .and_then(|bytes| bytes.try_into().ok())
        .unwrap_or_else(|| fail("ELF header truncated"))
}

pub(super) fn load() -> Entry {
    if read::<7>(0) != *b"\x7fELF\x02\x01\x01"
        || u16::from_le_bytes(read(16)) != 3
        || u16::from_le_bytes(read(18)) != 62
    {
        fail("expected an x86-64 static PIE ELF");
    }
    let instruction = (USER_BASE as u64)
        .checked_add(u64::from_le_bytes(read(24)))
        .filter(|entry| *entry < (USER_BASE + USER_SIZE - STACK_SIZE) as u64)
        .unwrap_or_else(|| fail("ELF entry outside image"));
    let phoff = u64::from_le_bytes(read(32)) as usize;
    let phentsize = u16::from_le_bytes(read(54)) as usize;
    let phnum = u16::from_le_bytes(read(56)) as usize;
    if phentsize != 56 || phoff > ELF.len() || phnum * phentsize > ELF.len() - phoff {
        fail("invalid ELF program header table");
    }

    let backing = addr_of_mut!(USER).cast::<u8>();
    if backing as usize + USER_SIZE > FOUR_GIB {
        fail("user backing image above 4 GiB");
    }
    let mut phdr = None;
    let mut executable_entry = false;
    for index in 0..phnum {
        let record = phoff + index * phentsize;
        let kind = u32::from_le_bytes(read(record));
        if kind == 3 {
            fail("dynamic ELF interpreter unsupported");
        }
        if kind != 1 {
            continue;
        }
        let flags = u32::from_le_bytes(read(record + 4));
        let offset = u64::from_le_bytes(read(record + 8)) as usize;
        let vaddr = u64::from_le_bytes(read(record + 16)) as usize;
        let filesz = u64::from_le_bytes(read(record + 32)) as usize;
        let memsz = u64::from_le_bytes(read(record + 40)) as usize;
        let end = vaddr
            .checked_add(memsz)
            .unwrap_or_else(|| fail("ELF virtual address overflow"));
        let file_end = offset
            .checked_add(filesz)
            .unwrap_or_else(|| fail("ELF file offset overflow"));
        if filesz > memsz || file_end > ELF.len() || end > USER_SIZE - STACK_SIZE {
            fail("ELF segment exceeds probe limits");
        }
        if offset <= phoff && phoff + phnum * phentsize <= file_end {
            phdr = Some(USER_BASE + vaddr + phoff - offset);
        }
        if flags & 1 != 0 && (USER_BASE + vaddr..USER_BASE + end).contains(&(instruction as usize))
        {
            executable_entry = true;
        }
        // SAFETY: Segment bounds were checked against both arrays, which have
        // disjoint storage. The probe starts with zeroed backing for BSS.
        unsafe { copy_nonoverlapping(ELF.as_ptr().add(offset), backing.add(vaddr), filesz) };
    }
    if !executable_entry {
        fail("ELF entry not covered by an executable segment");
    }
    let phdr = phdr.unwrap_or_else(|| fail("no mapped program header table"));
    let argv = USER_SIZE - 64;
    let random = USER_SIZE - 32;
    // Fixed, non-secret bytes for this diagnostic process. Production AT_RANDOM
    // requires a real random source.
    let random_bytes = *b"local ABI probe!";
    let words = [
        1,
        (USER_BASE + argv) as u64,
        0,
        0, // argc, argv, envp
        3,
        phdr as u64, // AT_PHDR
        4,
        phentsize as u64,
        5,
        phnum as u64,
        6,
        PAGE_SIZE as u64,
        9,
        instruction,
        23,
        0, // AT_SECURE
        25,
        (USER_BASE + random) as u64,
        31,
        (USER_BASE + argv) as u64,
        0,
        0,
    ];
    let rsp = (argv - size_of_val(&words)) & !15;
    // SAFETY: The argument string, random data and stack words occupy disjoint
    // checked regions at the top of the probe's writable user backing.
    unsafe {
        copy_nonoverlapping(c"/init".as_ptr().cast(), backing.add(argv), 6);
        copy_nonoverlapping(
            random_bytes.as_ptr(),
            backing.add(random),
            random_bytes.len(),
        );
        copy_nonoverlapping(
            words.as_ptr().cast::<u8>(),
            backing.add(rsp),
            size_of_val(&words),
        );
    }
    Entry {
        instruction,
        stack: (USER_BASE + rsp) as u64,
    }
}

/// Map the probe's fixed ring-3 region, with supervisor-only kernel leaves.
pub(super) unsafe fn map(root: *mut u64) {
    let backing = addr_of_mut!(USER).cast::<u8>();
    // SAFETY: The caller allocated 14 aligned pages. The first six hold the
    // identity map, and the remaining eight hold the 16 MiB of probe mappings.
    unsafe {
        let directory = root.add(3 * 512);
        for index in 0..USER_SIZE / HUGE_PAGE_SIZE {
            let table = root.add((6 + index) * 512);
            directory.add(index).write(table as u64 | 7);
            for page in 0..512 {
                let frame = backing.add(index * HUGE_PAGE_SIZE + page * PAGE_SIZE);
                table.add(page).write(frame as u64 | 7);
            }
        }
    }
}

unsafe fn write_msr(register: u32, value: u64) {
    // SAFETY: Called at CPL0 with architectural syscall MSRs.
    unsafe {
        asm!("wrmsr", in("ecx") register, in("eax") value as u32,
             in("edx") (value >> 32) as u32, options(nostack));
    }
}

fn gate(handler: unsafe extern "C" fn()) -> [u64; 2] {
    let pc = handler as *const () as u64;
    [
        (pc & 0xffff) | (8 << 16) | (0x8e << 40) | ((pc & 0xffff_0000) << 32),
        pc >> 32,
    ]
}

pub(super) fn enter(program: Entry) -> ! {
    let gdt = addr_of_mut!(GDT).cast::<u64>();
    let tss = addr_of_mut!(TSS).cast::<u8>();
    let idt = addr_of_mut!(IDT).cast::<[u64; 2]>();
    let gdtr = DescriptorTable {
        limit: 55,
        base: gdt as u64,
    };
    let idtr = DescriptorTable {
        limit: 4095,
        base: idt as u64,
    };
    let base = tss as u64;
    let tss_low = 103 | ((base & 0x00ff_ffff) << 16) | (0x89 << 40) | ((base & 0xff00_0000) << 32);
    serial("HATOS ABI probe: entering ring-3 ELF at ");
    serial_hex(program.instruction);
    serial("\r\n");

    // SAFETY: All descriptor objects and the ring-0 stack live in the mapped
    // EFI image. Interrupts remain disabled. Only the known test ELF is mapped
    // at user privilege. This single-shot diagnostic has no syscall return.
    unsafe {
        gdt.add(1).write(0x00af_9a00_0000_ffff);
        gdt.add(2).write(0x00cf_9200_0000_ffff);
        gdt.add(3).write(0x00cf_f200_0000_ffff);
        gdt.add(4).write(0x00af_fa00_0000_ffff);
        gdt.add(5).write(tss_low);
        gdt.add(6).write(base >> 32);
        tss.add(4)
            .cast::<u64>()
            .write_unaligned((addr_of_mut!(KERNEL_STACK) as u64) + 32768);
        tss.add(102).cast::<u16>().write_unaligned(104);
        idt.add(6).write(gate(no_code_fault));
        idt.add(13).write(gate(protection_fault));
        idt.add(14).write(gate(page_fault));
        asm!("lgdt [{}]", "lidt [{}]", in(reg) &gdtr, in(reg) &idtr, options(readonly, nostack));
        asm!("ltr ax", in("ax") 0x28_u16, options(nostack));
        let low: u32;
        let high: u32;
        asm!("rdmsr", in("ecx") 0xc0000080_u32, out("eax") low, out("edx") high, options(nostack));
        write_msr(0xc0000080, ((u64::from(high) << 32) | u64::from(low)) | 1);
        write_msr(0xc0000081, 8 << 32);
        write_msr(0xc0000082, syscall_entry as *const () as u64);
        write_msr(0xc0000084, 0x700);
        asm!(
            "push 0x1b",
            "push {user_stack}",
            "push 2",
            "push 0x23",
            "push {entry}",
            "xor edx, edx",
            "iretq",
            user_stack = in(reg) program.stack,
            entry = in(reg) program.instruction,
            options(noreturn),
        );
    }
}

#[unsafe(naked)]
unsafe extern "C" fn syscall_entry() {
    naked_asm!(
        "lea rsp, [rip + {stack} + 32768]",
        "mov r8, r10",
        "mov rcx, rdx",
        "mov rdx, rsi",
        "mov rsi, rdi",
        "mov rdi, rax",
        "call {handler}",
        "ud2",
        stack = sym KERNEL_STACK,
        handler = sym report_syscall,
    );
}

extern "sysv64" fn report_syscall(number: u64, arg0: u64, arg1: u64, arg2: u64, arg3: u64) -> ! {
    serial("HATOS ABI probe: first syscall=");
    serial_hex(number);
    for (label, value) in [
        (" arg0=", arg0),
        (" arg1=", arg1),
        (" arg2=", arg2),
        (" arg3=", arg3),
    ] {
        serial(label);
        serial_hex(value);
    }
    serial("\r\n");
    super::halt()
}

#[unsafe(naked)]
unsafe extern "C" fn no_code_fault() {
    naked_asm!("mov edi, 6", "xor esi, esi", "mov rdx, [rsp]", "and rsp, -16", "call {report}", "ud2", report = sym fault);
}

#[unsafe(naked)]
unsafe extern "C" fn protection_fault() {
    naked_asm!("mov edi, 13", "mov rsi, [rsp]", "mov rdx, [rsp + 8]", "and rsp, -16", "call {report}", "ud2", report = sym fault);
}

#[unsafe(naked)]
unsafe extern "C" fn page_fault() {
    naked_asm!("mov edi, 14", "mov rsi, [rsp]", "mov rdx, [rsp + 8]", "and rsp, -16", "call {report}", "ud2", report = sym fault);
}

extern "sysv64" fn fault(vector: u64, code: u64, pc: u64) -> ! {
    serial("HATOS ABI probe: exception vector=");
    serial_hex(vector);
    serial(" code=");
    serial_hex(code);
    serial(" pc=");
    serial_hex(pc);
    serial("\r\n");
    super::halt()
}

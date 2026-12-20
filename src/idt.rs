use core::arch::asm;
use core::arch::global_asm;
use core::ptr::addr_of;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::colors::Colors;
use crate::helpers::pretty_print;
use crate::io::inb;
use crate::pic;
use crate::text_driver::WRITER;
use crate::{println, serial_println};

static TICKS: AtomicU64 = AtomicU64::new(0);

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub extern "C" fn timer_handler() {
    TICKS.fetch_add(1, Ordering::Relaxed);
    pic::send_eoi(0);
}

const NAMES: [&str; 32] = [
    "Divide Error",
    "Debug",
    "NMI",
    "Breakpoint",
    "Overflow",
    "Bound Range Exceeded",
    "Invalid Opcode",
    "Device Not Available",
    "Double Fault",
    "Coprocessor Segment Overrun",
    "Invalid TSS",
    "Segment Not Present",
    "Stack-Segment Fault",
    "General Protection Fault",
    "Page Fault",
    "Reserved",
    "x87 Floating-Point",
    "Alignment Check",
    "Machine Check",
    "SIMD Floating-Point",
    "Virtualization",
    "Control Protection",
    "Reserved",
    "Reserved",
    "Reserved",
    "Reserved",
    "Reserved",
    "Reserved",
    "Hypervisor Injection",
    "VMM Communication",
    "Security Exception",
    "Reserved",
];

// prints to both serial and screen
macro_rules! both {
    ($($a:tt)*) => {{
        serial_println!($($a)*);
        println!($($a)*);
    }};
}

global_asm!(
    r#"
.macro isr_no_err_stub n
isr_stub_\n:
    push 0
    push \n
    jmp isr_common
.endm

.macro isr_err_stub n
isr_stub_\n:
    push \n
    jmp isr_common
.endm

.macro irq_stub name, handler
.global \name
\name:
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    cld
    call \handler
    pop r15
    pop r14
    pop r13
    pop r12
    pop r11
    pop r10
    pop r9
    pop r8
    pop rbp
    pop rdi
    pop rsi
    pop rdx
    pop rcx
    pop rbx
    pop rax
    iretq
.endmacro

.irp n, 0,1,2,3,4,5,6,7,9,15,16,18,19,20,21,22,23,24,25,26,27,28,29,31
    isr_no_err_stub \n
.endr
.irp n, 8,10,11,12,13,14,17,30
    isr_err_stub \n
.endr

isr_common:
    push rax
    push rbx
    push rcx
    push rdx
    push rsi
    push rdi
    push rbp
    push r8
    push r9
    push r10
    push r11
    push r12
    push r13
    push r14
    push r15
    mov rdi, rsp
    cld
    call exception_handler

irq_stub irq0_stub, timer_handler
irq_stub irq1_stub, keyboard_handler

.pushsection .rodata
.global isr_stub_table
isr_stub_table:
.irp n, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
    .quad isr_stub_\n
.endr
.popsection
"#
);

#[repr(C)]
pub struct ExceptionFrame {
    r15: u64,
    r14: u64,
    r13: u64,
    r12: u64,
    r11: u64,
    r10: u64,
    r9: u64,
    r8: u64,
    rbp: u64,
    rdi: u64,
    rsi: u64,
    rdx: u64,
    rcx: u64,
    rbx: u64,
    rax: u64,
    vector: u64,
    error_code: u64,
    rip: u64,
    cs: u64,
    rflags: u64,
    rsp: u64,
    ss: u64,
}

#[unsafe(no_mangle)]
pub extern "C" fn exception_handler(frame: &ExceptionFrame) -> ! {
    // If the fault happened in the middle of a print, the screen lock
    // would still be held and println! would deadlock.
    unsafe { WRITER.force_unlock() };

    let name = NAMES.get(frame.vector as usize).unwrap_or(&"Unknown");

    both!("");
    serial_println!("!!! EXCEPTION {}: {} !!!", frame.vector, name);
    pretty_print("!  EXCEPTION  ", Colors::RED);
    println!("{}: {}", frame.vector, name);
    both!("error code: {:#x}", frame.error_code);
    both!(
        "RIP={:#018x}  CS={:#06x}  RFLAGS={:#018x}",
        frame.rip,
        frame.cs,
        frame.rflags
    );
    both!("RSP={:#018x}  SS={:#06x}", frame.rsp, frame.ss);
    both!("RAX={:#018x}  RBX={:#018x}", frame.rax, frame.rbx);
    both!("RCX={:#018x}  RDX={:#018x}", frame.rcx, frame.rdx);
    both!("RSI={:#018x}  RDI={:#018x}", frame.rsi, frame.rdi);
    both!("RBP={:#018x}  R8 ={:#018x}", frame.rbp, frame.r8);
    both!("R9 ={:#018x}  R10={:#018x}", frame.r9, frame.r10);
    both!("R11={:#018x}  R12={:#018x}", frame.r11, frame.r12);
    both!("R13={:#018x}  R14={:#018x}", frame.r13, frame.r14);
    both!("R15={:#018x}", frame.r15);

    if frame.vector == 14 {
        let cr2: u64;
        unsafe { asm!("mov {}, cr2", out(reg) cr2) };
        let e = frame.error_code;
        both!("fault address (CR2): {:#018x}", cr2);
        both!(
            "cause: {}, {}, {}{}{}",
            if e & 1 == 0 {
                "page not present"
            } else {
                "protection violation"
            },
            if e & 2 != 0 { "write" } else { "read" },
            if e & 4 != 0 {
                "user mode"
            } else {
                "kernel mode"
            },
            if e & 8 != 0 { ", reserved bit set" } else { "" },
            if e & 16 != 0 {
                ", instruction fetch"
            } else {
                ""
            },
        );
    }

    loop {
        unsafe { asm!("cli", "hlt") }
    }
}

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct IdtEntry {
    offset_1: u16,
    selector: u16,
    ist: u8,
    type_attributes: u8,
    offset_2: u16,
    offset_3: u32,
    zero: u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        IdtEntry {
            offset_1: 0,
            selector: 0,
            ist: 0,
            type_attributes: 0,
            offset_2: 0,
            offset_3: 0,
            zero: 0,
        }
    }
}

#[repr(C, packed)]
struct Idtr {
    limit: u16,
    base: u64,
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

unsafe extern "C" {
    static isr_stub_table: [u64; 32];
}

fn set_gate(vector: usize, handler: u64, ist: u8) {
    unsafe {
        IDT[vector] = IdtEntry {
            offset_1: handler as u16,
            selector: 0x08,
            ist,
            type_attributes: 0x8E,
            offset_2: (handler >> 16) as u16,
            offset_3: (handler >> 32) as u32,
            zero: 0,
        };
    }
}

pub fn init() {
    unsafe {
        for v in 0..32 {
            let ist = if v == 8 { 1 } else { 0 }; // double fault uses the IST1 stack
            set_gate(v, isr_stub_table[v], ist);
        }
        unsafe extern "C" {
            fn irq0_stub();
            fn irq1_stub();
        }
        let idtr = Idtr {
            limit: (size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: addr_of!(IDT) as u64,
        };
        set_gate(32, irq0_stub as u64, 0);
        set_gate(33, irq1_stub as u64, 0);
        asm!("lidt [{}]", in(reg) &idtr);
    }
}

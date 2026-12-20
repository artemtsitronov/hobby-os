use core::arch::asm;
use core::arch::global_asm;
use core::ptr::addr_of;

use crate::serial_println;

global_asm!(
    r#"
.macro isr_no_err_stub n
isr_stub_\n:
    call exception_handler
    iretq
.endm

.macro isr_err_stub n
isr_stub_\n:
    call exception_handler
    iretq
.endm

.irp n, 0,1,2,3,4,5,6,7,9,15,16,18,19,20,21,22,23,24,25,26,27,28,29,31
    isr_no_err_stub \n
.endr
.irp n, 8,10,11,12,13,14,17,30
    isr_err_stub \n
.endr

.pushsection .rodata
.global isr_stub_table
isr_stub_table:
.irp n, 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31
    .quad isr_stub_\n
.endr
.popsection
"#
);

#[unsafe(no_mangle)]
pub extern "C" fn exception_handler() -> ! {
    serial_println!("EXCEPTION caught");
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
        let idtr = Idtr {
            limit: (size_of::<[IdtEntry; 256]>() - 1) as u16,
            base: addr_of!(IDT) as u64,
        };
        asm!("lidt [{}]", in(reg) &idtr);
    }
}

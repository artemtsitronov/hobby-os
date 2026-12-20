use crate::io::{inb, outb};
use core::arch::asm;

const PIC1_CMD: u16 = 0x20; // master
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0; // slave
const PIC2_DATA: u16 = 0xA1;

// -- initialization command words
const ICW1_INIT: u8 = 0x10; // start initialization
const ICW1_ICW4: u8 = 0x01; // an ICW4 will follow
const ICW4_8086: u8 = 0x01; // 8086/88 mode

const EOI: u8 = 0x20; // end of interrupt

// -- where the IRQs land in the IDT after the remap
pub const PIC1_OFFSET: u8 = 32; // IRQ 0-7  -> vectors 32-39
pub const PIC2_OFFSET: u8 = 40; // IRQ 8-15 -> vectors 40-47

// tiny delay: old hardware needs a moment between PIC writes
fn io_wait() {
    outb(0x80, 0);
}

pub fn init() {
    // ICW1: start initialization
    outb(PIC1_CMD, ICW1_INIT | ICW1_ICW4);
    io_wait();
    outb(PIC2_CMD, ICW1_INIT | ICW1_ICW4);
    io_wait();

    // ICW2: vector offsets
    outb(PIC1_DATA, PIC1_OFFSET);
    io_wait();
    outb(PIC2_DATA, PIC2_OFFSET);
    io_wait();

    // ICW3: wiring (slave sits on the master's IRQ 2)
    outb(PIC1_DATA, 0x04);
    io_wait();
    outb(PIC2_DATA, 0x02);
    io_wait();

    // ICW4: 8086 mode
    outb(PIC1_DATA, ICW4_8086);
    io_wait();
    outb(PIC2_DATA, ICW4_8086);
    io_wait();

    // mask everything for now
    outb(PIC1_DATA, 0xFF);
    outb(PIC2_DATA, 0xFF);
}

pub fn unmask(irq: u8) {
    let (port, bit) = if irq < 8 {
        (PIC1_DATA, irq)
    } else {
        (PIC2_DATA, irq - 8)
    };
    let mask = inb(port);
    outb(port, mask & !(1 << bit));

    // slave IRQs only reach the CPU through the master's IRQ 2
    if irq >= 8 {
        unmask(2);
    }
}

// Blocks this IRQ (0-15).
pub fn mask(irq: u8) {
    let (port, bit) = if irq < 8 {
        (PIC1_DATA, irq)
    } else {
        (PIC2_DATA, irq - 8)
    };
    let m = inb(port);
    outb(port, m | (1 << bit));
}

// Call at the end of every IRQ handler
pub fn send_eoi(irq: u8) {
    if irq >= 8 {
        outb(PIC2_CMD, EOI);
    }
    outb(PIC1_CMD, EOI);
}

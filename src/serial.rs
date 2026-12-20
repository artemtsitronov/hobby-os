use crate::helpers::{inb, outb};
use core::fmt::{self, Arguments, Write};
use core::hint::spin_loop;
use spin::Mutex;

const COM1: u16 = 0x3F8;

// UART

pub struct SerialPort {
    base: u16,
}

impl SerialPort {
    pub const fn new(base: u16) -> Self {
        SerialPort { base }
    }

    pub fn init(&mut self) {
        outb(self.base + 1, 0x00); // disable all UART interrupts
        outb(self.base + 3, 0x80); // DLAB on: base+0/+1 become the divisor
        outb(self.base + 0, 0x03); // divisor low  = 3  - 38400 baud
        outb(self.base + 1, 0x00); // divisor high = 0
        outb(self.base + 3, 0x03); // DLAB off, 8 data bits, no parity, 1 stop
        outb(self.base + 2, 0xC7); // enable + clear FIFO, 14-byte threshold
        outb(self.base + 4, 0x0B); // DTR + RTS + OUT2
    }

    fn transmit_empty(&self) -> bool {
        inb(self.base + 5) & 0x20 != 0
    }

    pub fn write_byte(&mut self, byte: u8) {
        while !self.transmit_empty() {
            spin_loop();
        }
        outb(self.base, byte);
    }
}

impl Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.write_byte(b'\r');
            }
            self.write_byte(byte);
        }
        Ok(())
    }
}

// - //

pub static SERIAL1: Mutex<SerialPort> = Mutex::new(SerialPort::new(COM1));

pub fn init() {
    SERIAL1.lock().init();
}

pub fn _print(args: Arguments) {
    let _ = SERIAL1.lock().write_fmt(args);
}

#[macro_export]
macro_rules! serial_print {
    ($($a:tt)*) => {
        $crate::serial::_print(format_args!($($a)*))
    };
}

#[macro_export]
macro_rules! serial_println {
    () => {
        $crate::serial_print!("\n")
    };
    ($($a:tt)*) => {
        $crate::serial_print!("{}\n", format_args!($($a)*))
    };
}

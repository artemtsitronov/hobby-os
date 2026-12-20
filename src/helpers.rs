use core::arch::asm;

use crate::colors::Colors;
use crate::println;
use crate::text_driver::{get_bg, set_bg};

pub fn pretty_print(text: &str, color: u32) {
    let prev_color = get_bg();
    set_bg(color);
    println!("{}", text);
    if let Some(prev_color) = prev_color {
        set_bg(prev_color);
    } else {
        set_bg(Colors::BLACK)
    }
}

pub fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

pub fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        asm!("in al, dx",
            in("dx") port,
            out("al") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

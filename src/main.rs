#![no_std]
#![no_main]

use core::{arch::asm, panic::PanicInfo};
use limine::{
    BaseRevision,
    request::{FramebufferRequest, RequestsEndMarker, RequestsStartMarker},
};

mod colors;
mod font;
mod framebuffer;
mod gdt;
mod helpers;
mod idt;
mod io;
mod keyboard;
mod pic;
mod serial;
mod shell;
mod text_driver;

use colors::Colors;
use framebuffer::Framebuffer;
use helpers::pretty_print;

use gdt::init as gdt_init;
use idt::init as idt_init;
use pic::{init as pic_init, unmask};
use serial::init as serial_init;
use text_driver::{init as text_driver_init, set_bg, set_fg};

use crate::shell::Shell;

// - SO, limine searches for these statics,
// and they all have #[used] so that the compiler doesn't
// throw them away if unused.
// They also all point to a section name in the linker.

#[used]
#[unsafe(link_section = ".requests_start_marker")]
static _START: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".requests")]
static FRAMEBUFFER: FramebufferRequest = FramebufferRequest::new();

#[used]
#[unsafe(link_section = ".requests_end_marker")]
static _END: RequestsEndMarker = RequestsEndMarker::new();

// -- //

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // -> ! {}  means no return type. Didnt know that, hehe.
    serial_println!("POOR KERNEL, HE PANICKED! {}", info);
    loop {
        unsafe { asm!("hlt") }
    }
}

// -- //

fn print_test(n: u64) {
    pretty_print("  PRINT TEST  ", Colors::DARK_GRAY);
    println!("  [TEST]: Decimal - {}", n);
    println!("  [TEST]: Hex     - {:x}", n);
    println!("  [TEST]: Hex     - {:X}", n);
    println!("  [TEST]: Hex     - {:#x}", n);
    println!("  [TEST]: Binary  - {:08b}", n);
}

#[unsafe(no_mangle)]
pub extern "C" fn kmain() {
    assert!(BASE_REVISION.is_supported()); // is protocol supported?
    if let Some(response) = FRAMEBUFFER.get_response() {
        let screen = response.framebuffers().next();
        if let Some(framebuffer) = screen {
            let addr: *mut u8 = framebuffer.addr();
            let pitch: u64 = framebuffer.pitch();
            let width: u64 = framebuffer.width();
            let height: u64 = framebuffer.height();
            let framebuffer: Framebuffer = Framebuffer::new(addr, pitch, width, height);

            // -- serial
            serial_init();
            serial_println!("[INFO]: kmain reached");
            serial_println!("[TEST]: number test: {}, hex_test: {:#x}", 42, 255);

            // -- text driver
            text_driver_init(framebuffer);
            set_bg(Colors::BLACK);

            set_fg(Colors::DARK_GRAY);
            println!("{}x{} -> {} rows", width, height, height / 16);
            set_fg(Colors::WHITE);

            println!(r" _    _       _     _            ____   _____ ");
            println!(r"| |  | |     | |   | |          / __ \ / ____|");
            println!(r"| |__| | ___ | |__ | |__  _   _| |  | | (___  ");
            println!(r"|  __  |/ _ \| '_ \| '_ \| | | | |  | |\___ \ ");
            println!(r"| |  | | (_) | |_) | |_) | |_| | |__| |____) |");
            println!(r"|_|  |_|\___/|_.__/|_.__/ \__, |\____/|_____/ ");
            println!(r"                           __/ |              ");
            println!(r"Artem Tsitronov           |___/               ");
            println!("\n");

            print_test(255);
            println!();

            // -- gdt
            gdt_init();
            serial_println!("[INFO] GDT loaded");
            pretty_print("  GDT LOADED  ", Colors::DARK_GRAY);
            println!();

            // -- idt
            idt_init();
            serial_println!("[INFO] IDT loaded");
            pretty_print("  IDT LOADED  ", Colors::DARK_GRAY);
            println!();

            // println!("Forcing now an exception: division by zero");
            // unsafe { asm!("xor edx, edx", "mov eax, 1", "xor ecx, ecx", "div ecx") }

            // -- pic
            pic_init();
            serial_println!("[INFO] PIC loaded");
            pretty_print("  PIC LOADED  ", Colors::DARK_GRAY);
            println!();

            unmask(0); // timer
            unmask(1); // keyboard
            unsafe { asm!("sti") }
        }
    } else {
        panic!("FRAMEBUFFER ISN'T ALIVE! HE ISN'T BREATHING!");
    }

    let mut sh = Shell::new();
    sh.start();
    loop {
        if let Some(c) = keyboard::poll() {
            sh.on_char(c);
        }
        unsafe { asm!("hlt") }
    }
}

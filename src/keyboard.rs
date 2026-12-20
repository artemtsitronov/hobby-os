use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use crate::io::inb;
use crate::pic;

static LAST_SCANCODE: AtomicU8 = AtomicU8::new(0);
static SHIFT: AtomicBool = AtomicBool::new(false);
static CAPS: AtomicBool = AtomicBool::new(false);
static LAST_CHAR: AtomicU8 = AtomicU8::new(0);

const SCANCODES: [u8; 58] = [
    0, 0, b'1', b'2', b'3', b'4', b'5', b'6', b'7', b'8', b'9', b'0', b'-', b'=', 0x08, b'\t',
    b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p', b'[', b']', b'\n', 0, b'a', b's',
    b'd', b'f', b'g', b'h', b'j', b'k', b'l', b';', b'\'', b'`', 0, b'\\', b'z', b'x', b'c', b'v',
    b'b', b'n', b'm', b',', b'.', b'/', 0, b'*', 0, b' ',
];
const SCANCODES_SHIFT: [u8; 58] = [
    0, 0, b'!', b'@', b'#', b'$', b'%', b'^', b'&', b'*', b'(', b')', b'_', b'+', 0x08, b'\t',
    b'Q', b'W', b'E', b'R', b'T', b'Y', b'U', b'I', b'O', b'P', b'{', b'}', b'\n', 0, b'A', b'S',
    b'D', b'F', b'G', b'H', b'J', b'K', b'L', b':', b'"', b'~', 0, b'|', b'Z', b'X', b'C', b'V',
    b'B', b'N', b'M', b'<', b'>', b'?', 0, b'*', 0, b' ',
];

#[unsafe(no_mangle)]
pub extern "C" fn keyboard_handler() {
    let code = inb(0x60);
    match code {
        0x2A | 0x36 => SHIFT.store(true, Ordering::Relaxed),
        0xAA | 0xB6 => SHIFT.store(false, Ordering::Relaxed),
        0x3A => {
            CAPS.fetch_xor(true, Ordering::Relaxed);
        }
        _ if code & 0x80 == 0 => {
            let idx = code as usize;
            if let (Some(&lower), Some(&upper)) = (SCANCODES.get(idx), SCANCODES_SHIFT.get(idx)) {
                let shift = SHIFT.load(Ordering::Relaxed);
                let caps = CAPS.load(Ordering::Relaxed);
                let use_upper = if lower.is_ascii_lowercase() {
                    shift ^ caps
                } else {
                    shift
                };
                let c = if use_upper { upper } else { lower };
                if c != 0 {
                    LAST_CHAR.store(c, Ordering::Relaxed);
                }
            }
        }
        _ => {}
    }
    pic::send_eoi(1);
}

pub fn poll() -> Option<char> {
    let c = LAST_CHAR.swap(0, Ordering::Relaxed);
    if c == 0 { None } else { Some(c as char) }
}

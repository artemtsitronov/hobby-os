use core::arch::asm;
use core::sync::atomic::{AtomicU32, Ordering};

use crate::colors::Colors;
use crate::idt::ticks;
use crate::io::outb;
use crate::text_driver::{clear_screen, set_fg};
use crate::{print, println};

const NAME: &str = "dfSh";
const VERSION: &str = "0.0.1";
const MAX_LINE: usize = 128;
const MAX_ARGS: usize = 16;

// the color the user picked with `color`; prompt and errors restore it
static TEXT_COLOR: AtomicU32 = AtomicU32::new(Colors::WHITE);

// -- cmds

struct Command {
    name: &'static str,
    help: &'static str,
    run: fn(&[&str]),
}

static COMMANDS: [Command; 10] = [
    Command {
        name: "help",
        help: "list all commands",
        run: cmd_help,
    },
    Command {
        name: "clear",
        help: "clear the screen",
        run: cmd_clear,
    },
    Command {
        name: "echo",
        help: "print the arguments",
        run: cmd_echo,
    },
    Command {
        name: "ticks",
        help: "timer ticks since boot",
        run: cmd_ticks,
    },
    Command {
        name: "uptime",
        help: "time since boot",
        run: cmd_uptime,
    },
    Command {
        name: "color",
        help: "set text color: color <name>",
        run: cmd_color,
    },
    Command {
        name: "hex",
        help: "show a number: hex <number>",
        run: cmd_hex,
    },
    Command {
        name: "about",
        help: "about this OS",
        run: cmd_about,
    },
    Command {
        name: "reboot",
        help: "restart the machine",
        run: cmd_reboot,
    },
    Command {
        name: "shutdown",
        help: "power off (QEMU)",
        run: cmd_shutdown,
    },
];

fn cmd_help(_: &[&str]) {
    for c in COMMANDS.iter() {
        println!("  {:<10} {}", c.name, c.help);
    }
}

fn cmd_clear(_: &[&str]) {
    clear_screen();
}

fn cmd_echo(args: &[&str]) {
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", a);
    }
    println!();
}

fn cmd_ticks(_: &[&str]) {
    println!("{}", ticks());
}

fn cmd_uptime(_: &[&str]) {
    // the default PIT rate is about 18.2 Hz, so one tick is about 54.9 ms
    let ms = ticks() * 54_925 / 1000;
    println!("up {}.{:03} s ({} ticks)", ms / 1000, ms % 1000, ticks());
}

fn cmd_color(args: &[&str]) {
    let color = match args.first().copied() {
        Some("red") => Colors::RED,
        Some("green") => Colors::GREEN,
        Some("blue") => Colors::BLUE,
        Some("yellow") => Colors::YELLOW,
        Some("cyan") => Colors::CYAN,
        Some("magenta") => Colors::MAGENTA,
        Some("orange") => Colors::ORANGE,
        Some("gray") => Colors::GRAY,
        Some("white") => Colors::WHITE,
        _ => {
            println!("usage: color <red|green|blue|yellow|cyan|magenta|orange|gray|white>");
            return;
        }
    };
    TEXT_COLOR.store(color, Ordering::Relaxed);
    set_fg(color);
}

fn cmd_hex(args: &[&str]) {
    match args.first().and_then(|s| s.parse::<u64>().ok()) {
        Some(n) => println!("{}  =  {:#x}  =  {:#b}", n, n, n),
        None => println!("usage: hex <number>"),
    }
}

fn cmd_about(_: &[&str]) {
    println!("HobbyOS is a small kernel written in Rust by Artem Tsitronov");
    println!("It comes with dfSh, which is a minimal default shell.");
    println!("HobbyOS is named this way, because the author couldn't come with a better name");
    println!("shell: {} {}", NAME, VERSION);
}

fn cmd_reboot(_: &[&str]) {
    println!("rebooting...");
    // pulse the CPU reset line through the keyboard controller
    outb(0x64, 0xFE);
    loop {
        unsafe { asm!("cli", "hlt") }
    }
}

fn cmd_shutdown(_: &[&str]) {
    println!("shutting down...");
    // QEMU's ACPI power-off port (q35 machine)
    unsafe { asm!("out dx, ax", in("dx") 0x604u16, in("ax") 0x2000u16) };
    // not in QEMU? then just stop
    loop {
        unsafe { asm!("cli", "hlt") }
    }
}

// -- parser

fn tokenize<'a>(line: &'a str, out: &mut [&'a str; MAX_ARGS]) -> usize {
    let bytes = line.as_bytes();
    let mut n = 0;
    let mut i = 0;

    while n < MAX_ARGS {
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }

        let start;
        let end;
        if bytes[i] == b'"' {
            i += 1;
            start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            end = i;
            if i < bytes.len() {
                i += 1; // skip the closing quote
            }
        } else {
            start = i;
            while i < bytes.len() && bytes[i] != b' ' {
                i += 1;
            }
            end = i;
        }

        out[n] = &line[start..end];
        n += 1;
    }
    n
}

// -- shell

pub struct Shell {
    buf: [u8; MAX_LINE],
    len: usize,
}

impl Shell {
    pub const fn new() -> Self {
        Shell {
            buf: [0; MAX_LINE],
            len: 0,
        }
    }

    pub fn start(&self) {
        println!("{} {} - type 'help' for a list of commands", NAME, VERSION);
        self.prompt();
    }

    fn prompt(&self) {
        set_fg(Colors::DARK_GRAY);
        print!("( {} )> ", NAME);
        set_fg(TEXT_COLOR.load(Ordering::Relaxed));
    }

    pub fn on_char(&mut self, c: char) {
        match c {
            '\n' => {
                println!();
                self.execute();
                self.len = 0;
                self.prompt();
            }
            '\x08' => {
                if self.len > 0 {
                    self.len -= 1;
                    print!("\x08"); // moves the cursor back and blanks the cell
                }
            }
            c if c.is_ascii() && !c.is_ascii_control() => {
                if self.len < MAX_LINE {
                    self.buf[self.len] = c as u8;
                    self.len += 1;
                    print!("{}", c);
                }
            }
            _ => {}
        }
    }

    fn execute(&self) {
        // only printable ASCII ever enters the buffer, so this can't fail. It can't... right?
        let line = core::str::from_utf8(&self.buf[..self.len]).unwrap_or("");

        let mut words: [&str; MAX_ARGS] = [""; MAX_ARGS];
        let n = tokenize(line, &mut words);
        if n == 0 {
            return;
        }

        let name = words[0];
        let args = &words[1..n];

        match COMMANDS.iter().find(|c| c.name == name) {
            Some(cmd) => (cmd.run)(args),
            None => {
                set_fg(Colors::RED);
                println!("( {} ): command not found: {}", NAME, name);
                set_fg(TEXT_COLOR.load(Ordering::Relaxed));
            }
        }
    }
}

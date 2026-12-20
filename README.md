![Screenshot](screenshot.png)

# Hobby-OS (Artem Tsitronov)

An attempt to create a working OS in Rust.
Also a challenge to not use AI.

## Goals
- **NO VIBE-CODING**  Absolutely not! What's the point of developing, improving and learning, if it's not you to do it, but AI?
- **Learn Rust better**  I have a few serious projects, and I have experience in Rust, but feel insecure about it, I want to improve
- **"I use HobbyOS btw"**  Yes. I want to say that I created an OS. It sounds cool!!

## What have I done!?

- **I morally prepared myself to use Limine**  Of course. Of course I couldn't use the normal bootloader crate and do it the easy way! Of course I wanted to implement an obscure bootloader!
- **I used Limine**  ...okay I admit it, it was pretty fun. But why isn't there VGA though!?
- **Text Driver**  It prints, it scrolls, it colors, and that's enough for me
- **GDT and TSS**  These two sound very scary, but in fact, they are scary.
- **IDT**  Handlers! 32 CPU Exceptions! Wow! 32 ways that something could go wrong... hmm.
- **PIC**  Timer interrupt and PIC 8259
- **PS/2**  Implemented a half PlayStation2. No, im kidding, it's just the keyboard
- **dfSh**  If you couldn't tell, I suck at naming things. dfSh = DefaultShell

## Default Shell

It's minimal, has just a few commands.

- **help**  Calls the nearest mental hospital and gets you help
- **clear**  Clears.
- **echo <text>** Echoes <Text>
- **ticks**  Shows you the time ticks since boot
- **uptime**  Approximative time since boot
- **color <name>**  Colors the text
- **hex <number>**  Shows a number in hex and binary
- **about**  Abouts
- **reboot** Reboots
- **shutdown** Shutdowns (power off, if you didn't understand)

## Usage

You need
- Rust with the `x86_64-unknown-none` target
- `qemu-system-x86_64`
- OVMF
- Limine (`BOOTX64.EFI`)

Paths in the default Makefile are for Arch. Because `i use arch btw`.

```sh
make build   # builds the kernel
make run     # runs the kernel
make clean   # cleans the mess
```

## Status so far

Don't use it.

It only has a text screen, interrupts, a keyboard and a shell smaller than your-

No memory manager, filesystem, or programs.

But supporting? YES. PLEASE. I NEED THERAPY AFTER ALL THIS

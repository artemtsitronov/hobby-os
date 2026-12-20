use core::arch::asm;
use core::ptr::addr_of;

#[repr(C, packed)]
struct Tss {
    reserved1: u32,
    rsp: [u64; 3],
    reserved2: u64,
    ist: [u64; 7],
    reserved3: u64,
    reserved4: u16,
    iopb: u16,
}

impl Tss {
    const fn new(ist1: u64) -> Self {
        Tss {
            reserved1: 0,
            rsp: [0; 3],
            reserved2: 0,
            ist: [ist1, 0, 0, 0, 0, 0, 0],
            reserved3: 0,
            reserved4: 0,
            iopb: size_of::<Tss>() as u16,
        }
    }
}

const STACK_SIZE: usize = 4096 * 4;
static mut DF_STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];
static mut TSS: Tss = Tss::new(0);
static mut GDT: [u64; 5] = [0; 5];

fn init_tss() {
    let stack_top = addr_of!(DF_STACK) as u64 + STACK_SIZE as u64;

    unsafe {
        TSS = Tss::new(stack_top);
    }
}

fn tss_descriptor(base: u64, limit: u64) -> [u64; 2] {
    let low = (limit & 0xFFFF)
        | ((base & 0xFF_FFFF) << 16)
        | (0x89u64 << 40)
        | (((limit >> 16) & 0xF) << 48)
        | (((base >> 24) & 0xFF) << 56);
    let high = base >> 32;
    [low, high]
}

#[repr(C, packed)]
struct GdtPointer {
    limit: u16,
    base: u64,
}

pub fn init() {
    unsafe {
        init_tss();
        let base = addr_of!(TSS) as u64;
        let limit = size_of::<Tss>() as u64 - 1;
        let [lo, hi] = tss_descriptor(base, limit);
        GDT = [0, 0x00AF9A000000FFFF, 0x00CF92000000FFFF, lo, hi];

        let ptr = GdtPointer {
            limit: (size_of::<[u64; 5]>() - 1) as u16,
            base: addr_of!(GDT) as u64,
        };
        asm!(
            "lgdt [{ptr}]",
            "push 0x08",              // code selector
            "lea {tmp}, [rip + 2f]",
            "push {tmp}",
            "retfq",                  // far return loads CS
            "2:",
            "mov {tmp:x}, 0x10",      // data selector
            "mov ds, {tmp:x}",
            "mov es, {tmp:x}",
            "mov ss, {tmp:x}",
            "mov {tmp:x}, 0x18",      // TSS selector
            "ltr {tmp:x}",
            ptr = in(reg) &ptr,
            tmp = out(reg) _,
        );
    }
}

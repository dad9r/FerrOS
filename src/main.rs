#![no_std]
#![no_main]

use core::arch::global_asm;
use core::fmt::Write;
use core::panic::PanicInfo;
use core::sync::atomic::{AtomicBool, Ordering};

use ferros::arch::aarch64::exceptions;
use ferros::board::raspberry_pi4::{UART0_BASE, UART0_CLOCK_HZ};
use ferros::drivers::pl011::Pl011;

global_asm!(include_str!("../boot/boot.S"));

static UART_READY: AtomicBool = AtomicBool::new(false);
static FATAL_ACTIVE: AtomicBool = AtomicBool::new(false);

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    unsafe {
        exceptions::install();
    }

    let mut uart = unsafe { Pl011::new(UART0_BASE) };

    uart.init(UART0_CLOCK_HZ, 115_200)
        .expect("Invalid UART configuration");
    UART_READY.store(true, Ordering::Release);

    uart.write("FerrOS\n");
    uart.write("Bare-metal Rust is running!\n");

    unsafe {
        core::arch::asm!("udf #0");
    }

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut uart = fatal_uart();

    let _ = writeln!(uart, "\nKERNEL PANIC");
    let _ = writeln!(uart, "{}", info);

    uart.flush();
    halt();
}

fn halt() -> ! {
    loop {
        unsafe {
            core::arch::asm!("wfe", options(nostack));
        }
    }
}

fn fatal_uart() -> Pl011 {
    unsafe {
        core::arch::asm!("msr daifset, #0xf");
    }

    if FATAL_ACTIVE.swap(true, Ordering::AcqRel) {
        halt();
    }

    if !UART_READY.load(Ordering::Acquire) {
        halt();
    }

    // SAFETY: The primary core is the only active kernel
    // execution context. Normal execution will not resume,
    // and the UART has been initialized.
    unsafe { Pl011::emergency_takeover(UART0_BASE) }
}

#[no_mangle]
pub extern "C" fn exception_report(slot: u64, esr: u64, elr: u64, spsr: u64, far: u64) -> ! {
    let mut uart = fatal_uart();

    let _ = writeln!(uart, "\nKERNEL EXCEPTION");

    let _ = writeln!(uart, "Vector:   {}", slot);
    let _ = writeln!(uart, "Context:  {}", exceptions::vector_context(slot));
    let _ = writeln!(uart, "Kind:     {}", exceptions::vector_kind(slot));

    let _ = writeln!(uart, "ESR_EL3:  {:#018x} (raw)", esr);
    let _ = writeln!(uart, "ELR_EL3:  {:#018x}", elr);
    let _ = writeln!(uart, "SPSR_EL3: {:#018x}", spsr);
    let _ = writeln!(uart, "FAR_EL3:  {:#018x} (raw)", far);

    if slot & 0b11 == 0 {
        let ec = (esr >> 26) & 0x3f;
        let il = (esr >> 25) & 1;
        let iss = esr & 0x01ff_ffff;

        let _ = writeln!(uart, "EC:       {:#04x}", ec);
        let _ = writeln!(uart, "IL:       {}", il);
        let _ = writeln!(uart, "ISS:      {:#09x}", iss);
    }

    uart.flush();
    halt();
}

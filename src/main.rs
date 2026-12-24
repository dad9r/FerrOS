#![no_std]
#![no_main]

use core::arch::global_asm;
use core::fmt::Write;
use core::panic::PanicInfo;

use ferros::arch::aarch64::exceptions;
use ferros::board::raspberry_pi4::{UART0_BASE, UART0_CLOCK_HZ};
use ferros::drivers::pl011::Pl011;

global_asm!(include_str!("../boot/boot.S"));

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    unsafe {
        exceptions::install();
    }
    let mut uart = unsafe { Pl011::new(UART0_BASE) };

    uart.init(UART0_CLOCK_HZ, 115_200)
        .expect("Invalid UART configuration");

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
    // Prevent asynchronous exceptions from interrupting
    // fatal error reporting.
    unsafe {
        core::arch::asm!("msr daifset, #0xf");
    }

    // SAFETY: Only the primary core is executing kernel
    // code, and the previous execution path will never resume.
    let mut uart = unsafe { Pl011::emergency_takeover(UART0_BASE) };

    let _ = writeln!(uart, "\nKERNEL PANIC");
    let _ = writeln!(uart, "{}", info);
    uart.flush();

    loop {
        core::hint::spin_loop();
    }
}

#![no_std]
#![no_main]

mod board;
mod drivers;

use core::arch::global_asm;
use core::panic::PanicInfo;

use board::raspberry_pi4::{UART0_BASE, UART0_CLOCK_HZ};
use drivers::pl011::Pl011;

global_asm!(include_str!("../boot/boot.S"));

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let mut uart = unsafe { Pl011::new(UART0_BASE) };

    uart.init(UART0_CLOCK_HZ, 115_200)
        .expect("Invalid UART configuration");

    uart.write("FerrOS\n");
    uart.write("Bare-metal Rust is running!\n");

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

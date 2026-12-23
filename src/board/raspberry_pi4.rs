pub const UART0_BASE: usize = 0xfe20_1000;

// Verified using QEMU 10.2.1 raspi4b's device model.
// Physical Raspberry Pi clock configuration is not yet verified.
pub const UART0_CLOCK_HZ: u32 = 48_000_000;

use core::ptr::{read_volatile, write_volatile};

const DR: usize = 0x00;
const FR: usize = 0x18;
const IBRD: usize = 0x24;
const FBRD: usize = 0x28;
const LCR_H: usize = 0x2c;
const CR: usize = 0x30;
const IMSC: usize = 0x38;
const ICR: usize = 0x44;

const FR_BUSY: u32 = 1 << 3;
const FR_TXFF: u32 = 1 << 5;

const LCR_H_FEN: u32 = 1 << 4;
const LCR_H_WLEN_8: u32 = 0b11 << 5;

const CR_UARTEN: u32 = 1 << 0;
const CR_TXE: u32 = 1 << 8;
const CR_RXE: u32 = 1 << 9;

const ICR_ALL: u32 = 0x7ff;

pub struct Pl011 {
    base: usize,
}

impl Pl011 {
    /// # Safety
    ///
    /// The base address must identify a valid, accessible
    /// PL011 MMIO region. The caller must ensure exclusive
    /// control of the peripheral.
    pub const unsafe fn new(base: usize) -> Self {
        Self { base }
    }

    /// Permanently takes over the UART for fatal error reporting.
    ///
    /// # Safety
    ///
    /// The base must identify a valid, accessible PL011 MMIO region.
    /// All other execution contexts must have stopped accessing the
    /// peripheral, and the previous owner must never resume using it.
    ///
    /// The UART must already be initialized for reliable output.
    pub unsafe fn emergency_takeover(base: usize) -> Self {
        Self { base }
    }

    pub fn init(&mut self, clock_hz: u32, baud_rate: u32) -> Option<()> {
        let (integer, fractional) = baud_divisors(clock_hz, baud_rate)?;

        // Disable the UART.
        self.write_reg(CR, 0);

        // Wait for any active transmission to finish.
        while self.read_reg(FR) & FR_BUSY != 0 {
            core::hint::spin_loop();
        }

        // Flush the FIFOs by disabling them.
        self.write_reg(LCR_H, 0);

        // Disable and clear interrupts.
        self.write_reg(IMSC, 0);
        self.write_reg(ICR, ICR_ALL);

        // Configure the baud rate.
        self.write_reg(IBRD, integer);
        self.write_reg(FBRD, fractional);

        // Configure 8N1 and enable FIFOs.
        // This write also latches the baud rate divisors.
        self.write_reg(LCR_H, LCR_H_WLEN_8 | LCR_H_FEN);

        // Enable the UART, transmitter, and receiver.
        self.write_reg(CR, CR_UARTEN | CR_TXE | CR_RXE);

        Some(())
    }

    fn read_reg(&self, offset: usize) -> u32 {
        unsafe { read_volatile((self.base + offset) as *const u32) }
    }

    fn write_reg(&self, offset: usize, value: u32) {
        unsafe { write_volatile((self.base + offset) as *mut u32, value) }
    }

    pub fn putc(&mut self, byte: u8) {
        while self.read_reg(FR) & FR_TXFF != 0 {
            core::hint::spin_loop();
        }
        self.write_reg(DR, byte as u32);
    }

    pub fn flush(&mut self) {
        while self.read_reg(FR) & FR_BUSY != 0 {
            core::hint::spin_loop();
        }
    }

    pub fn write(&mut self, message: &str) {
        for byte in message.bytes() {
            self.putc(byte);
        }
    }
}

fn baud_divisors(clock_hz: u32, baud_rate: u32) -> Option<(u32, u32)> {
    if clock_hz == 0 || baud_rate == 0 {
        return None;
    }

    let clock = u64::from(clock_hz);
    let baud = u64::from(baud_rate);

    let scaled = (4 * clock + baud / 2) / baud;

    let integer = scaled >> 6;
    let fractional = scaled & 0x3f;

    if integer == 0 || integer > 0xffff {
        return None;
    }

    Some((integer as u32, fractional as u32))
}

impl core::fmt::Write for Pl011 {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write(s);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::baud_divisors;

    #[test]
    fn standard_48mhz_configuration() {
        assert_eq!(baud_divisors(48_000_000, 115_200), Some((26, 3)));
    }

    #[test]
    fn standard_3mhz_configuration() {
        assert_eq!(baud_divisors(3_000_000, 115_200), Some((1, 40)));
    }

    #[test]
    fn lower_baud_rate() {
        assert_eq!(baud_divisors(48_000_000, 9_600), Some((312, 32)));
    }

    #[test]
    fn fractional_rounding_carries_into_integer() {
        assert_eq!(baud_divisors(31_990, 1_000), Some((2, 0)));
    }

    #[test]
    fn minimum_divisor() {
        assert_eq!(baud_divisors(48_000_000, 3_000_000), Some((1, 0)));
    }

    #[test]
    fn divisor_too_small() {
        assert_eq!(baud_divisors(48_000_000, 4_000_000), None);
    }

    #[test]
    fn divisor_too_large() {
        assert_eq!(baud_divisors(48_000_000, 1), None);
    }

    #[test]
    fn zero_baud_rate() {
        assert_eq!(baud_divisors(48_000_000, 0), None);
    }

    #[test]
    fn zero_clock_frequency() {
        assert_eq!(baud_divisors(0, 115_200), None);
    }
}

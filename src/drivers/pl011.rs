use core::ptr::{read_volatile, write_volatile};

const DR: usize = 0x00;
const FR: usize = 0x18;

const FR_TXFF: u32 = 1 << 5;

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

    pub fn write(&mut self, message: &str) {
        for byte in message.bytes() {
            self.putc(byte);
        }
    }
}

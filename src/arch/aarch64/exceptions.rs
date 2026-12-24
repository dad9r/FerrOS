use core::arch::{asm, global_asm};

global_asm!(include_str!("vectors.S"));

extern "C" {
    static exception_vectors: u8;
}

/// Installs the EL3 exception vector table.
///
/// # Safety
///
/// The processor must be executing at EL3.
/// The caller must ensure the vector table is accessible
/// and appropriate for the current execution environment.
pub unsafe fn install() {
    let base = core::ptr::addr_of!(exception_vectors) as u64;

    unsafe {
        asm!(
            "msr vbar_el3, {base}",
            "isb",
            base = in(reg) base,
            options(nostack, preserves_flags),
        );
    }
}

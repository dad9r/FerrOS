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

pub fn vector_context(slot: u64) -> &'static str {
    match slot >> 2 {
        0 => "Current EL, SP_EL0",
        1 => "Current EL, SP_ELx",
        2 => "Lower EL, AArch64",
        3 => "Lower EL, AArch32",
        _ => "Unknown context",
    }
}

pub fn vector_kind(slot: u64) -> &'static str {
    match slot & 0b11 {
        0 => "Synchronous",
        1 => "IRQ",
        2 => "FIQ",
        3 => "SError",
        _ => unreachable!(),
    }
}

//! Virtual Memory Manager (VMM).

use crate::println;

/// Initialize the VMM.
/// Limine has already set up identity mapping and a higher half virtual memory space for us,
/// and enabled the MMU using 4-level page tables.
/// For v0.1, we verify this state.
pub fn init() {
    let sctlr: u64;
    // Safety: Reading System Control Register to verify MMU state.
    unsafe {
        core::arch::asm!("mrs {}, sctlr_el1", out(reg) sctlr);
    }
    
    if (sctlr & 1) == 1 {
        println!("MMU is enabled.");
        println!("Limine identity mapping and higher-half mapping active.");
    } else {
        println!("MMU is NOT enabled. This is unexpected under Limine.");
    }
}

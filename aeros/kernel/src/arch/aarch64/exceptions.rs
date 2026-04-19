//! AArch64 exception handling.

use core::arch::asm;
use crate::println;

/// Initialize exception handling by setting up the Vector Base Address Register (VBAR_EL1).
pub fn init() {
    // Safety: we are configuring the CPU's exception vector table, an essential privileged operation.
    unsafe {
        asm!(
            "adr x0, vectors",
            "msr vbar_el1, x0",
            "isb",
            out("x0") _
        );
    }
}

// Global exception vector table, aligned to 2048 bytes as required by AArch64.
core::arch::global_asm!(r#"
.align 11
.global vectors
vectors:
    // Current EL with SP0
    .align 7; b sync_handler
    .align 7; b irq_handler
    .align 7; b fiq_handler
    .align 7; b serror_handler

    // Current EL with SPx
    .align 7; b sync_handler
    .align 7; b irq_handler
    .align 7; b fiq_handler
    .align 7; b serror_handler

    // Lower EL using AArch64
    .align 7; b sync_handler
    .align 7; b irq_handler
    .align 7; b fiq_handler
    .align 7; b serror_handler

    // Lower EL using AArch32
    .align 7; b sync_handler
    .align 7; b irq_handler
    .align 7; b fiq_handler
    .align 7; b serror_handler
"#);

#[no_mangle]
extern "C" fn sync_handler() -> ! {
    dump_registers_and_halt("Synchronous Exception");
}

#[no_mangle]
extern "C" fn irq_handler() -> ! {
    dump_registers_and_halt("IRQ");
}

#[no_mangle]
extern "C" fn fiq_handler() -> ! {
    dump_registers_and_halt("FIQ");
}

#[no_mangle]
extern "C" fn serror_handler() -> ! {
    dump_registers_and_halt("SError");
}

fn dump_registers_and_halt(err_type: &str) -> ! {
    println!("\n*** UNHANDLED EXCEPTION: {} ***", err_type);
    
    let elr: u64;
    let esr: u64;
    let far: u64;
    
    // Safety: Reading exception syndrome, link, and fault address registers.
    unsafe {
        asm!("mrs {}, elr_el1", out(reg) elr);
        asm!("mrs {}, esr_el1", out(reg) esr);
        asm!("mrs {}, far_el1", out(reg) far);
    }
    
    println!("ELR_EL1 (Exception Link Register): 0x{:016x}", elr);
    println!("ESR_EL1 (Exception Syndrome Register): 0x{:016x}", esr);
    println!("FAR_EL1 (Fault Address Register): 0x{:016x}", far);
    
    println!("\nSystem halted.");
    loop {
        // Safety: safe to halt.
        unsafe { core::arch::asm!("wfe"); }
    }
}

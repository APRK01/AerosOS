//! Panic handler core implementation.

use core::panic::PanicInfo;
use crate::println;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("\n=================================");
    println!("KERNEL PANIC!");
    if let Some(location) = info.location() {
        println!("Location: {}:{}", location.file(), location.line());
    }
    if let Some(msg) = info.message() {
        println!("Message: {:?}", msg);
    }
    println!("=================================\n");
    println!("System halted.");

    loop {
        // Safety: `wfe` (wait for event) is safe and just halts the CPU to save power.
        unsafe {
            core::arch::asm!("wfe", options(nomem, nostack, preserves_flags));
        }
    }
}

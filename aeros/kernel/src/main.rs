#![no_std]
#![no_main]
#![feature(panic_info_message)]


mod panic;
pub mod uart;
pub mod arch;
pub mod memory;
pub mod scheduler;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Print the boot banner immediately to UART
    println!("========================================");
    println!("     _                        ____   ___  ");
    println!("    / \\   ___ _ __ ___  ___  / __ \\ / __| ");
    println!("   / _ \\ / _ \\ '__/ _ \\/ __|/ / _` |\\__ \\ ");
    println!("  / ___ \\  __/ | | (_) \\__ \\ | (_| |___) |");
    println!(" /_/   \\_\\___|_|  \\___/|___/\\ \\__,_|____/ ");
    println!("                             \\____/       ");
    println!("========================================");
    println!("AerosOS version 0.1 booting on AArch64...\n");

    // Initialize exception handling
    arch::aarch64::exceptions::init();
    println!("[OK] Exception handlers initialized.");

    // Initialize physical memory
    memory::pmm::init();
    println!("[OK] Physical Memory Manager initialized.");

    // Initialize virtual memory
    memory::vmm::init();
    println!("[OK] Virtual Memory Manager initialized.");

    // Initialize heap
    memory::init_heap();
    println!("[OK] Basic heap initialized.");

    // Initialize scheduler and add test tasks
    scheduler::init();
    println!("[OK] Scheduler initialized with test tasks.");

    println!("\nAerosOS v0.1 — all systems nominal. Welcome to Aeros.");

    // Start scheduling
    scheduler::start();

    // We should never reach here since scheduler::start() loops infinitely
    loop {
        // Safety: safe to halt
        unsafe { core::arch::asm!("wfe"); }
    }
}

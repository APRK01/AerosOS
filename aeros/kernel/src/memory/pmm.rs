//! Physical Memory Manager (PMM).

use crate::println;
use crate::arch::aarch64::boot::MEMORY_MAP_REQUEST;
use limine::memory_map::EntryType;

/// Initialize the PMM using Limine's memory map.
pub fn init() {
    let memmap = MEMORY_MAP_REQUEST.get_response().expect("No memory map provided by Limine");
    
    let mut total_usable: u64 = 0;
    
    for entry in memmap.entries() {
        if entry.entry_type == EntryType::USABLE {
            total_usable += entry.length;
        }
    }
    
    println!("Total usable RAM detected: {} MB", total_usable / (1024 * 1024));
    
    // In a full implementation, we would initialize a bitmap here.
    // For v0.1, simply enumerating and validating usable RAM is sufficient 
    // to prove the environment provides memory, and we use a static heap.
}

/// Allocate a physical frame (Stub)
pub fn alloc_frame() -> Option<u64> {
    None // Stub for v0.1
}

/// Free a physical frame (Stub)
pub fn free_frame(_addr: u64) {
    // Stub for v0.1
}

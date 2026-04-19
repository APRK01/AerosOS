//! Memory management subsystem.

pub mod pmm;
pub mod vmm;

use linked_list_allocator::LockedHeap;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

/// A small basic heap for demonstration.
const HEAP_SIZE: usize = 128 * 1024; // 128 KiB
static mut HEAP: [u8; HEAP_SIZE] = [0; HEAP_SIZE];

/// Initialize the basic bump/linked list allocator.
pub fn init_heap() {
    // Safety: The heap initialization is safe as long as it's only called once.
    // The static mut HEAP is uniquely borrowed and immediately given to the allocator.
    unsafe {
        ALLOCATOR.lock().init(HEAP.as_mut_ptr(), HEAP_SIZE);
    }
}

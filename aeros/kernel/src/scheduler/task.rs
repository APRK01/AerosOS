//! Task structures and context switching.

/// Architecture-specific CPU context.
/// AArch64 ABI requires preserving x19 to x30 (Link Register) and SP.
#[derive(Debug, Default, Clone, Copy)]
#[repr(C)]
pub struct Context {
    x19: u64,
    x20: u64,
    x21: u64,
    x22: u64,
    x23: u64,
    x24: u64,
    x25: u64,
    x26: u64,
    x27: u64,
    x28: u64,
    x29: u64, // Frame pointer
    x30: u64, // Link register (holds return address)
    sp: u64,  // Stack pointer
}

/// A basic task.
#[derive(Debug)]
pub struct Task {
    pub id: u64,
    pub context: Context,
    stack: [u8; 8192], // 8 KiB stack
}

impl Task {
    pub fn new(id: u64, entry_point: fn()) -> Self {
        let mut task = Self {
            id,
            context: Context::default(),
            stack: [0; 8192],
        };

        // Align SP to 16 bytes.
        let sp = (task.stack.as_ptr() as u64 + 8192) & !0xF;
        
        task.context.sp = sp;
        task.context.x30 = entry_point as u64; // Return address points to the start of the fn

        task
    }
}

/// Context switch routine.
/// Note: Real context switches save current state, load next state.
#[no_mangle]
pub unsafe extern "C" fn switch_context(current: *mut Task, next: *mut Task) {
    core::arch::asm!(
        "mov x9, sp",
        "stp x19, x20, [x0, #8]",     // Task offset to Context is 8 bytes due to `id: u64`
        "stp x21, x22, [x0, #24]",
        "stp x23, x24, [x0, #40]",
        "stp x25, x26, [x0, #56]",
        "stp x27, x28, [x0, #72]",
        "stp x29, x30, [x0, #88]",
        "str x9, [x0, #104]",         // Save SP
        
        "ldp x19, x20, [x1, #8]",     // Load from next
        "ldp x21, x22, [x1, #24]",
        "ldp x23, x24, [x1, #40]",
        "ldp x25, x26, [x1, #56]",
        "ldp x27, x28, [x1, #72]",
        "ldp x29, x30, [x1, #88]",
        "ldr x9, [x1, #104]",         // Load SP
        "mov sp, x9",
        
        "ret",                        // Return to x30 of the next task
        in("x0") current,
        in("x1") next,
        clobber_abi("C"),             // The platform ABI clobbers x0-x18
    );
}

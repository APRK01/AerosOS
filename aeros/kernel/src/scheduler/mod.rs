//! Basic Task Scheduler.

pub mod task;

use alloc::vec::Vec;
use crate::println;
use spin::Mutex;

extern crate alloc;

lazy_static::lazy_static! {
    static ref SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler::new());
}

struct Scheduler {
    tasks: Vec<task::Task>,
    current_task: usize,
}

impl Scheduler {
    const fn new() -> Self {
        Self {
            tasks: Vec::new(),
            current_task: 0,
        }
    }
}

pub fn init() {
    let mut sched = SCHEDULER.lock();
    
    // Add task 1
    sched.tasks.push(task::Task::new(1, task1_entry));
    // Add task 2
    sched.tasks.push(task::Task::new(2, task2_entry));
}

pub fn start() {
    println!("Starting scheduler...");
    loop {
        // Simple round-robin delay loop
        for _ in 0..10_000_000 {
            // Safety: CPU pause
            unsafe { core::arch::asm!("nop"); }
        }
        
        let mut sched = SCHEDULER.lock();
        let current = sched.current_task;
        sched.current_task = (current + 1) % sched.tasks.len();
        let next = sched.current_task;
        
        let ptr_current = &mut sched.tasks[current] as *mut _;
        let ptr_next = &mut sched.tasks[next] as *mut _;
        
        // Drop the lock before context switch
        drop(sched);
        
        // Safety: We switch context between two strictly allocated tasks.
        unsafe {
            task::switch_context(ptr_current, ptr_next);
        }
    }
}

fn task1_entry() {
    loop {
        println!("Task 1 running...");
        // Yield implicitly via timer/scheduler interrupt in full OS
        // For v0.1 without timer interrupts, we mock switch via loop count.
        for _ in 0..5_000_000 {
            unsafe { core::arch::asm!("nop"); }
        }
        // Yield manually for cooperative multi-task testing
        yield_cpu();
    }
}

fn task2_entry() {
    loop {
        println!("Task 2 running...");
        for _ in 0..5_000_000 {
            unsafe { core::arch::asm!("nop"); }
        }
        // Yield manually for cooperative multi-task testing
        yield_cpu();
    }
}

pub fn yield_cpu() {
    let mut sched = SCHEDULER.lock();
    let current = sched.current_task;
    sched.current_task = (current + 1) % sched.tasks.len();
    let next = sched.current_task;
    
    let ptr_current = &mut sched.tasks[current] as *mut _;
    let ptr_next = &mut sched.tasks[next] as *mut _;
    
    drop(sched);
    unsafe {
        task::switch_context(ptr_current, ptr_next);
    }
}

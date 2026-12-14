// Lesson section 1: Box: an owning pointer with one special power
// A logging global allocator shows when the Box's heap block is freed after `let s = *b;`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, Ordering};

static BOX_FREED: AtomicBool = AtomicBool::new(false);

struct Logging;

unsafe impl GlobalAlloc for Logging {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwards the caller's contract to the system allocator.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // The Box<String> block has exactly the layout of a String.
        if layout == Layout::new::<String>() {
            BOX_FREED.store(true, Ordering::SeqCst);
        }
        // SAFETY: forwards the caller's contract to the system allocator.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Logging = Logging;

fn main() {
    {
        let b = Box::new(String::from("heap"));
        let s: String = *b; // moves the String out of the box
        println!("after the move: box block freed = {}", BOX_FREED.load(Ordering::SeqCst));
        println!("{s}");
    } // s drops, then b frees its (now empty) heap block
    println!("after the scope: box block freed = {}", BOX_FREED.load(Ordering::SeqCst));
}

// expect-stdout:
// after the move: box block freed = false
// heap
// after the scope: box block freed = true

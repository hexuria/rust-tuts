// Lesson section 7: #[global_allocator] and GlobalAlloc
// A global allocator that counts calls and forwards them to the system allocator.
// The counts are deterministic here because nothing else runs or prints
// between the two loads (println! allocates its stdout buffer on first use).
use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static REALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every method forwards to System, which upholds the GlobalAlloc contract;
// counting has no effect on the memory handed out.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REALLOCS.fetch_add(1, Relaxed);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// A fixed buffer that implements fmt::Write, as in section 5.
struct StackBuf {
    bytes: [u8; 32],
    len: usize,
}

impl Write for StackBuf {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        let dest = self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?;
        dest.copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// Run `f` and return how many alloc and realloc calls it made.
fn count<R>(f: impl FnOnce() -> R) -> (usize, usize) {
    let (a, r) = (ALLOCS.load(Relaxed), REALLOCS.load(Relaxed));
    let result = f();
    let counts = (ALLOCS.load(Relaxed) - a, REALLOCS.load(Relaxed) - r);
    drop(result);
    counts
}

fn main() {
    println!("Vec::new:          {:?}", count(Vec::<u64>::new));
    println!("with_capacity(4):  {:?}", count(|| Vec::<u64>::with_capacity(4)));
    println!("Box::new(5u8):     {:?}", count(|| Box::new(5u8)));
    let port = 8080;
    println!("format!:           {:?}", count(|| format!("port {port}")));
    println!(
        "write! to [u8; 32]: {:?}",
        count(|| {
            let mut buf = StackBuf { bytes: [0; 32], len: 0 };
            write!(buf, "port {port}").unwrap();
            buf.len
        })
    );
}

// expect-stdout:
// Vec::new:          (0, 0)
// with_capacity(4):  (1, 0)
// Box::new(5u8):     (1, 0)
// format!:           (1, 0)
// write! to [u8; 32]: (0, 0)

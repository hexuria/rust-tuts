// Lesson section 3: Opting in and out

use std::marker::PhantomData;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

// Auto traits: all fields Send + Sync, so the struct is too.
struct Config {
    name: String,
    retries: u32,
}

// Opt out of both by holding a marker that is neither.
struct ThreadBound {
    id: u32,
    _not_send_sync: PhantomData<*const ()>,
}

// A raw-pointer wrapper we promise is fine to move.
struct SendPtr(*mut u8);
// SAFETY: in this program the pointee is only touched by one thread at a time.
unsafe impl Send for SendPtr {}

fn main() {
    assert_send::<Config>();
    assert_sync::<Config>();
    assert_send::<SendPtr>();
    let c = Config { name: "x".into(), retries: 3 };
    let t = ThreadBound { id: 1, _not_send_sync: PhantomData };
    let mut byte = 0u8;
    let p = SendPtr(&mut byte);
    std::thread::spawn(move || {
        let p = p; // move the whole wrapper, not just the field
        // SAFETY: `byte` outlives this thread because we join below,
        // and main does not touch it until then.
        unsafe { *p.0 = 42 };
    })
    .join()
    .unwrap();
    assert_eq!(byte, 42);
    println!("{} {} {} {byte}", c.name, c.retries, t.id);
}

// expect-stdout:
// x 3 1 42

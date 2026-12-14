// Primer: Panic payloads: catch, carry, resume
// expect-stdout:
// literal: Some("plain literal")
// formatted: Some("n = 7")
// resumed: Some("plain literal")
use std::any::Any;
use std::panic::{self, AssertUnwindSafe};

fn main() {
    panic::set_hook(Box::new(|_| {})); // silence the default "panicked at" message

    // The payload is a Box<dyn Any + Send>; its concrete type depends on panic!'s form.
    let a: Box<dyn Any + Send> = panic::catch_unwind(|| panic!("plain literal")).unwrap_err();
    let n = 7;
    let b = panic::catch_unwind(|| panic!("n = {n}")).unwrap_err();
    println!("literal: {:?}", a.downcast_ref::<&str>()); // literal: Some("plain literal")
    println!("formatted: {:?}", b.downcast_ref::<String>()); // formatted: Some("n = 7")

    // resume_unwind re-raises a stored payload unchanged (and skips the hook).
    // A Box<dyn Any + Send> is not UnwindSafe, hence AssertUnwindSafe.
    let again = panic::catch_unwind(AssertUnwindSafe(|| panic::resume_unwind(a))).unwrap_err();
    println!("resumed: {:?}", again.downcast_ref::<&str>()); // resumed: Some("plain literal")
}

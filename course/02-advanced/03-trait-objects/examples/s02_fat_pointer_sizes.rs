// Lesson section 2: Unsized types and fat pointers

use std::fmt::Debug;
use std::mem::size_of;
use std::rc::Rc;

fn main() {
    assert_eq!(size_of::<&u64>(), 8);                  // thin: just an address
    assert_eq!(size_of::<&dyn Debug>(), 16);           // address + vtable pointer
    assert_eq!(size_of::<Box<dyn Debug>>(), 16);       // same for Box
    assert_eq!(size_of::<Rc<dyn Debug>>(), 16);        // and for Rc
    assert_eq!(size_of::<*const dyn Debug>(), 16);     // and raw pointers
    assert_eq!(size_of::<&[u64]>(), 16);               // address + length
    assert_eq!(size_of::<&str>(), 16);                 // address + length
    assert_eq!(size_of::<Option<Box<dyn Debug>>>(), 16); // niche: null means None
}

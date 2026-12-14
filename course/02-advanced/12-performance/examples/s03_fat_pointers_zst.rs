// Lesson section 3: Enums, niches, fat pointers and zero-sized types

use std::fmt::Debug;
use std::marker::PhantomData;

#[derive(Clone)]
struct Marker;

fn main() {
    println!("&u8            {}", size_of::<&u8>());
    println!("&[u8]          {}", size_of::<&[u8]>());
    println!("&str           {}", size_of::<&str>());
    println!("&dyn Debug     {}", size_of::<&dyn Debug>());
    println!("*const [u8]    {}", size_of::<*const [u8]>());
    println!("Box<dyn Fn()>  {}", size_of::<Box<dyn Fn()>>());

    println!("()             {}", size_of::<()>());
    println!("Marker         {}", size_of::<Marker>());
    println!("PhantomData<String> {}", size_of::<PhantomData<String>>());
    println!("[u64; 0]       {} (align {})", size_of::<[u64; 0]>(), align_of::<[u64; 0]>());

    let markers = vec![Marker; 1_000_000]; // no heap allocation at all
    println!("{} {}", markers.len(), markers.capacity() == usize::MAX);
}

// expect-stdout:
// &u8            8
// &[u8]          16
// &str           16
// &dyn Debug     16
// *const [u8]    16
// Box<dyn Fn()>  16
// ()             0
// Marker         0
// PhantomData<String> 0
// [u64; 0]       0 (align 8)
// 1000000 true

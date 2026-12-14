// Lesson section 4: Allocation: Vec, String and boxed slices

// Short strings live inside the value; long ones go to the heap.
enum SmallStr {
    Inline { len: u8, buf: [u8; 22] },
    Heap(Box<str>),
}

impl SmallStr {
    fn new(s: &str) -> SmallStr {
        if s.len() <= 22 {
            let mut buf = [0u8; 22];
            buf[..s.len()].copy_from_slice(s.as_bytes());
            SmallStr::Inline { len: s.len() as u8, buf }
        } else {
            SmallStr::Heap(s.into())
        }
    }

    fn as_str(&self) -> &str {
        match self {
            // Only valid UTF-8 from a &str is ever copied in.
            SmallStr::Inline { len, buf } => std::str::from_utf8(&buf[..*len as usize]).unwrap(),
            SmallStr::Heap(s) => s,
        }
    }

    fn is_inline(&self) -> bool {
        matches!(self, SmallStr::Inline { .. })
    }
}

fn main() {
    println!("{}", size_of::<SmallStr>());
    for s in ["ferris", "a string that is longer than twenty-two bytes"] {
        let small = SmallStr::new(s);
        println!("{} {}", small.is_inline(), small.as_str());
    }
}

// expect-stdout:
// 24
// true ferris
// false a string that is longer than twenty-two bytes

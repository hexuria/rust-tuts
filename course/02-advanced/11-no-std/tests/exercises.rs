use advanced_11_no_std::exercises::*;
use std::alloc::{GlobalAlloc, Layout};
use std::collections::HashSet;
use std::fmt::Write;

// Exercise 1
#[test]
fn ex1_digits() {
    let mut buf = [0u8; 10];
    assert_eq!(u32_to_str(4096, &mut buf), Some("4096"));
    assert_eq!(&buf[..4], b"4096");
    assert_eq!(u32_to_str(0, &mut buf), Some("0"));
    assert_eq!(u32_to_str(7, &mut buf), Some("7"));
    assert_eq!(u32_to_str(10, &mut buf), Some("10"));
    assert_eq!(u32_to_str(u32::MAX, &mut buf), Some("4294967295"));
}

#[test]
fn ex1_matches_display() {
    let mut buf = [0u8; 10];
    for n in [1, 9, 99, 100, 101, 65_535, 1_000_000, 123_456_789] {
        assert_eq!(u32_to_str(n, &mut buf), Some(n.to_string().as_str()));
    }
}

#[test]
fn ex1_too_short() {
    assert_eq!(u32_to_str(12345, &mut [0u8; 4]), None);
    assert_eq!(u32_to_str(0, &mut []), None);
    assert_eq!(u32_to_str(12345, &mut [0u8; 5]), Some("12345"));
}

// Exercise 2
#[test]
fn ex2_push_pop_slice() {
    let mut v: StackVec<i32, 3> = StackVec::new();
    assert!(v.is_empty());
    assert_eq!(v.as_slice(), &[] as &[i32]);
    assert_eq!(v.push(1), Ok(()));
    assert_eq!(v.push(2), Ok(()));
    assert_eq!(v.as_slice(), &[1, 2]);
    assert_eq!(v.len(), 2);
    assert_eq!(v.pop(), Some(2));
    assert_eq!(v.pop(), Some(1));
    assert_eq!(v.pop(), None);
    assert!(v.is_empty());
}

#[test]
fn ex2_full_gives_value_back() {
    let mut v: StackVec<char, 2> = StackVec::default();
    assert_eq!(v.push('a'), Ok(()));
    assert_eq!(v.push('b'), Ok(()));
    assert_eq!(v.push('c'), Err('c'));
    assert_eq!(v.as_slice(), &['a', 'b']);
    assert_eq!(v.pop(), Some('b'));
    assert_eq!(v.push('d'), Ok(()));
    assert_eq!(v.as_slice(), &['a', 'd']);
}

#[test]
fn ex2_zero_capacity() {
    let mut v: StackVec<u8, 0> = StackVec::new();
    assert_eq!(v.push(1), Err(1));
    assert_eq!(v.pop(), None);
}

// Exercise 3
#[test]
fn ex3_write_formats() {
    let mut s = FixedString::<16>::new();
    assert!(s.is_empty());
    assert_eq!(s.as_str(), "");
    write!(s, "{}-{}", 12, 34).unwrap();
    assert_eq!(s.as_str(), "12-34");
    assert_eq!(s.len(), 5);
    s.clear();
    write!(s, "{:>4}|", 7).unwrap();
    assert_eq!(s.as_str(), "   7|");
}

#[test]
fn ex3_exactly_full() {
    let mut s = FixedString::<4>::new();
    assert!(s.write_str("abcd").is_ok());
    assert_eq!(s.as_str(), "abcd");
    assert!(s.write_str("").is_ok());
    assert!(s.write_str("e").is_err());
    assert_eq!(s.as_str(), "abcd");
}

#[test]
fn ex3_overflow_keeps_whole_chunks() {
    let mut s = FixedString::<4>::new();
    // Variables, not literals: rustc folds literal arguments into the format
    // string, which would turn this into a single write_str("abcde").
    let (first, second) = ("ab", "cde");
    assert!(write!(s, "{first}{second}").is_err());
    assert_eq!(s.as_str(), "ab");
    // A multi-byte char never gets cut in half.
    let mut t = FixedString::<3>::new();
    assert!(t.write_str("a").is_ok());
    assert!(t.write_str("é€").is_err()); // 2 + 3 bytes
    assert!(t.write_str("é").is_ok());
    assert_eq!(t.as_str(), "aé");
}

// Exercise 4
fn pairs(v: &[(&str, usize)]) -> Vec<(String, usize)> {
    v.iter().map(|&(w, n)| (w.to_string(), n)).collect()
}

#[test]
fn ex4_counts_and_orders() {
    let text = "the cat and the hat. The END, and the cat!";
    assert_eq!(
        top_words(text, 3),
        pairs(&[("the", 4), ("and", 2), ("cat", 2)])
    );
}

#[test]
fn ex4_ties_are_alphabetical() {
    assert_eq!(
        top_words("b a c b a c d", 10),
        pairs(&[("a", 2), ("b", 2), ("c", 2), ("d", 1)])
    );
}

#[test]
fn ex4_edge_cases() {
    assert_eq!(top_words("", 5), vec![]);
    assert_eq!(top_words("... !!! --", 5), vec![]);
    assert_eq!(top_words("one two", 0), vec![]);
    assert_eq!(
        top_words("\"Hello,\" HELLO hello", 1),
        pairs(&[("hello", 3)])
    );
}

// Exercise 5
#[test]
fn ex5_aligned_and_in_bounds() {
    let arena = BumpArena::<256>::new();
    let one = Layout::from_size_align(1, 1).unwrap();
    let eight = Layout::from_size_align(8, 8).unwrap();
    let wide = Layout::from_size_align(16, 32).unwrap();
    unsafe {
        let a = arena.alloc(one);
        let b = arena.alloc(eight);
        let c = arena.alloc(wide);
        for p in [a, b, c] {
            assert!(!p.is_null());
        }
        assert_eq!(b.addr() % 8, 0);
        assert_eq!(c.addr() % 32, 0);
        assert!(b.addr() > a.addr());
        assert!(c.addr() >= b.addr() + 8);
        // The memory is usable.
        b.cast::<u64>().write(0xDEAD_BEEF);
        assert_eq!(b.cast::<u64>().read(), 0xDEAD_BEEF);
        arena.dealloc(a, one);
    }
    assert!(arena.used() >= 1 + 8 + 16);
    assert!(arena.used() <= 256);
}

#[test]
fn ex5_null_when_full() {
    let arena = BumpArena::<64>::new();
    let block = Layout::from_size_align(16, 1).unwrap();
    unsafe {
        for _ in 0..4 {
            assert!(!arena.alloc(block).is_null());
        }
        assert!(arena.alloc(block).is_null());
        assert!(
            arena
                .alloc(Layout::from_size_align(1, 1).unwrap())
                .is_null()
        );
    }
    assert_eq!(arena.used(), 64);
    let small = BumpArena::<8>::new();
    unsafe {
        assert!(
            small
                .alloc(Layout::from_size_align(9, 1).unwrap())
                .is_null()
        );
    }
    assert_eq!(small.used(), 0);
}

#[test]
fn ex5_threads_get_disjoint_blocks() {
    let arena = BumpArena::<1024>::new();
    let layout = Layout::from_size_align(8, 8).unwrap();
    let addrs: Vec<usize> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|_| {
                s.spawn(|| {
                    (0..8)
                        .map(|_| unsafe { arena.alloc(layout) }.addr())
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    assert_eq!(addrs.len(), 64);
    assert!(addrs.iter().all(|&a| a != 0 && a % 8 == 0));
    let unique: HashSet<usize> = addrs.iter().copied().collect();
    assert_eq!(unique.len(), 64, "two threads got the same block");
    let mut sorted = addrs.clone();
    sorted.sort();
    assert!(
        sorted.windows(2).all(|w| w[1] - w[0] >= 8),
        "blocks overlap"
    );
}

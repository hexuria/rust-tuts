use advanced_12_performance::exercises::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::mem::size_of;

// A counting allocator, as in lesson section 5. The count is per thread,
// because the test harness runs tests on several threads at once.
struct Counting;

thread_local! {
    static ALLOCS: Cell<usize> = const { Cell::new(0) };
}

fn bump() {
    let _ = ALLOCS.try_with(|n| n.set(n.get() + 1));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        bump();
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        bump();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Allocations (including reallocations) made by `f` on this thread.
fn allocations<T>(f: impl FnOnce() -> T) -> (usize, T) {
    let before = ALLOCS.with(Cell::get);
    let out = f();
    (ALLOCS.with(Cell::get) - before, out)
}

// Exercise 1
#[test]
fn ex1_u8_u32_u16() {
    assert_eq!(repr_c_layout(&[(1, 1), (4, 4), (2, 2)]), (12, 4));
}

#[test]
fn ex1_trailing_padding() {
    // u64, u8: 9 bytes of data, rounded up to 16.
    assert_eq!(repr_c_layout(&[(8, 8), (1, 1)]), (16, 8));
    // [u8; 3], u16: offset 4 for the u16, size 6.
    assert_eq!(repr_c_layout(&[(3, 1), (2, 2)]), (6, 2));
}

#[test]
fn ex1_edge_cases() {
    assert_eq!(repr_c_layout(&[]), (0, 1));
    assert_eq!(repr_c_layout(&[(0, 8)]), (0, 8));
    assert_eq!(repr_c_layout(&[(1, 1)]), (1, 1));
    assert_eq!(repr_c_layout(&[(16, 16), (1, 1)]), (32, 16));
}

#[test]
fn ex1_matches_the_compiler() {
    #[allow(dead_code)]
    #[repr(C)]
    struct S {
        a: u8,
        b: u64,
        c: u8,
        d: u32,
    }
    assert_eq!(
        repr_c_layout(&[(1, 1), (8, 8), (1, 1), (4, 4)]),
        (size_of::<S>(), std::mem::align_of::<S>())
    );
}

// Exercise 2
#[test]
fn ex2_reorders() {
    assert_eq!(optimal_layout(&[(1, 1), (4, 4), (2, 2)]), (8, 4));
    assert_eq!(optimal_layout(&[(1, 1), (8, 8), (1, 1), (4, 4)]), (16, 8));
}

#[test]
fn ex2_trailing_padding_stays() {
    // 9 bytes of data with 8-byte alignment cannot be smaller than 16.
    assert_eq!(optimal_layout(&[(1, 1), (8, 8)]), (16, 8));
    assert_eq!(optimal_layout(&[]), (0, 1));
}

#[test]
fn ex2_matches_the_compiler() {
    #[allow(dead_code)]
    struct R {
        a: u8,
        b: u64,
        c: u16,
        d: u8,
        e: u32,
    }
    let fields = [(1, 1), (8, 8), (2, 2), (1, 1), (4, 4)];
    assert_eq!(optimal_layout(&fields), (size_of::<R>(), 8));
    assert_eq!(repr_c_layout(&fields), (24, 8));
}

#[test]
fn ex2_does_not_lose_fields() {
    // Arrays: size is a multiple of align but not equal to it.
    let fields = [(2, 2), (12, 4), (1, 1), (16, 8)];
    let (size, align) = optimal_layout(&fields);
    assert_eq!((size, align), (32, 8));
}

// Exercise 3
#[test]
fn ex3_event_is_small() {
    assert!(
        size_of::<Event>() <= 16,
        "Event is {} bytes",
        size_of::<Event>()
    );
    assert!(size_of::<Option<Event>>() <= 16);
}

#[test]
fn ex3_byte_len() {
    assert_eq!(Event::key('a').byte_len(), 1);
    assert_eq!(Event::key('é').byte_len(), 2);
    assert_eq!(Event::key('🦀').byte_len(), 4);
    assert_eq!(Event::resize(80, 24).byte_len(), 4);
    assert_eq!(Event::frame([7; 1024]).byte_len(), 1024);
}

#[test]
fn ex3_vec_of_events_stays_compact() {
    let events: Vec<Event> = (0..100).map(|i| Event::resize(i, i)).collect();
    assert_eq!(events.iter().map(Event::byte_len).sum::<usize>(), 400);
    assert!(events.capacity() * size_of::<Event>() <= 1600);
}

// Exercise 4
fn sample() -> Vec<Particle> {
    vec![
        Particle {
            pos: [0.0, 0.0, 0.0],
            vel: [1.0, 2.0, 3.0],
            mass: 2.0,
            alive: true,
        },
        Particle {
            pos: [10.0, 10.0, 10.0],
            vel: [1.0, 1.0, 1.0],
            mass: 5.0,
            alive: false,
        },
        Particle {
            pos: [-1.0, 0.5, 2.0],
            vel: [0.0, -1.0, 0.5],
            mass: 0.5,
            alive: true,
        },
    ]
}

#[test]
fn ex4_round_trip() {
    let aos = sample();
    let soa = Particles::from_aos(&aos);
    assert_eq!(soa.len(), 3);
    assert!(!soa.is_empty());
    assert_eq!(soa.mass, vec![2.0, 5.0, 0.5]);
    assert_eq!(soa.alive, vec![true, false, true]);
    for (i, p) in aos.iter().enumerate() {
        assert_eq!(soa.get(i), Some(*p));
    }
    assert_eq!(soa.get(3), None);
}

#[test]
fn ex4_empty() {
    let soa = Particles::from_aos(&[]);
    assert!(soa.is_empty());
    assert_eq!(soa.len(), 0);
    assert_eq!(soa.alive_mass(), 0.0);
    assert_eq!(soa, Particles::default());
}

#[test]
fn ex4_alive_mass() {
    let soa = Particles::from_aos(&sample());
    assert_eq!(soa.alive_mass(), 2.5);
}

#[test]
fn ex4_step_moves_only_live_particles() {
    let mut soa = Particles::from_aos(&sample());
    soa.step(2.0);
    assert_eq!(
        soa.pos,
        vec![[2.0, 4.0, 6.0], [10.0, 10.0, 10.0], [-1.0, -1.5, 3.0]]
    );
    assert_eq!(soa.vel[0], [1.0, 2.0, 3.0]);
}

#[test]
fn ex4_from_aos_allocates_each_column_once() {
    let aos: Vec<Particle> = (0..1000)
        .map(|i| Particle {
            pos: [i as f32; 3],
            vel: [0.0; 3],
            mass: 1.0,
            alive: i % 2 == 0,
        })
        .collect();
    let (n, soa) = allocations(|| Particles::from_aos(&aos));
    assert_eq!(n, 4, "expected one allocation per column, got {n}");
    assert_eq!(soa.alive_mass(), 500.0);
}

// Exercise 5
#[test]
fn ex5_lines() {
    let mut r = LineReader::new("one\ntwo three\n\nlast".as_bytes());
    assert_eq!(r.next_line().unwrap(), Some("one"));
    assert_eq!(r.next_line().unwrap(), Some("two three"));
    assert_eq!(r.next_line().unwrap(), Some(""));
    assert_eq!(r.next_line().unwrap(), Some("last"));
    assert_eq!(r.next_line().unwrap(), None);
    assert_eq!(r.next_line().unwrap(), None);
}

#[test]
fn ex5_crlf() {
    let mut r = LineReader::new("a\r\nb\r\n".as_bytes());
    assert_eq!(r.next_line().unwrap(), Some("a"));
    assert_eq!(r.next_line().unwrap(), Some("b"));
    assert_eq!(r.next_line().unwrap(), None);
}

#[test]
fn ex5_empty_input() {
    let mut r = LineReader::new("".as_bytes());
    assert_eq!(r.next_line().unwrap(), None);
}

#[test]
fn ex5_reuses_capacity() {
    let long = "x".repeat(200);
    let input = format!("{long}\nshort\nab\n\nz\n");
    let mut r = LineReader::new(input.as_bytes());
    assert_eq!(r.next_line().unwrap().map(str::len), Some(200));
    let cap = r.capacity();
    assert!(cap >= 200);
    while r.next_line().unwrap().is_some() {
        assert_eq!(r.capacity(), cap, "the buffer was replaced");
    }
}

#[test]
fn ex5_no_allocation_per_line() {
    let input = format!(
        "{}\n{}",
        "warm up the buffer ".repeat(5),
        "a b c\n".repeat(1000)
    );
    let mut r = LineReader::new(input.as_bytes());
    r.next_line().unwrap();
    let (n, lines) = allocations(|| {
        let mut lines = 0;
        while r.next_line().unwrap().is_some() {
            lines += 1;
        }
        lines
    });
    assert_eq!(lines, 1000);
    assert_eq!(n, 0, "reading 1000 short lines allocated {n} times");
}

#[test]
fn ex5_word_counts() {
    let text = "the quick brown fox\n\n  jumps   over\r\nthe lazy dog";
    assert_eq!(word_counts(text.as_bytes()).unwrap(), vec![4, 0, 2, 3]);
    assert_eq!(word_counts("".as_bytes()).unwrap(), Vec::<usize>::new());
}

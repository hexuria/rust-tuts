//! Exercises for lesson 12, Memory layout and performance.
//!
//! Replace each `todo!()` and run `cargo test -p advanced-12-performance`.
//! The reference solutions are in `src/solutions.rs`.

use std::io::{self, BufRead};

/// Exercise 1 (warm-up): the `#[repr(C)]` layout of a list of fields.
///
/// Each field is `(size, align)`, in declaration order; every `align` is a
/// power of two. Return `(size, align)` of a `#[repr(C)]` struct with those
/// fields: each field starts at the next multiple of its alignment, the
/// struct's alignment is the largest field alignment (1 for no fields), and
/// the size is rounded up to a multiple of that alignment.
/// `[(1, 1), (4, 4), (2, 2)]` (a `u8`, a `u32`, a `u16`) gives `(12, 4)`.
pub fn repr_c_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let _ = fields;
    todo!("exercise 1")
}

/// Exercise 2 (easy): the smallest layout reachable by reordering.
///
/// Same input as exercise 1, where every `size` is a multiple of its `align`
/// (true for every Rust type). Return `(size, align)` of the best field order.
/// `[(1, 1), (4, 4), (2, 2)]` gives `(8, 4)`.
pub fn optimal_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let _ = fields;
    todo!("exercise 2")
}

/// Exercise 3 (easy-medium): box the large variant.
///
/// As written, every `Event` is over 1 KiB because of `Frame`. Change the
/// `Frame` variant so that `size_of::<Event>()` is at most 16 bytes on a
/// 64-bit target, remove the `allow` below, and implement the methods.
/// `byte_len` is the UTF-8 length of a key, 4 for a resize (two `u16`) and
/// 1024 for a frame.
#[allow(clippy::large_enum_variant)] // remove this once Frame is boxed
pub enum Event {
    Key(char),
    Resize { w: u16, h: u16 },
    Frame([u8; 1024]),
}

impl Event {
    pub fn key(c: char) -> Event {
        let _ = c;
        todo!("exercise 3: key")
    }

    pub fn resize(w: u16, h: u16) -> Event {
        let _ = (w, h);
        todo!("exercise 3: resize")
    }

    pub fn frame(pixels: [u8; 1024]) -> Event {
        let _ = pixels;
        todo!("exercise 3: frame")
    }

    pub fn byte_len(&self) -> usize {
        todo!("exercise 3: byte_len")
    }
}

/// Exercise 4 (medium): one particle, as an array-of-structs element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub mass: f32,
    pub alive: bool,
}

/// Exercise 4 (medium): the same data as a struct of arrays.
///
/// Index `i` of every `Vec` belongs to particle `i`, and all four `Vec`s have
/// the same length.
#[derive(Debug, Default, PartialEq)]
pub struct Particles {
    pub pos: Vec<[f32; 3]>,
    pub vel: Vec<[f32; 3]>,
    pub mass: Vec<f32>,
    pub alive: Vec<bool>,
}

impl Particles {
    /// Split a slice of particles into columns, allocating each column once.
    pub fn from_aos(particles: &[Particle]) -> Particles {
        let _ = particles;
        todo!("exercise 4: from_aos")
    }

    /// The number of particles.
    pub fn len(&self) -> usize {
        todo!("exercise 4: len")
    }

    /// True when there are no particles.
    pub fn is_empty(&self) -> bool {
        todo!("exercise 4: is_empty")
    }

    /// Rebuild particle `i`, or `None` when `i` is out of range.
    pub fn get(&self, i: usize) -> Option<Particle> {
        let _ = i;
        todo!("exercise 4: get")
    }

    /// The total mass of the live particles, reading only `mass` and `alive`.
    pub fn alive_mass(&self) -> f32 {
        todo!("exercise 4: alive_mass")
    }

    /// Add `vel * dt` to `pos` for every live particle; dead ones stay put.
    pub fn step(&mut self, dt: f32) {
        let _ = dt;
        todo!("exercise 4: step")
    }
}

/// Exercise 5 (hard): read lines into one reused buffer.
///
/// `next_line` returns the next line without its trailing `"\n"` or `"\r\n"`
/// (like `BufRead::lines`), or `None` at the end of the input. It must not
/// allocate a new `String` per line: reuse `buf`, so after a long line the
/// capacity stays the same while shorter lines are read.
pub struct LineReader<R> {
    reader: R,
    buf: String,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(reader: R) -> LineReader<R> {
        let _ = reader;
        todo!("exercise 5: new")
    }

    pub fn next_line(&mut self) -> io::Result<Option<&str>> {
        let _ = (&mut self.reader, &mut self.buf);
        todo!("exercise 5: next_line")
    }

    /// The capacity of the internal buffer.
    pub fn capacity(&self) -> usize {
        todo!("exercise 5: capacity")
    }
}

/// Exercise 5 (hard): the number of whitespace-separated words on each line,
/// read with a [`LineReader`].
pub fn word_counts<R: BufRead>(reader: R) -> io::Result<Vec<usize>> {
    let _ = reader;
    todo!("exercise 5: word_counts")
}

//! Reference solutions for the memory layout and performance exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`; the tests in `tests/exercises.rs` run against both.

use std::cmp::Reverse;
use std::io::{self, BufRead};

/// Exercise 1: the `#[repr(C)]` layout of a list of `(size, align)` fields.
pub fn repr_c_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let mut offset: usize = 0;
    let mut align: usize = 1;
    for &(size, field_align) in fields {
        // Pad up to the field's alignment, then place it.
        offset = offset.next_multiple_of(field_align);
        offset += size;
        align = align.max(field_align);
    }
    // The size of a type is always a multiple of its alignment.
    (offset.next_multiple_of(align), align)
}

/// Exercise 2: the smallest layout reachable by reordering the fields.
pub fn optimal_layout(fields: &[(usize, usize)]) -> (usize, usize) {
    let mut sorted = fields.to_vec();
    // Largest alignment first. Every size is a multiple of its own alignment,
    // so each offset stays a multiple of every alignment that follows.
    sorted.sort_by_key(|&(_, align)| Reverse(align));
    repr_c_layout(&sorted)
}

/// Exercise 3: an event type whose large variant lives on the heap.
pub enum Event {
    Key(char),
    Resize { w: u16, h: u16 },
    Frame(Box<[u8; 1024]>),
}

impl Event {
    pub fn key(c: char) -> Event {
        Event::Key(c)
    }

    pub fn resize(w: u16, h: u16) -> Event {
        Event::Resize { w, h }
    }

    pub fn frame(pixels: [u8; 1024]) -> Event {
        Event::Frame(Box::new(pixels))
    }

    pub fn byte_len(&self) -> usize {
        match self {
            Event::Key(c) => c.len_utf8(),
            Event::Resize { .. } => 4,
            Event::Frame(pixels) => pixels.len(),
        }
    }
}

/// Exercise 4: one particle, as an array-of-structs element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub mass: f32,
    pub alive: bool,
}

/// Exercise 4: the same data as a struct of arrays, one `Vec` per field.
#[derive(Debug, Default, PartialEq)]
pub struct Particles {
    pub pos: Vec<[f32; 3]>,
    pub vel: Vec<[f32; 3]>,
    pub mass: Vec<f32>,
    pub alive: Vec<bool>,
}

impl Particles {
    pub fn from_aos(particles: &[Particle]) -> Particles {
        let n = particles.len();
        let mut out = Particles {
            pos: Vec::with_capacity(n),
            vel: Vec::with_capacity(n),
            mass: Vec::with_capacity(n),
            alive: Vec::with_capacity(n),
        };
        for p in particles {
            out.pos.push(p.pos);
            out.vel.push(p.vel);
            out.mass.push(p.mass);
            out.alive.push(p.alive);
        }
        out
    }

    pub fn len(&self) -> usize {
        self.mass.len()
    }

    pub fn is_empty(&self) -> bool {
        self.mass.is_empty()
    }

    pub fn get(&self, i: usize) -> Option<Particle> {
        Some(Particle {
            pos: *self.pos.get(i)?,
            vel: *self.vel.get(i)?,
            mass: *self.mass.get(i)?,
            alive: *self.alive.get(i)?,
        })
    }

    /// Reads only the `mass` and `alive` columns.
    pub fn alive_mass(&self) -> f32 {
        self.mass
            .iter()
            .zip(&self.alive)
            .filter(|&(_, &alive)| alive)
            .map(|(&m, _)| m)
            .sum()
    }

    /// Moves every live particle by `vel * dt`.
    pub fn step(&mut self, dt: f32) {
        for ((pos, vel), &alive) in self.pos.iter_mut().zip(&self.vel).zip(&self.alive) {
            if alive {
                for (p, v) in pos.iter_mut().zip(vel) {
                    *p += v * dt;
                }
            }
        }
    }
}

/// Exercise 5: reads lines into one reused buffer.
pub struct LineReader<R> {
    reader: R,
    buf: String,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(reader: R) -> LineReader<R> {
        LineReader {
            reader,
            buf: String::new(),
        }
    }

    pub fn next_line(&mut self) -> io::Result<Option<&str>> {
        // clear() keeps the capacity, so short lines after a long one
        // need no new allocation.
        self.buf.clear();
        if self.reader.read_line(&mut self.buf)? == 0 {
            return Ok(None);
        }
        // Strip "\n" or "\r\n", like BufRead::lines.
        let line = match self.buf.strip_suffix('\n') {
            Some(rest) => rest.strip_suffix('\r').unwrap_or(rest),
            None => &self.buf,
        };
        Ok(Some(line))
    }

    pub fn capacity(&self) -> usize {
        self.buf.capacity()
    }
}

/// Exercise 5: the number of whitespace-separated words on each line.
pub fn word_counts<R: BufRead>(reader: R) -> io::Result<Vec<usize>> {
    let mut lines = LineReader::new(reader);
    let mut counts = Vec::new();
    while let Some(line) = lines.next_line()? {
        counts.push(line.split_whitespace().count());
    }
    Ok(counts)
}

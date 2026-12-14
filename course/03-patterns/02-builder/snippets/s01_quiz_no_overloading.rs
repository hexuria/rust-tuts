// Lesson section 1: Why Rust needs builders
// expect-error: E0592

#![allow(dead_code)]
struct Window;

impl Window {
    fn new(_title: &str) -> Self { Window }
    fn new(_title: &str, _w: u32, _h: u32) -> Self { Window }
}

fn main() {}

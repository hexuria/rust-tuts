// Lesson section 1: RAII in Rust: the resource lives exactly as long as the value

struct Conn(&'static str);
impl Conn {
    fn open(name: &'static str) -> Conn { println!("open {name}"); Conn(name) }
}
impl Drop for Conn { fn drop(&mut self) { println!("close {}", self.0); } }

fn main() {
    let _ = Conn::open("a");
    let _b = Conn::open("b");
    println!("work");
}

// expect-stdout:
// open a
// close a
// open b
// work
// close b

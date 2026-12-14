// Lesson section 1: RAII in Rust: the resource lives exactly as long as the value

struct Conn(&'static str);
impl Conn {
    fn open(name: &'static str) -> Conn { println!("open {name}"); Conn(name) }
}
impl Drop for Conn { fn drop(&mut self) { println!("close {}", self.0); } }

fn main() {
    let names = ["a", "b", "c"];
    for i in 0..3 {
        let _c = Conn::open(names[i]);
        if i == 1 {
            break;
        }
        println!("body {i}");
    }
}

// expect-stdout:
// open a
// body 0
// close a
// open b
// close b

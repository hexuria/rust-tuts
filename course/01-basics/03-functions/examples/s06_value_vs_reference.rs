// Lesson section 6: Passing by value vs by reference

fn square(n: i32) -> i32 { n * n }          // i32 is Copy
fn len_of(s: &str) -> usize { s.len() }   // borrow
fn consume(s: String) -> usize { s.len() } // takes ownership; s dropped at end
fn add_one(n: &mut i32) { *n += 1; }        // write through the reference

fn main() {
    let x = 4;
    let y = square(x);                // x still usable: 4 16
    println!("{x} {y}");
    let owned = String::from("hello");
    len_of(&owned);                    // &String auto-derefs to &str
    consume(owned);                    // owned is moved; using it now is E0382
    let mut c = 1;
    add_one(&mut c);                   // note: &mut at the call site too
    println!("{c}");                   // 2
}

// expect-stdout:
// 4 16
// 2

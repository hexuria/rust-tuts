// expect-error: E0509
// Lesson section 5: pitfall. rustc: cannot move out of type `Guard`, which implements the `Drop` trait

struct Guard { name: String }
impl Drop for Guard {
    fn drop(&mut self) { println!("releasing {}", self.name); }
}

fn main() {
    let g = Guard { name: String::from("lock") };
    let n = g.name;
}

// expect-error: E0373
// Lesson section 6: rustc: closure may outlive the current function, but it borrows `data`,
// which is owned by the current function

fn main() {
    let data = vec![1, 2, 3];
    let h = std::thread::spawn(|| data.iter().sum::<i32>());
    println!("{}", h.join().unwrap());
}

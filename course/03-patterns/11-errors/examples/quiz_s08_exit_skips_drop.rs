// Lesson section 08: Errors at boundaries: exit codes, HTTP, messages (quiz)
// expect: exit-code 3

struct TempFile(&'static str);

impl Drop for TempFile {
    fn drop(&mut self) {
        println!("removing {}", self.0);
    }
}

fn main() {
    let _tmp = TempFile("/tmp/job.lock");
    println!("working");
    std::process::exit(3);
}

// expect-stdout:
// working

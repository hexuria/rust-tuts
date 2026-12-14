// Lesson section 4: Commands as boxed closures
// One-shot jobs as Box<dyn FnOnce> that move their captures out.

fn main() {
    let mut log: Vec<String> = Vec::new();
    let report = String::from("quarterly report");

    let mut jobs: Vec<Box<dyn FnOnce(&mut Vec<String>)>> = Vec::new();
    jobs.push(Box::new(move |log| log.push(report))); // moves the String: FnOnce only
    jobs.push(Box::new(|log| log.push("cleanup".to_string())));

    for job in jobs.drain(..) {
        job(&mut log); // consumes the Box
    }
    println!("{log:?}, {} jobs left", jobs.len());
}

// expect-stdout:
// ["quarterly report", "cleanup"], 0 jobs left

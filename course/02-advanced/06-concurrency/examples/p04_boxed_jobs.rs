// Primer: Before the exercises
type Job = Box<dyn FnOnce() -> String + Send + 'static>;

struct Queue {
    jobs: Vec<Job>,
}

impl Queue {
    // Any closure that fits the bounds is boxed into the one Job type
    fn add<F>(&mut self, f: F)
    where
        F: FnOnce() -> String + Send + 'static,
    {
        self.jobs.push(Box::new(f));
    }

    // Through &mut self, drain(..) moves each job out and leaves the Vec empty
    fn run_all(&mut self) -> Vec<String> {
        self.jobs.drain(..).map(|job| job()).collect() // calling consumes the box
    }
}

fn main() {
    let name = String::from("ferris");
    let mut q = Queue { jobs: Vec::new() };
    q.add(|| "first".to_string());
    q.add(move || format!("hello {name}")); // moves name into the job
    println!("{:?}", q.run_all()); // ["first", "hello ferris"]
    println!("{}", q.jobs.len()); // 0
}

// expect-stdout:
// ["first", "hello ferris"]
// 0

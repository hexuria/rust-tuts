// Lesson section 4: Ergonomic setters

#![allow(dead_code)]
use std::path::PathBuf;

#[derive(Debug, Default)]
struct Job {
    name: String,
    args: Vec<String>,
    workdir: Option<PathBuf>,
    nice: Option<i8>,
}

struct JobBuilder {
    job: Job, // the builder can simply wrap the target when there is nothing to validate
}

impl JobBuilder {
    fn new(name: impl Into<String>) -> Self {
        JobBuilder { job: Job { name: name.into(), ..Default::default() } }
    }
    // Any iterable of anything string-like.
    fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.job.args.extend(args.into_iter().map(Into::into));
        self
    }
    // Into<PathBuf>: an owned PathBuf or String moves in without copying.
    fn workdir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.job.workdir = Some(dir.into());
        self
    }
    // Into<Option<T>>: accepts both 5 and None.
    fn nice(mut self, n: impl Into<Option<i8>>) -> Self {
        self.job.nice = n.into();
        self
    }
    fn build(self) -> Job {
        self.job
    }
}

fn main() {
    let owned = String::from("backup");
    let a = JobBuilder::new(owned).args(["-v", "--fast"]).workdir("/srv").build();
    let b = JobBuilder::new("cleanup")
        .args(vec![String::from("--all")])
        .workdir(PathBuf::from("/tmp"))
        .nice(5)
        .build();
    let c = JobBuilder::new('x').args(std::env::args().skip(100)).nice(None).build();
    println!("{a:?}");
    println!("{b:?}");
    println!("{c:?}");
}

// expect-stdout:
// Job { name: "backup", args: ["-v", "--fast"], workdir: Some("/srv"), nice: None }
// Job { name: "cleanup", args: ["--all"], workdir: Some("/tmp"), nice: Some(5) }
// Job { name: "x", args: [], workdir: None, nice: None }

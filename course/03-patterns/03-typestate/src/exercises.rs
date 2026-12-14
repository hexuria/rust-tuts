//! Typestate exercises (lesson section 9).
//!
//! Replace every `todo!()` and run `cargo test -p patterns-03-typestate`.
//! The types and signatures are given so the tests compile; the work is in the
//! bodies (and in seeing why each method sits in the impl block it sits in).
//! Reference solutions: `src/solutions.rs`.

// Stubs leave fields and arguments unused until you fill them in.
#![allow(dead_code, unused_variables)]

/// Exercise 1: a door with three states.
///
/// Model a door that is `Closed`, `Open` or `Locked` as `Door<S>` with
/// zero-sized markers. Transitions: `Closed` to `Open` (`open`), `Open` to
/// `Closed` (`close`), `Closed` to `Locked` (`lock`), `Locked` to `Closed`
/// (`unlock`). Every transition appends its name to the log carried along;
/// `log()` works in every state. Check that `Door<Locked>` has no `open`.
///
/// Hint: a private `fn go<T>(mut self, step: &'static str) -> Door<T>` on
/// `impl<S> Door<S>` makes each transition one line.
pub mod door {
    use std::marker::PhantomData;

    pub struct Closed;
    pub struct Open;
    pub struct Locked;

    pub struct Door<S> {
        log: Vec<&'static str>,
        _s: PhantomData<S>,
    }

    impl<S> Door<S> {
        /// The names of the transitions taken so far, in order.
        pub fn log(&self) -> &[&'static str] {
            todo!()
        }
    }

    impl Door<Closed> {
        /// A new closed door with an empty log.
        pub fn new() -> Self {
            Door {
                log: Vec::new(),
                _s: PhantomData,
            }
        }
        pub fn open(self) -> Door<Open> {
            todo!()
        }
        pub fn lock(self) -> Door<Locked> {
            todo!()
        }
    }

    impl Default for Door<Closed> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Door<Open> {
        pub fn close(self) -> Door<Closed> {
            todo!()
        }
    }

    impl Door<Locked> {
        pub fn unlock(self) -> Door<Closed> {
            todo!()
        }
    }
}

/// Exercise 2: sealed states with metadata.
///
/// `Job<S>` has states `Queued`, `Running` and `Done`. The public `State`
/// trait is sealed (its supertrait lives in a private module) and has a
/// `const NAME`. `Debug` prints a job as `Job#7<running>` without requiring
/// the markers to implement `Debug`. `Cancellable` is implemented for
/// `Queued` and `Running` only, and `cancel` exists exactly in those states.
/// Transitions: `start` (`Queued` to `Running`), `finish` (`Running` to `Done`).
pub mod job {
    use std::fmt;
    use std::marker::PhantomData;

    mod sealed {
        pub trait Sealed {}
    }

    pub trait State: sealed::Sealed {
        const NAME: &'static str;
    }

    /// States in which a job may be cancelled.
    pub trait Cancellable: State {}

    pub struct Queued;
    pub struct Running;
    pub struct Done;

    impl sealed::Sealed for Queued {}
    impl sealed::Sealed for Running {}
    impl sealed::Sealed for Done {}
    impl State for Queued {
        const NAME: &'static str = "queued";
    }
    impl State for Running {
        const NAME: &'static str = "running";
    }
    impl State for Done {
        const NAME: &'static str = "done";
    }
    impl Cancellable for Queued {}
    impl Cancellable for Running {}

    pub struct Job<S: State> {
        id: u32,
        _s: PhantomData<S>,
    }

    impl<S: State> Job<S> {
        /// The state's name, read from the type parameter.
        pub fn state(&self) -> &'static str {
            todo!()
        }
    }

    impl Job<Queued> {
        pub fn new(id: u32) -> Self {
            Job {
                id,
                _s: PhantomData,
            }
        }
        pub fn start(self) -> Job<Running> {
            todo!()
        }
    }

    impl Job<Running> {
        pub fn finish(self) -> Job<Done> {
            todo!()
        }
    }

    impl<S: Cancellable> Job<S> {
        pub fn cancel(self) -> Job<Done> {
            todo!()
        }
    }

    impl<S: State> fmt::Debug for Job<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            todo!("write Job#<id><<state name>>, for example Job#7<running>")
        }
    }
}

/// Exercise 3: a builder with two required fields, set in any order.
///
/// `host` (a `String`) and `port` (a `u16`) are required, `workers`
/// (default 4) is optional. Host and port may be set in either order, each at
/// most once, and `build()` only exists when both are set. `build()` returns a
/// `Server` without any `Option` or `unwrap`.
pub mod server {
    /// A required field that has not been set yet.
    pub struct Missing;
    /// A required field that has been set.
    pub struct Set<T>(pub T);

    pub struct ServerBuilder<H, P> {
        host: H,
        port: P,
        workers: usize,
    }

    #[derive(Debug, PartialEq)]
    pub struct Server {
        pub host: String,
        pub port: u16,
        pub workers: usize,
    }

    impl ServerBuilder<Missing, Missing> {
        /// No host, no port, 4 workers.
        pub fn new() -> Self {
            todo!()
        }
    }

    impl Default for ServerBuilder<Missing, Missing> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<P> ServerBuilder<Missing, P> {
        /// Sets the host; the port parameter `P` is carried through unchanged.
        pub fn host(self, h: &str) -> ServerBuilder<Set<String>, P> {
            todo!()
        }
    }

    impl<H> ServerBuilder<H, Missing> {
        /// Sets the port; the host parameter `H` is carried through unchanged.
        pub fn port(self, p: u16) -> ServerBuilder<H, Set<u16>> {
            todo!()
        }
    }

    impl<H, P> ServerBuilder<H, P> {
        pub fn workers(self, n: usize) -> Self {
            todo!()
        }
    }

    impl ServerBuilder<Set<String>, Set<u16>> {
        pub fn build(self) -> Server {
            todo!()
        }
    }
}

/// Exercise 4: typed core, enum shell, rollback on drop.
///
/// `Upload::new(name, &log)` gives `Upload<Pending>`; `start` goes to
/// `Sending`; `chunk(&mut self, bytes)` exists only on `Sending` and adds to a
/// byte count; `commit` consumes the upload and returns the total. A commit
/// records `"committed <name> <n>"` in the shared log; an upload dropped before
/// commit records `"aborted <name> after <n> bytes"`.
///
/// `run` drives one upload from text commands (`"start"`, `"chunk N"`,
/// `"commit"`) through the `AnyUpload` enum. A command that is invalid in the
/// current state returns `Err("invalid command \"<cmd>\"")`, a size that does
/// not parse returns `Err("bad size <N>")`, and running out of commands
/// returns `Err("input ended before commit")`. In every error case the upload
/// is dropped and so records "aborted".
///
/// Hint: put `Drop` on an inner struct, not on `Upload<S>`, or the transitions
/// cannot move fields out of `self` (E0509).
pub mod upload {
    use std::cell::RefCell;
    use std::marker::PhantomData;
    use std::rc::Rc;

    /// The shared event log.
    pub type Log = Rc<RefCell<Vec<String>>>;

    pub struct Pending;
    pub struct Sending;

    // TODO: add the fields you need (and the Drop impl, on an inner type).
    #[must_use = "an upload that is not committed is aborted on drop"]
    pub struct Upload<S> {
        _s: PhantomData<S>,
    }

    impl Upload<Pending> {
        pub fn new(name: &str, log: &Log) -> Self {
            todo!()
        }
        pub fn start(self) -> Upload<Sending> {
            todo!()
        }
    }

    impl Upload<Sending> {
        pub fn chunk(&mut self, bytes: usize) {
            todo!()
        }
        /// Records `"committed <name> <n>"` and returns the total byte count.
        pub fn commit(self) -> usize {
            todo!()
        }
    }

    /// The runtime boundary: one upload whose state is known only at runtime.
    pub enum AnyUpload {
        Pending(Upload<Pending>),
        Sending(Upload<Sending>),
    }

    /// Drives one upload from text commands: `"start"`, `"chunk N"`, `"commit"`.
    pub fn run(name: &str, cmds: &[&str], log: &Log) -> Result<usize, String> {
        todo!()
    }
}

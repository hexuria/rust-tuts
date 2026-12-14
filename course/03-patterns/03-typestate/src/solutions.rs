//! Reference solutions for the Typestate exercises (lesson section 9).
//!
//! Same public API as `src/exercises.rs`. Run the tests against this file with
//! `cargo test -p patterns-03-typestate --features solutions`.

/// Exercise 1: a door with three states.
///
/// The type-level part: a locked door has no `open` method.
///
/// ```compile_fail,E0599
/// use patterns_03_typestate::exercises::door::Door;
/// let d = Door::new().lock();
/// let _ = d.open();
/// ```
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
        // Private: only this module can change the state.
        fn go<T>(mut self, step: &'static str) -> Door<T> {
            self.log.push(step);
            Door {
                log: self.log,
                _s: PhantomData,
            }
        }

        /// The names of the transitions taken so far, in order.
        pub fn log(&self) -> &[&'static str] {
            &self.log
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
            self.go("open")
        }
        pub fn lock(self) -> Door<Locked> {
            self.go("lock")
        }
    }

    impl Default for Door<Closed> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl Door<Open> {
        pub fn close(self) -> Door<Closed> {
            self.go("close")
        }
    }

    impl Door<Locked> {
        pub fn unlock(self) -> Door<Closed> {
            self.go("unlock")
        }
    }
}

/// Exercise 2: sealed states with metadata.
///
/// Outside the module nobody can add a state:
///
/// ```compile_fail,E0277
/// use patterns_03_typestate::exercises::job::State;
/// struct Paused;
/// impl State for Paused {
///     const NAME: &'static str = "paused";
/// }
/// ```
///
/// and a finished job cannot be cancelled:
///
/// ```compile_fail,E0599
/// use patterns_03_typestate::exercises::job::Job;
/// let done = Job::new(1).start().finish();
/// let _ = done.cancel();
/// ```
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
        // Private: only this module can change the state.
        fn to<T: State>(self) -> Job<T> {
            Job {
                id: self.id,
                _s: PhantomData,
            }
        }
        /// The state's name, read from the type parameter.
        pub fn state(&self) -> &'static str {
            S::NAME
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
            self.to()
        }
    }

    impl Job<Running> {
        pub fn finish(self) -> Job<Done> {
            self.to()
        }
    }

    impl<S: Cancellable> Job<S> {
        pub fn cancel(self) -> Job<Done> {
            self.to()
        }
    }

    // Hand-written so that the markers do not need to implement Debug.
    impl<S: State> fmt::Debug for Job<S> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Job#{}<{}>", self.id, S::NAME)
        }
    }
}

/// Exercise 3: a builder with two required fields, set in any order.
///
/// `build` does not exist until both fields are set:
///
/// ```compile_fail,E0599
/// use patterns_03_typestate::exercises::server::ServerBuilder;
/// let _ = ServerBuilder::new().host("a").build();
/// ```
///
/// and each required field can be set only once:
///
/// ```compile_fail,E0599
/// use patterns_03_typestate::exercises::server::ServerBuilder;
/// let _ = ServerBuilder::new().port(1).port(2);
/// ```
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
            ServerBuilder {
                host: Missing,
                port: Missing,
                workers: 4,
            }
        }
    }

    impl Default for ServerBuilder<Missing, Missing> {
        fn default() -> Self {
            Self::new()
        }
    }

    impl<P> ServerBuilder<Missing, P> {
        pub fn host(self, h: &str) -> ServerBuilder<Set<String>, P> {
            ServerBuilder {
                host: Set(h.to_string()),
                port: self.port,
                workers: self.workers,
            }
        }
    }

    impl<H> ServerBuilder<H, Missing> {
        pub fn port(self, p: u16) -> ServerBuilder<H, Set<u16>> {
            ServerBuilder {
                host: self.host,
                port: Set(p),
                workers: self.workers,
            }
        }
    }

    impl<H, P> ServerBuilder<H, P> {
        pub fn workers(mut self, n: usize) -> Self {
            self.workers = n;
            self
        }
    }

    impl ServerBuilder<Set<String>, Set<u16>> {
        pub fn build(self) -> Server {
            Server {
                host: self.host.0,
                port: self.port.0,
                workers: self.workers,
            }
        }
    }
}

/// Exercise 4: typed core, enum shell, rollback on drop.
///
/// `chunk` only exists while sending:
///
/// ```compile_fail,E0599
/// use std::{cell::RefCell, rc::Rc};
/// use patterns_03_typestate::exercises::upload::{Log, Upload};
/// let log: Log = Rc::new(RefCell::new(Vec::new()));
/// let mut u = Upload::new("a", &log);
/// u.chunk(1);
/// ```
pub mod upload {
    use std::cell::RefCell;
    use std::marker::PhantomData;
    use std::rc::Rc;

    /// The shared event log.
    pub type Log = Rc<RefCell<Vec<String>>>;

    // Drop lives here, not on Upload<S>, so transitions can move `inner` (no E0509).
    struct Inner {
        name: String,
        bytes: usize,
        done: bool,
        log: Log,
    }

    impl Drop for Inner {
        fn drop(&mut self) {
            if !self.done {
                let msg = format!("aborted {} after {} bytes", self.name, self.bytes);
                self.log.borrow_mut().push(msg);
            }
        }
    }

    pub struct Pending;
    pub struct Sending;

    #[must_use = "an upload that is not committed is aborted on drop"]
    pub struct Upload<S> {
        inner: Inner,
        _s: PhantomData<S>,
    }

    impl Upload<Pending> {
        pub fn new(name: &str, log: &Log) -> Self {
            let inner = Inner {
                name: name.into(),
                bytes: 0,
                done: false,
                log: Rc::clone(log),
            };
            Upload {
                inner,
                _s: PhantomData,
            }
        }
        pub fn start(self) -> Upload<Sending> {
            Upload {
                inner: self.inner,
                _s: PhantomData,
            }
        }
    }

    impl Upload<Sending> {
        pub fn chunk(&mut self, bytes: usize) {
            self.inner.bytes += bytes;
        }
        /// Records `"committed <name> <n>"` and returns the total byte count.
        pub fn commit(mut self) -> usize {
            self.inner.done = true;
            let n = self.inner.bytes;
            let msg = format!("committed {} {n}", self.inner.name);
            self.inner.log.borrow_mut().push(msg);
            n
        }
    }

    /// The runtime boundary: one upload whose state is known only at runtime.
    pub enum AnyUpload {
        Pending(Upload<Pending>),
        Sending(Upload<Sending>),
    }

    /// Drives one upload from text commands: `"start"`, `"chunk N"`, `"commit"`.
    pub fn run(name: &str, cmds: &[&str], log: &Log) -> Result<usize, String> {
        let mut state = AnyUpload::Pending(Upload::new(name, log));
        for cmd in cmds {
            let mut words = cmd.split_whitespace();
            let (verb, arg, extra) = (words.next(), words.next(), words.next());
            state = match (state, verb, arg, extra) {
                (AnyUpload::Pending(u), Some("start"), None, None) => AnyUpload::Sending(u.start()),
                (AnyUpload::Sending(mut u), Some("chunk"), Some(n), None) => {
                    let n: usize = n.parse().map_err(|_| format!("bad size {n}"))?;
                    u.chunk(n);
                    AnyUpload::Sending(u)
                }
                (AnyUpload::Sending(u), Some("commit"), None, None) => return Ok(u.commit()),
                // Returning drops the upload, which records "aborted ...".
                _ => return Err(format!("invalid command {cmd:?}")),
            };
        }
        Err("input ended before commit".into())
    }
}

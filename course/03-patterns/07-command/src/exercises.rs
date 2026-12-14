//! Exercises for the Command and undo lesson (README section 9).
//!
//! Replace each `todo!()` and run `cargo test -p patterns-07-command`.
//! Reference solutions: `src/solutions.rs`
//! (`cargo test -p patterns-07-command --features solutions`).
#![allow(unused_variables, unused_mut, dead_code, clippy::ptr_arg)]

/// Exercise 1 [Level 1]: invertible cursor moves.
///
/// Implement `apply` (x grows to the right, y grows downwards) and `inverse`.
/// Applying a list of moves and then their inverses in reverse order must return
/// to the start, and `m.inverse().inverse() == m` for every move.
pub mod ex1_moves {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Move {
        Up(i32),
        Down(i32),
        Left(i32),
        Right(i32),
    }

    impl Move {
        pub fn apply(&self, pos: &mut (i32, i32)) {
            todo!()
        }

        pub fn inverse(&self) -> Move {
            todo!()
        }
    }
}

/// Exercise 2 [Level 2]: a history over trait-object commands.
///
/// Implement `Command` for `Push` and `Clear` (`Clear` must remember the old
/// contents to undo), and `History::run`, `undo` and `redo` over
/// `Box<dyn Command>`. `run` clears the redo stack, so a run after an undo makes
/// `redo` return `false`.
pub mod ex2_history {
    pub trait Command {
        fn execute(&mut self, v: &mut Vec<i32>);
        fn undo(&mut self, v: &mut Vec<i32>);
    }

    /// Pushes its value; undo pops it again.
    pub struct Push(pub i32);

    impl Command for Push {
        fn execute(&mut self, v: &mut Vec<i32>) {
            todo!()
        }
        fn undo(&mut self, v: &mut Vec<i32>) {
            todo!()
        }
    }

    /// Clears the vector; remembers the old contents so it can undo.
    #[derive(Default)]
    pub struct Clear {
        saved: Vec<i32>,
    }

    impl Command for Clear {
        fn execute(&mut self, v: &mut Vec<i32>) {
            todo!()
        }
        fn undo(&mut self, v: &mut Vec<i32>) {
            todo!()
        }
    }

    #[derive(Default)]
    pub struct History {
        undo: Vec<Box<dyn Command>>,
        redo: Vec<Box<dyn Command>>,
    }

    impl History {
        /// Execute `cmd`, push it on the undo stack and clear the redo stack.
        pub fn run(&mut self, v: &mut Vec<i32>, mut cmd: Box<dyn Command>) {
            todo!()
        }

        /// Undo the newest command. Returns `false` if there was nothing to undo.
        pub fn undo(&mut self, v: &mut Vec<i32>) -> bool {
            todo!()
        }

        /// Redo the newest undone command. Returns `false` if there was nothing to redo.
        pub fn redo(&mut self, v: &mut Vec<i32>) -> bool {
            todo!()
        }
    }
}

/// Exercise 3 [Level 3]: coalescing with a time window.
///
/// Merge an insert into the top of the undo stack only if it is contiguous, does
/// not start with whitespace, and arrives less than `WINDOW_MS` after the previous
/// keystroke of that group. Keep the time of the latest merged keystroke.
pub mod ex3_coalescing {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Edit {
        Insert { at: usize, text: String, t_ms: u64 },
    }

    impl Edit {
        pub fn apply(&self, doc: &mut String) {
            let Edit::Insert { at, text, .. } = self;
            doc.insert_str(*at, text);
        }
        pub fn undo(&self, doc: &mut String) {
            let Edit::Insert { at, text, .. } = self;
            doc.replace_range(*at..*at + text.len(), "");
        }
    }

    pub const WINDOW_MS: u64 = 500;

    #[derive(Default)]
    pub struct History {
        pub undo: Vec<Edit>,
    }

    impl History {
        /// Apply `edit`, merging it into the top of the stack when it is contiguous,
        /// does not start with whitespace, and comes less than `WINDOW_MS` after the
        /// latest keystroke of that group.
        pub fn run(&mut self, doc: &mut String, edit: Edit) {
            todo!()
        }

        /// Type `s` one char at a time at byte offset `start_at`, the first key at
        /// `t0` and each following key `gap_ms` later.
        pub fn type_str(
            &mut self,
            doc: &mut String,
            start_at: usize,
            s: &str,
            t0: u64,
            gap_ms: u64,
        ) {
            todo!()
        }

        /// Undo the newest step. Returns `false` if there was nothing to undo.
        pub fn undo(&mut self, doc: &mut String) -> bool {
            todo!()
        }
    }
}

/// Exercise 4 [Level 4]: an undoable document actor.
///
/// Spawn a thread that owns a `String` and an undo/redo history of `Edit`s and
/// serves `Msg`s. Inserts not on a char boundary are ignored (the actor must not
/// crash). When the last `Sender` is dropped the thread ends and returns how many
/// edits it applied (rejected inserts, undos and redos do not count).
pub mod ex4_actor {
    use std::sync::mpsc::{self, Sender};
    use std::thread::JoinHandle;

    #[derive(Debug, Clone, PartialEq)]
    pub enum Edit {
        Insert { at: usize, text: String },
        Delete { at: usize, text: String },
    }

    impl Edit {
        pub fn apply(&self, doc: &mut String) {
            match self {
                Edit::Insert { at, text } => doc.insert_str(*at, text),
                Edit::Delete { at, text } => doc.replace_range(*at..*at + text.len(), ""),
            }
        }
        pub fn inverse(&self) -> Edit {
            match self {
                Edit::Insert { at, text } => Edit::Delete {
                    at: *at,
                    text: text.clone(),
                },
                Edit::Delete { at, text } => Edit::Insert {
                    at: *at,
                    text: text.clone(),
                },
            }
        }
    }

    pub enum Msg {
        Insert { at: usize, text: String },
        Undo,
        Redo,
        Get(Sender<String>),
    }

    /// Spawn the actor and return its `Sender` and the thread's `JoinHandle`.
    pub fn spawn_doc() -> (Sender<Msg>, JoinHandle<usize>) {
        todo!()
    }

    /// Ask the actor for a copy of the document and wait for the reply.
    pub fn get(doc: &Sender<Msg>) -> String {
        let (tx, rx) = mpsc::channel();
        doc.send(Msg::Get(tx)).unwrap();
        rx.recv().unwrap()
    }
}

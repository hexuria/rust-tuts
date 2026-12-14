//! Reference solutions for the Command and undo exercises (README section 9).
//! `cargo test -p patterns-07-command --features solutions` runs the tests against them.

/// Exercise 1: invertible cursor moves.
pub mod ex1_moves {
    /// A cursor move. x grows to the right, y grows downwards.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Move {
        Up(i32),
        Down(i32),
        Left(i32),
        Right(i32),
    }

    impl Move {
        pub fn apply(&self, pos: &mut (i32, i32)) {
            match *self {
                Move::Up(n) => pos.1 -= n,
                Move::Down(n) => pos.1 += n,
                Move::Left(n) => pos.0 -= n,
                Move::Right(n) => pos.0 += n,
            }
        }

        pub fn inverse(&self) -> Move {
            match *self {
                Move::Up(n) => Move::Down(n),
                Move::Down(n) => Move::Up(n),
                Move::Left(n) => Move::Right(n),
                Move::Right(n) => Move::Left(n),
            }
        }
    }
}

/// Exercise 2: a history over trait-object commands.
pub mod ex2_history {
    pub trait Command {
        fn execute(&mut self, v: &mut Vec<i32>);
        fn undo(&mut self, v: &mut Vec<i32>);
    }

    /// Pushes its value; undo pops it again.
    pub struct Push(pub i32);

    impl Command for Push {
        fn execute(&mut self, v: &mut Vec<i32>) {
            v.push(self.0);
        }
        fn undo(&mut self, v: &mut Vec<i32>) {
            let popped = v.pop();
            debug_assert_eq!(popped, Some(self.0));
        }
    }

    /// Clears the vector; remembers the old contents so it can undo.
    #[derive(Default)]
    pub struct Clear {
        saved: Vec<i32>,
    }

    impl Command for Clear {
        fn execute(&mut self, v: &mut Vec<i32>) {
            self.saved = std::mem::take(v);
        }
        fn undo(&mut self, v: &mut Vec<i32>) {
            *v = std::mem::take(&mut self.saved);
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
            cmd.execute(v);
            self.undo.push(cmd);
            self.redo.clear();
        }

        /// Undo the newest command. Returns `false` if there was nothing to undo.
        pub fn undo(&mut self, v: &mut Vec<i32>) -> bool {
            let Some(mut cmd) = self.undo.pop() else {
                return false;
            };
            cmd.undo(v);
            self.redo.push(cmd);
            true
        }

        /// Redo the newest undone command. Returns `false` if there was nothing to redo.
        pub fn redo(&mut self, v: &mut Vec<i32>) -> bool {
            let Some(mut cmd) = self.redo.pop() else {
                return false;
            };
            cmd.execute(v);
            self.undo.push(cmd);
            true
        }
    }
}

/// Exercise 3: coalescing with a time window.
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
            edit.apply(doc);
            if let (
                Some(Edit::Insert { at, text, t_ms }),
                Edit::Insert {
                    at: new_at,
                    text: new_text,
                    t_ms: new_t,
                },
            ) = (self.undo.last_mut(), &edit)
            {
                let contiguous = *at + text.len() == *new_at;
                let same_word = !new_text.starts_with(char::is_whitespace);
                let quick = new_t.saturating_sub(*t_ms) < WINDOW_MS;
                if contiguous && same_word && quick {
                    text.push_str(new_text);
                    *t_ms = *new_t;
                    return;
                }
            }
            self.undo.push(edit);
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
            for (k, (i, ch)) in s.char_indices().enumerate() {
                let edit = Edit::Insert {
                    at: start_at + i,
                    text: ch.to_string(),
                    t_ms: t0 + k as u64 * gap_ms,
                };
                self.run(doc, edit);
            }
        }

        /// Undo the newest step. Returns `false` if there was nothing to undo.
        pub fn undo(&mut self, doc: &mut String) -> bool {
            let Some(edit) = self.undo.pop() else {
                return false;
            };
            edit.undo(doc);
            true
        }
    }
}

/// Exercise 4: an undoable document actor.
pub mod ex4_actor {
    use std::sync::mpsc::{self, Sender};
    use std::thread::{self, JoinHandle};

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

    /// Spawn the actor. It owns the document and its undo/redo history, ignores
    /// inserts that are not on a char boundary, and when the last `Sender` is
    /// dropped it returns how many edits it applied.
    pub fn spawn_doc() -> (Sender<Msg>, JoinHandle<usize>) {
        let (tx, rx) = mpsc::channel::<Msg>();
        let handle = thread::spawn(move || {
            let mut doc = String::new();
            let mut undo: Vec<Edit> = Vec::new();
            let mut redo: Vec<Edit> = Vec::new();
            let mut applied = 0;
            for msg in rx {
                match msg {
                    Msg::Insert { at, text } => {
                        if !doc.is_char_boundary(at) {
                            continue; // ignore bad input, keep serving
                        }
                        let e = Edit::Insert { at, text };
                        e.apply(&mut doc);
                        undo.push(e);
                        redo.clear();
                        applied += 1;
                    }
                    Msg::Undo => {
                        if let Some(e) = undo.pop() {
                            e.inverse().apply(&mut doc);
                            redo.push(e);
                        }
                    }
                    Msg::Redo => {
                        if let Some(e) = redo.pop() {
                            e.apply(&mut doc);
                            undo.push(e);
                        }
                    }
                    Msg::Get(reply) => {
                        let _ = reply.send(doc.clone());
                    }
                }
            }
            applied
        });
        (tx, handle)
    }

    /// Ask the actor for a copy of the document and wait for the reply.
    pub fn get(doc: &Sender<Msg>) -> String {
        let (tx, rx) = mpsc::channel();
        doc.send(Msg::Get(tx)).unwrap();
        rx.recv().unwrap()
    }
}

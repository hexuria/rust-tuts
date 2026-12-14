use patterns_07_command::exercises::*;

mod ex1 {
    use super::ex1_moves::*;

    const MOVES: [Move; 4] = [Move::Right(3), Move::Down(2), Move::Left(10), Move::Up(7)];

    #[test]
    fn directions() {
        let mut pos = (0, 0);
        Move::Right(2).apply(&mut pos);
        assert_eq!(pos, (2, 0));
        Move::Down(5).apply(&mut pos);
        assert_eq!(pos, (2, 5));
        Move::Left(4).apply(&mut pos);
        assert_eq!(pos, (-2, 5));
        Move::Up(1).apply(&mut pos);
        assert_eq!(pos, (-2, 4));
    }

    #[test]
    fn inverses_in_reverse_order_return_to_start() {
        let mut pos = (0, 0);
        for m in &MOVES {
            m.apply(&mut pos);
        }
        assert_eq!(pos, (-7, -5));
        for m in MOVES.iter().rev() {
            m.inverse().apply(&mut pos);
        }
        assert_eq!(pos, (0, 0));
    }

    #[test]
    fn inverse_of_inverse_is_identity() {
        for m in MOVES {
            assert_eq!(m.inverse().inverse(), m);
            assert_ne!(m.inverse(), m);
        }
        assert_eq!(Move::Up(4).inverse(), Move::Down(4));
        assert_eq!(Move::Left(1).inverse(), Move::Right(1));
    }
}

mod ex2 {
    use super::ex2_history::*;

    #[test]
    fn push_clear_undo_redo() {
        let mut v = Vec::new();
        let mut h = History::default();
        h.run(&mut v, Box::new(Push(1)));
        h.run(&mut v, Box::new(Push(2)));
        h.run(&mut v, Box::new(Clear::default()));
        assert!(v.is_empty());

        assert!(h.undo(&mut v));
        assert_eq!(v, [1, 2]);
        assert!(h.redo(&mut v)); // Clear runs again and re-saves [1, 2]
        assert!(v.is_empty());
        assert!(h.undo(&mut v));
        assert!(h.undo(&mut v));
        assert_eq!(v, [1]);
    }

    #[test]
    fn run_after_undo_clears_redo() {
        let mut v = Vec::new();
        let mut h = History::default();
        h.run(&mut v, Box::new(Push(1)));
        h.run(&mut v, Box::new(Push(2)));
        assert!(h.undo(&mut v));
        h.run(&mut v, Box::new(Push(9)));
        assert!(!h.redo(&mut v), "a new command must clear the redo stack");
        assert_eq!(v, [1, 9]);
        while h.undo(&mut v) {}
        assert!(v.is_empty());
    }

    #[test]
    fn empty_history() {
        let mut v = vec![5];
        let mut h = History::default();
        assert!(!h.undo(&mut v));
        assert!(!h.redo(&mut v));
        assert_eq!(v, [5]);
    }

    #[test]
    fn clear_undo_restores_preexisting_contents() {
        let mut v = vec![7, 8];
        let mut h = History::default();
        h.run(&mut v, Box::new(Clear::default()));
        assert!(v.is_empty());
        assert!(h.undo(&mut v));
        assert_eq!(v, [7, 8]);
    }
}

mod ex3 {
    use super::ex3_coalescing::*;

    #[test]
    fn fast_typist_gets_one_step_per_word() {
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "make it work", 0, 100);
        assert_eq!(doc, "make it work");
        assert_eq!(h.undo.len(), 3);
    }

    #[test]
    fn slow_typist_gets_one_step_per_key() {
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "make it work", 0, 600);
        assert_eq!(h.undo.len(), 12);
    }

    #[test]
    fn window_is_strict() {
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "ab", 0, 499);
        assert_eq!(h.undo.len(), 1);
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "ab", 0, 500);
        assert_eq!(h.undo.len(), 2);
    }

    #[test]
    fn steady_long_word_stays_one_step_and_pause_splits() {
        let mut doc = String::new();
        let mut h = History::default();
        // 20 keys, 70 ms apart: 1.33 s in total, but every gap is under the window
        h.type_str(&mut doc, 0, "antidisestablishment", 0, 70);
        assert_eq!(h.undo.len(), 1);

        let end = doc.len();
        h.type_str(&mut doc, end, "arian", 5_000, 70);
        assert_eq!(h.undo.len(), 2);
        assert!(h.undo(&mut doc));
        assert_eq!(doc, "antidisestablishment");
        assert!(h.undo(&mut doc));
        assert_eq!(doc, "");
        assert!(!h.undo(&mut doc));
    }

    #[test]
    fn non_contiguous_insert_starts_a_new_step() {
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "bc", 0, 10);
        h.run(
            &mut doc,
            Edit::Insert {
                at: 0,
                text: "a".into(),
                t_ms: 30,
            },
        );
        assert_eq!(doc, "abc");
        assert_eq!(h.undo.len(), 2);
    }

    #[test]
    fn multibyte_offsets() {
        let mut doc = String::new();
        let mut h = History::default();
        h.type_str(&mut doc, 0, "héllo wörld", 0, 50);
        assert_eq!(doc, "héllo wörld");
        assert_eq!(h.undo.len(), 2);
        assert!(h.undo(&mut doc));
        assert_eq!(doc, "héllo");
    }
}

mod ex4 {
    use super::ex4_actor::*;
    use std::thread;

    #[test]
    fn two_clients_undo_redo_and_shutdown() {
        let (doc, actor) = spawn_doc();

        let a = {
            let doc = doc.clone();
            thread::spawn(move || {
                doc.send(Msg::Insert {
                    at: 0,
                    text: "world".into(),
                })
                .unwrap()
            })
        };
        a.join().unwrap();
        let b = {
            let doc = doc.clone();
            thread::spawn(move || {
                doc.send(Msg::Insert {
                    at: 0,
                    text: "hello ".into(),
                })
                .unwrap()
            })
        };
        b.join().unwrap();
        assert_eq!(get(&doc), "hello world");

        doc.send(Msg::Insert {
            at: 99,
            text: "!".into(),
        })
        .unwrap(); // ignored
        doc.send(Msg::Insert {
            at: 11,
            text: "!".into(),
        })
        .unwrap();
        assert_eq!(get(&doc), "hello world!");

        doc.send(Msg::Undo).unwrap();
        doc.send(Msg::Undo).unwrap();
        assert_eq!(get(&doc), "world");
        doc.send(Msg::Redo).unwrap();
        assert_eq!(get(&doc), "hello world");

        doc.send(Msg::Insert {
            at: 5,
            text: ",".into(),
        })
        .unwrap();
        doc.send(Msg::Redo).unwrap(); // nothing to redo: the new edit cleared it
        assert_eq!(get(&doc), "hello, world");

        drop(doc);
        assert_eq!(actor.join().unwrap(), 4);
    }

    #[test]
    fn not_a_char_boundary_is_ignored() {
        let (doc, actor) = spawn_doc();
        doc.send(Msg::Insert {
            at: 0,
            text: "é".into(),
        })
        .unwrap();
        doc.send(Msg::Insert {
            at: 1,
            text: "x".into(),
        })
        .unwrap(); // inside the two-byte é
        assert_eq!(get(&doc), "é");
        drop(doc);
        assert_eq!(actor.join().unwrap(), 1);
    }

    #[test]
    fn undo_and_redo_on_empty_history_do_nothing() {
        let (doc, actor) = spawn_doc();
        doc.send(Msg::Undo).unwrap();
        doc.send(Msg::Redo).unwrap();
        assert_eq!(get(&doc), "");
        drop(doc);
        assert_eq!(actor.join().unwrap(), 0);
    }
}

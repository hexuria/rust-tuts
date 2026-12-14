//! Tests for the Typestate exercises. They fail (todo panic) on the stubs and
//! pass on the reference solutions:
//! `cargo test -p patterns-03-typestate` / `cargo test -p patterns-03-typestate --features solutions`.
//! The compile-time guarantees ("a locked door has no `open`") are checked by the
//! `compile_fail` doctests in `src/solutions.rs`.

use std::cell::RefCell;
use std::mem::size_of;
use std::rc::Rc;

use patterns_03_typestate::exercises::*;

// Exercise 1

#[test]
fn ex1_new_door_has_empty_log() {
    let d = door::Door::new();
    assert!(d.log().is_empty());
}

#[test]
fn ex1_transitions_are_logged_in_order() {
    let d = door::Door::new().open().close().lock();
    let d = d.unlock().open();
    assert_eq!(d.log(), ["open", "close", "lock", "unlock", "open"]);
}

#[test]
fn ex1_log_works_in_every_state() {
    let open = door::Door::new().open();
    assert_eq!(open.log(), ["open"]);
    let locked = open.close().lock();
    assert_eq!(locked.log(), ["open", "close", "lock"]);
}

#[test]
fn ex1_state_costs_nothing() {
    let d = door::Door::new().lock();
    assert_eq!(d.log(), ["lock"]);
    // The marker adds no bytes: a door is exactly its log.
    assert_eq!(
        size_of::<door::Door<door::Locked>>(),
        size_of::<Vec<&str>>()
    );
    assert_eq!(size_of::<door::Locked>(), 0);
}

// Exercise 2

#[test]
fn ex2_debug_shows_id_and_state() {
    let j = job::Job::new(7);
    assert_eq!(format!("{j:?}"), "Job#7<queued>");
    let j = j.start();
    assert_eq!(format!("{j:?}"), "Job#7<running>");
    let j = j.finish();
    assert_eq!(format!("{j:?}"), "Job#7<done>");
}

#[test]
fn ex2_state_names() {
    let j = job::Job::new(1);
    assert_eq!(j.state(), "queued");
    let j = j.start();
    assert_eq!(j.state(), "running");
    assert_eq!(j.finish().state(), "done");
}

#[test]
fn ex2_cancel_from_queued_and_running() {
    let early = job::Job::new(8).cancel();
    assert_eq!(format!("{early:?}"), "Job#8<done>");
    let mid = job::Job::new(9).start().cancel();
    assert_eq!(mid.state(), "done");
}

// Exercise 3

#[test]
fn ex3_host_then_port_uses_default_workers() {
    let s = server::ServerBuilder::new()
        .host("localhost")
        .port(8080)
        .build();
    assert_eq!(
        s,
        server::Server {
            host: "localhost".into(),
            port: 8080,
            workers: 4
        }
    );
}

#[test]
fn ex3_port_then_host_with_workers_in_between() {
    let s = server::ServerBuilder::new()
        .port(8080)
        .workers(16)
        .host("localhost")
        .build();
    assert_eq!(
        (s.host.as_str(), s.port, s.workers),
        ("localhost", 8080, 16)
    );
}

#[test]
fn ex3_workers_in_any_state() {
    let s = server::ServerBuilder::new()
        .workers(1)
        .host("h")
        .workers(2)
        .port(1)
        .workers(3)
        .build();
    assert_eq!(s.workers, 3);
}

// Exercise 4

fn new_log() -> upload::Log {
    Rc::new(RefCell::new(Vec::new()))
}

#[test]
fn ex4_typed_commit_returns_total_and_logs() {
    let log = new_log();
    let mut u = upload::Upload::new("a.txt", &log).start();
    u.chunk(10);
    u.chunk(5);
    assert_eq!(u.commit(), 15);
    assert_eq!(*log.borrow(), ["committed a.txt 15"]);
}

#[test]
fn ex4_dropped_upload_aborts() {
    let log = new_log();
    {
        let mut u = upload::Upload::new("b.txt", &log).start();
        u.chunk(3);
    }
    {
        let _pending = upload::Upload::new("p.txt", &log);
    }
    assert_eq!(
        *log.borrow(),
        ["aborted b.txt after 3 bytes", "aborted p.txt after 0 bytes"]
    );
}

#[test]
fn ex4_run_happy_path() {
    let log = new_log();
    let r = upload::run("c.txt", &["start", "chunk 4", "chunk 6", "commit"], &log);
    assert_eq!(r, Ok(10));
    assert_eq!(*log.borrow(), ["committed c.txt 10"]);
}

#[test]
fn ex4_run_rejects_invalid_command_and_aborts() {
    let log = new_log();
    assert_eq!(
        upload::run("d.txt", &["chunk 1"], &log),
        Err("invalid command \"chunk 1\"".to_string())
    );
    assert_eq!(
        upload::run("s.txt", &["start", "start"], &log),
        Err("invalid command \"start\"".to_string())
    );
    assert_eq!(
        *log.borrow(),
        ["aborted d.txt after 0 bytes", "aborted s.txt after 0 bytes"]
    );
}

#[test]
fn ex4_run_input_ends_before_commit() {
    let log = new_log();
    assert_eq!(
        upload::run("e.txt", &["start", "chunk 2"], &log),
        Err("input ended before commit".to_string())
    );
    assert_eq!(*log.borrow(), ["aborted e.txt after 2 bytes"]);
}

#[test]
fn ex4_run_bad_size() {
    let log = new_log();
    assert_eq!(
        upload::run("f.txt", &["start", "chunk 1", "chunk x"], &log),
        Err("bad size x".to_string())
    );
    assert_eq!(*log.borrow(), ["aborted f.txt after 1 bytes"]);
}

#[test]
fn ex4_run_commands_after_commit_are_ignored() {
    // `run` returns at the first commit.
    let log = new_log();
    assert_eq!(
        upload::run("g.txt", &["start", "commit", "start"], &log),
        Ok(0)
    );
    assert_eq!(*log.borrow(), ["committed g.txt 0"]);
}

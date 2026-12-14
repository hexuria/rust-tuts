// Lesson section 3: A quick way to ask the compiler

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    // Send and Sync
    assert_send::<Vec<String>>();
    assert_sync::<Vec<String>>();
    assert_send::<Arc<Mutex<Vec<i32>>>>();
    assert_sync::<Arc<Mutex<Vec<i32>>>>();

    // Send but not Sync
    assert_send::<Cell<i32>>();
    assert_send::<RefCell<i32>>();
    assert_send::<std::sync::mpsc::Receiver<i32>>();

    // Mutex<T> is Sync when T is only Send
    assert_sync::<Mutex<Cell<i32>>>();
    assert_send::<Arc<Mutex<Cell<i32>>>>();
    // RwLock<T> needs T: Send + Sync to be Sync
    assert_sync::<RwLock<Vec<i32>>>();

    // &T is Send iff T is Sync
    assert_send::<&Mutex<i32>>();
    // &mut T is Send iff T is Send
    assert_send::<&mut Cell<i32>>();

    // Sender is Sync since 1.72
    assert_sync::<std::sync::mpsc::Sender<i32>>();

    let _ = Rc::new(1);
    println!("all assertions compiled");
}

// expect-stdout:
// all assertions compiled

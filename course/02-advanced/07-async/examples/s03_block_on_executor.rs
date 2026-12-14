// Lesson section 3: Wakers and a hand-rolled executor

use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

// A waker that unparks the thread running block_on.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(), // sleep until some wake() unparks us
        }
    }
}

// A timer future: the first poll starts a thread that wakes us later.
struct Shared { done: bool, waker: Option<Waker> }

struct Delay { dur: Duration, shared: Option<Arc<Mutex<Shared>>> }

fn delay(dur: Duration) -> Delay { Delay { dur, shared: None } }

impl Future for Delay {
    type Output = ();
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if let Some(shared) = &self.shared {
            let mut s = shared.lock().unwrap();
            if s.done {
                return Poll::Ready(());
            }
            s.waker = Some(cx.waker().clone()); // always keep the newest waker
            return Poll::Pending;
        }
        let shared = Arc::new(Mutex::new(Shared { done: false, waker: Some(cx.waker().clone()) }));
        let remote = Arc::clone(&shared);
        let dur = self.dur;
        thread::spawn(move || {
            thread::sleep(dur);
            let mut s = remote.lock().unwrap();
            s.done = true;
            if let Some(w) = s.waker.take() {
                w.wake();
            }
        });
        self.shared = Some(shared);
        Poll::Pending
    }
}

fn main() {
    let start = Instant::now();
    let out = block_on(async {
        delay(Duration::from_millis(100)).await;
        delay(Duration::from_millis(100)).await;
        "done"
    });
    let ms = start.elapsed().as_millis();
    assert_eq!(out, "done");
    assert!((200..1000).contains(&ms), "{ms}"); // about 200 ms, with slack for slow machines
}

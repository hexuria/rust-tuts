// Lesson section 2: Callback lists: Vec<Box<dyn FnMut>>
// An event bus that owns a list of boxed FnMut closures.

#![allow(dead_code)] // Logout's field is only read through Debug
#[derive(Debug)]
enum Event {
    Login { user: String },
    Logout { user: String },
}

#[derive(Default)]
struct EventBus {
    handlers: Vec<Box<dyn FnMut(&Event)>>,
}

impl EventBus {
    fn subscribe(&mut self, f: impl FnMut(&Event) + 'static) {
        self.handlers.push(Box::new(f));
    }
    fn publish(&mut self, e: &Event) {
        for h in &mut self.handlers {
            h(e);
        }
    }
}

fn main() {
    let mut bus = EventBus::default();

    let mut logins = 0; // moved into the closure below
    bus.subscribe(move |e| {
        if let Event::Login { user } = e {
            logins += 1;
            println!("login #{logins}: {user}");
        }
    });
    bus.subscribe(|e| println!("audit: {e:?}"));

    bus.publish(&Event::Login { user: "ana".into() });
    bus.publish(&Event::Logout { user: "ana".into() });
    bus.publish(&Event::Login { user: "bo".into() });
}

// expect-stdout:
// login #1: ana
// audit: Login { user: "ana" }
// audit: Logout { user: "ana" }
// login #2: bo
// audit: Login { user: "bo" }

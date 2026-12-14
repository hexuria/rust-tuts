// Lesson section 3: Guards: a lifetime that is also a permission

use std::cell::{Ref, RefCell};

struct Settings {
    name: String,
    retries: u32,
}

struct App {
    settings: RefCell<Settings>,
}

impl App {
    fn name(&self) -> Ref<'_, String> {
        Ref::map(self.settings.borrow(), |s| &s.name)
    }
}

fn main() {
    let app = App {
        settings: RefCell::new(Settings { name: "svc".into(), retries: 3 }),
    };
    {
        let n = app.name();
        println!("{} {}", *n, app.settings.try_borrow_mut().is_err()); // svc true
    }
    app.settings.borrow_mut().retries += 1;
    println!("{}", app.settings.borrow().retries); // 4
}

// expect-stdout:
// svc true
// 4

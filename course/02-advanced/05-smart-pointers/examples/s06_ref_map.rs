// Lesson section 6: RefCell: borrow checking at runtime

use std::cell::{Ref, RefCell, RefMut};

struct Config {
    name: String,
    ports: Vec<u16>,
}

struct Server {
    config: RefCell<Config>,
}

impl Server {
    // Return a guard that points at one field, without exposing the RefCell.
    fn name(&self) -> Ref<'_, str> {
        Ref::map(self.config.borrow(), |c| c.name.as_str())
    }
    fn ports_mut(&self) -> RefMut<'_, Vec<u16>> {
        RefMut::map(self.config.borrow_mut(), |c| &mut c.ports)
    }
    fn first_port(&self) -> Option<Ref<'_, u16>> {
        Ref::filter_map(self.config.borrow(), |c| c.ports.first()).ok()
    }
}

fn main() {
    let s = Server { config: RefCell::new(Config { name: "api".into(), ports: vec![] }) };
    println!("first port: {:?}", s.first_port().map(|p| *p));
    s.ports_mut().push(8080);
    println!("{} {:?}", &*s.name(), s.first_port().map(|p| *p));
    let n = s.name();
    println!("mut borrow while name guard alive: {}", s.config.try_borrow_mut().is_err());
    drop(n);
}

// expect-stdout:
// first port: None
// api Some(8080)
// mut borrow while name guard alive: true

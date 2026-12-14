// Lesson section 5: auto-ref and auto-deref for method receivers

struct Counter { n: u32 }
impl Counter {
    fn get(&self) -> u32 { self.n }
    fn inc(&mut self) { self.n += 1; }
}

fn main() {
    let mut c = Counter { n: 0 };
    c.inc();                    // auto-ref:    Counter::inc(&mut c)
    let rc = &mut c;
    rc.inc();                   // reborrow:    Counter::inc(&mut *rc)
    let rrc = &&c;
    assert_eq!(rrc.get(), 2);   // auto-deref:  Counter::get(*rrc)
    let bx = Box::new(Counter { n: 7 });
    assert_eq!(bx.get(), 7);    // through Deref for Box
    let s = String::from("hi");
    assert_eq!(s.to_uppercase(), "HI"); // str::to_uppercase, found via String: Deref<Target = str>
    println!("all assertions passed");
}

// expect-stdout:
// all assertions passed

// Overview section 3: Trait objects and dispatch (exercise solution)

trait Store {
    fn put_str(&mut self, value: String);
    fn put<T: ToString>(&mut self, value: T) where Self: Sized {
        self.put_str(value.to_string());
    }
}
struct Log(Vec<String>);
impl Store for Log { fn put_str(&mut self, v: String) { self.0.push(v); } }
fn main() {
    let mut log = Log(vec![]);
    log.put(5);                       // generic method: fine on a concrete type
    let s: &mut dyn Store = &mut log;
    s.put_str("dyn".to_string());     // dyn-callable method
    assert_eq!(log.0, ["5", "dyn"]);
    println!("ok");
}

// expect-stdout:
// ok

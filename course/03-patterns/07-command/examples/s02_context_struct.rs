// Lesson section 2: The Rust fix: pass the receiver at execute time
// A context struct holding disjoint &mut borrows of one App.

struct App {
    doc: String,
    clipboard: String,
    status: String,
}

struct Ctx<'a> {
    doc: &'a mut String,
    clipboard: &'a mut String,
}

trait Command {
    fn execute(&mut self, cx: &mut Ctx<'_>);
}

struct CutAll;

impl Command for CutAll {
    fn execute(&mut self, cx: &mut Ctx<'_>) {
        *cx.clipboard = std::mem::take(cx.doc);
    }
}

fn main() {
    let mut app = App { doc: "draft".into(), clipboard: String::new(), status: String::new() };
    let mut cmd: Box<dyn Command> = Box::new(CutAll);
    let mut cx = Ctx { doc: &mut app.doc, clipboard: &mut app.clipboard };
    cmd.execute(&mut cx);
    app.status = format!("cut {} bytes", app.clipboard.len()); // cx is dead, app is free again
    println!("{:?} {:?} {}", app.doc, app.clipboard, app.status); // "" "draft" cut 5 bytes
}

// expect-stdout:
// "" "draft" cut 5 bytes

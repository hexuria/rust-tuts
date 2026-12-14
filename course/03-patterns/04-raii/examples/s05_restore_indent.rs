// Lesson section 5: Writing your own guards

use std::ops::{Deref, DerefMut};

struct Printer {
    depth: usize,
    out: String,
}

impl Printer {
    fn line(&mut self, s: &str) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
        self.out.push_str(s);
        self.out.push('\n');
    }

    fn indent(&mut self) -> Indent<'_> {
        self.depth += 1;
        Indent { p: self }
    }
}

struct Indent<'a> {
    p: &'a mut Printer,
}

impl Drop for Indent<'_> {
    fn drop(&mut self) {
        self.p.depth -= 1;
    }
}

impl Deref for Indent<'_> {
    type Target = Printer;
    fn deref(&self) -> &Printer {
        self.p
    }
}

impl DerefMut for Indent<'_> {
    fn deref_mut(&mut self) -> &mut Printer {
        self.p
    }
}

fn main() {
    let mut p = Printer { depth: 0, out: String::new() };
    p.line("fn main() {");
    {
        let mut body = p.indent();
        body.line("if ok {");
        {
            let mut inner = body.indent(); // nests through DerefMut
            inner.line("go();");
        }
        body.line("}");
    }
    p.line("}");
    print!("{}", p.out);
}

// expect-stdout:
// fn main() {
//   if ok {
//     go();
//   }
// }

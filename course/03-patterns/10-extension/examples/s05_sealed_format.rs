// Lesson section 05: Sealed traits: usable, not implementable

pub mod formats {
    mod private {
        pub trait Sealed {}
    }

    /// An output format. This trait is sealed: it cannot be implemented
    /// outside this module (in a real crate: outside this crate).
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
        fn render(&self, rows: &[(&str, i64)]) -> String;
    }

    pub struct Json;
    pub struct Csv;

    impl private::Sealed for Json {}
    impl private::Sealed for Csv {}

    impl Format for Json {
        fn extension(&self) -> &'static str {
            "json"
        }
        fn render(&self, rows: &[(&str, i64)]) -> String {
            let body: Vec<String> = rows.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
            format!("{{{}}}", body.join(","))
        }
    }

    impl Format for Csv {
        fn extension(&self) -> &'static str {
            "csv"
        }
        fn render(&self, rows: &[(&str, i64)]) -> String {
            let lines: Vec<String> = rows.iter().map(|(k, v)| format!("{k},{v}")).collect();
            lines.join(";")
        }
    }
}

// "Downstream" code: it may use the trait freely.
use formats::{Csv, Format, Json};

fn save<F: Format + ?Sized>(f: &F, name: &str, rows: &[(&str, i64)]) -> String {
    format!("{name}.{} <- {}", f.extension(), f.render(rows))
}

fn main() {
    let rows = [("a", 1), ("b", 2)];
    let all: Vec<Box<dyn Format>> = vec![Box::new(Json), Box::new(Csv)];
    for f in &all {
        println!("{}", save(f.as_ref(), "out", &rows));
    }
}

// expect-stdout:
// out.json <- {"a":1,"b":2}
// out.csv <- a,1;b,2

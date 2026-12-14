// Lesson section 05: Sealed traits: usable, not implementable (quiz)

mod formats {
    mod private {
        pub trait Sealed {}
    }
    pub trait Format: private::Sealed {
        fn extension(&self) -> &'static str;
    }
    pub struct Csv;
    impl private::Sealed for Csv {}
    impl Format for Csv {
        fn extension(&self) -> &'static str {
            "csv"
        }
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl<T: formats::Format> Describe for T {
    fn describe(&self) -> String {
        format!("format .{}", self.extension())
    }
}

fn main() {
    println!("{}", formats::Csv.describe());
}

// expect-stdout:
// format .csv

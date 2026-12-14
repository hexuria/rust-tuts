// Lesson section 4: Default methods, supertraits and sealed traits

mod private {
    pub trait Sealed {}
}

pub trait Format: private::Sealed {
    fn ext(&self) -> &'static str;
}

pub struct Json;
pub struct Toml;

impl private::Sealed for Json {}
impl private::Sealed for Toml {}

impl Format for Json {
    fn ext(&self) -> &'static str {
        "json"
    }
}

impl Format for Toml {
    fn ext(&self) -> &'static str {
        "toml"
    }
}

fn main() {}

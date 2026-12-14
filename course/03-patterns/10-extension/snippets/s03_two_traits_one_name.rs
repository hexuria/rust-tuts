// Lesson section 03: Method resolution and name conflicts: two traits, one name
// expect-error: E0034

trait Json {
    fn render(&self) -> String;
}

trait Yaml {
    fn render(&self) -> String;
}

struct Point;

impl Json for Point {
    fn render(&self) -> String {
        "{}".into()
    }
}

impl Yaml for Point {
    fn render(&self) -> String {
        "---".into()
    }
}

fn main() {
    let p = Point;
    println!("{}", p.render());
}

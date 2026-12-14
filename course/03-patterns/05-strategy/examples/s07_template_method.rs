// Lesson section 7: Strategy in std (and template method)

trait Exporter {
    // Required step.
    fn row(&self, name: &str, cents: u64) -> String;
    // Hooks with defaults.
    fn header(&self) -> Option<String> { None }
    fn footer(&self, total: u64) -> String { format!("total: {total}") }

    // The template method: a fixed skeleton calling the steps.
    fn export(&self, rows: &[(&str, u64)]) -> String {
        let mut out = Vec::new();
        out.extend(self.header());
        for &(name, cents) in rows {
            out.push(self.row(name, cents));
        }
        out.push(self.footer(rows.iter().map(|r| r.1).sum()));
        out.join("\n")
    }
}

struct Plain;
struct Csv;

impl Exporter for Plain {
    fn row(&self, name: &str, cents: u64) -> String { format!("{name:<6}{cents:>6}") }
}

impl Exporter for Csv {
    fn header(&self) -> Option<String> { Some("name,cents".into()) }
    fn row(&self, name: &str, cents: u64) -> String { format!("{name},{cents}") }
    fn footer(&self, total: u64) -> String { format!("TOTAL,{total}") }
}

fn main() {
    let rows = [("tea", 450), ("cake", 1200)];
    println!("{}\n---\n{}", Plain.export(&rows), Csv.export(&rows));
}

// expect-stdout:
// tea      450
// cake    1200
// total: 1650
// ---
// name,cents
// tea,450
// cake,1200
// TOTAL,1650

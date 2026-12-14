// Lesson section 5: Blanket impls and coherence (quiz)

struct Local(i32);

impl From<Local> for Vec<i32> {
    fn from(l: Local) -> Vec<i32> {
        vec![l.0]
    }
}

fn main() {}

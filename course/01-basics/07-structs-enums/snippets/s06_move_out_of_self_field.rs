// Lesson section 6 pitfall: a moving binding on a field behind &self
// expect-error: E0507

struct Profile { nickname: Option<String> }

impl Profile {
    fn show(&self) {
        match self.nickname {
            Some(n) => println!("{n}"),
            None => {}
        }
    }
}

fn main() {
    Profile { nickname: None }.show();
}

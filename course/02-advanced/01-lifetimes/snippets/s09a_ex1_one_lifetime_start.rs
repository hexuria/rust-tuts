// Lesson section 9: Exercises (starting point: must fail as the README says)
// expect-error: E0597

struct Pair<'a> {
    key: &'a str,
    value: &'a str,
}

impl<'a> Pair<'a> {
    fn key(&self) -> &'a str {
        self.key
    }
}

fn main() {
    let key_src = String::from("host");
    let k;
    {
        let value_src = String::from("localhost");
        let p = Pair { key: &key_src, value: &value_src };
        assert_eq!(p.value, "localhost");
        k = p.key();
    }
    assert_eq!(k, "host");
}

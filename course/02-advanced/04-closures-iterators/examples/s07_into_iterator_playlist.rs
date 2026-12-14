// Lesson section 7: Implementing your own iterators

struct Playlist {
    songs: Vec<String>,
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.into_iter()
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter()
    }
}

impl<'a> IntoIterator for &'a mut Playlist {
    type Item = &'a mut String;
    type IntoIter = std::slice::IterMut<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.songs.iter_mut()
    }
}

fn main() {
    let mut p = Playlist { songs: vec!["one".into(), "two".into()] };
    for s in &p {
        println!("{s}");
    }
    for s in &mut p {
        s.make_ascii_uppercase();
    }
    let all: Vec<String> = p.into_iter().collect();
    assert_eq!(all, ["ONE", "TWO"]);
}

// expect-stdout:
// one
// two

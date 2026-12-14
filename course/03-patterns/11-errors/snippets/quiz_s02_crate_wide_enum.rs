// Lesson section 02: Designing error enums (quiz)
// expect-error: E0004

#[derive(Debug)]
pub enum Error {
    TooShort, // parse_header fails like this
    BadMagic, // or like this
    DiskFull, // write_body fails like this
    Closed,
    Timeout,
}

pub fn parse_header(bytes: &[u8]) -> Result<u32, Error> {
    match bytes {
        [0x7f, version, _, _, ..] => Ok(u32::from(*version)),
        [_, _, _, _, ..] => Err(Error::BadMagic),
        _ => Err(Error::TooShort),
    }
}

fn main() {
    match parse_header(&[0x7f, 2, 0, 0]) {
        Ok(v) => println!("version {v}"),
        Err(Error::TooShort) => println!("too short"),
        Err(Error::BadMagic) => println!("not our format"),
    }
}

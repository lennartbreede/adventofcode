use std::fs;
use std::io;
use std::path::Path;

pub fn read_input(year: u16, day: u8) -> io::Result<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../inputs")
        .join(year.to_string())
        .join(format!("day_{day:02}.txt"));

    fs::read_to_string(path)
}

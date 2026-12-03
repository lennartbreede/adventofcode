use std::fs;
use std::io;
use std::path::Path;

pub fn read_input(day: u8) -> io::Result<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../inputs/2026")
        .join(format!("day_{day:02}.txt"));

    fs::read_to_string(path)
}

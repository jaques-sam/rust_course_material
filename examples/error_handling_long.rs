#![allow(clippy::question_mark)] // `?` is shown on the next slide

// ANCHOR: slide
use std::fs::File;
use std::io::{self, Read};

fn read_line_from_file() -> Result<String, io::Error> {
    let f = File::open("my_file.txt");
    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut s = String::new();
    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}
// ANCHOR_END: slide

fn main() -> Result<(), io::Error> {
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples"))?;
    match read_line_from_file() {
        Ok(line) => println!("Line is {line}"),
        Err(e) => println!("Failed to read the line from file: {e}"),
    };
    Ok(())
}

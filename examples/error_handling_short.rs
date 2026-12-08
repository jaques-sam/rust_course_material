// ANCHOR: short
use std::fs::File;
use std::io::{self, Read};

fn read_line_from_file() -> Result<String, io::Error> {
    let mut file = File::open("my_file.txt")?;
    let mut line = String::new();
    file.read_to_string(&mut line)?;
    Ok(line)
}
// ANCHOR_END: short

use std::fs;

fn main() -> Result<(), io::Error> {
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/examples"))?;
    println!("Line is {}", read_line_from_file()?);

    // ANCHOR: simply
    // @runtime: path relative to the working directory
    let content: String = fs::read_to_string("my_file.txt")?;
    // @buildtime: path relative to this source file
    let content: &str = include_str!("my_file.txt");
    // ANCHOR_END: simply
    println!("Content is {content}");

    let _ = fs::read_to_string("file_not_found.txt")?; // propagates the error
    Ok(())
}

use std::fs;
use std::io::Result;

pub fn read_input(path: &str) -> Result<String> {
    fs::read_to_string(path)
}

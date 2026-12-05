use std::fs;
use std::io;

// Reads a text file and returns its content as a `String`.
pub fn read_file(file_path: &str) -> io::Result<String> {
    fs::read_to_string(file_path)
}

// Reads a text file and returns its non-empty lines as a `Vec<String>`.
pub fn read_file_lines(file_path: &str) -> io::Result<Vec<String>> {
    let content = read_file(file_path)?;
    let lines = content 
        .lines()
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect();

    Ok(lines)
}

use std::error::Error;

use crate::utils::file_reader::read_file;

const SEQUENCE: &str = "roygbv";

fn count_moves(sequence: &str, program: &str) -> Result<usize, String> {
    let seq: Vec<char> = sequence.chars().collect();
    let len = seq.len();
    let mut pos: usize = 0;
    let mut total_moves: usize = 0;

    for cmd in program.chars() {
        let target = seq
            .iter()
            .position(|&c| c == cmd)
            .ok_or_else(|| format!("Invalid command '{cmd}' not found in sequence '{sequence}'"))?;

        let raw_diff = (target + len - pos) % len;
        let moves = if raw_diff == 0 { len } else { raw_diff };

        total_moves += moves;
        pos = target;
    }

    Ok(total_moves)
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let program: String = read_file("inputs/input02.txt")?;
    let total_moves = count_moves(SEQUENCE, program.trim())?;

    println!("Total moves: {total_moves}");

    Ok(())
}
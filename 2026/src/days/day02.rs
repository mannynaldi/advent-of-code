use std::error::Error;

use crate::utils::file_reader::read_file;

const SEQUENCE: &str = "roygbv";

fn step_distance(pos: usize, target: usize, len: usize) -> usize {
    let raw_diff = (target + len - pos) % len;
    if raw_diff == 0 { len } else { raw_diff }
}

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

        total_moves += step_distance(pos, target, len);
        pos = target;
    }

    Ok(total_moves)
}

fn max_rearranged_moves(sequence: &str, program: &str) -> Result<usize, String> {
    let seq: Vec<char> = sequence.chars().collect();
    let len = seq.len();
    let mut counts = vec![0usize; len];

    for cmd in program.chars() {
        let idx = seq
            .iter()
            .position(|&c| c == cmd)
            .ok_or_else(|| format!("Invalid command '{cmd}' not found in sequence '{sequence}'"))?;
        counts[idx] += 1;
    }

    let total_cmds: usize = counts.iter().sum();
    let mut pos: usize = 0;
    let mut total_moves: usize = 0;

    for _ in 0..total_cmds {
        for dist in (1..=len).rev() {
            let target = (pos + dist) % len;
            if counts[target] > 0 {
                counts[target] -= 1;
                total_moves += dist;
                pos = target;
                break;
            }
        }
    }

    Ok(total_moves)
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    let program: String = read_file("inputs/input02.txt")?;
    let program = program.trim();

    // Part 1
    let part1_moves = count_moves(SEQUENCE, program)?;
    println!("Part 1 - Total moves: {part1_moves}");

    // Part 2
    let part2_moves = max_rearranged_moves(SEQUENCE, program)?;
    println!("Part 2 - Max rearranged moves: {part2_moves}");

    Ok(())
}
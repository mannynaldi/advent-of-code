use std::collections::HashMap;
use std::error::Error;

use crate::utils::file_reader::read_file_lines;

fn product_of_ids(entries: &[(i32, usize)]) -> i64 {
    entries.iter().map(|(num, _)| i64::from(*num)).product()
}

pub fn solve() -> Result<(), Box<dyn Error>> {
    // Part 1
    let lines = read_file_lines("inputs/input1-1.txt")?;

    let mut counts: HashMap<i32, usize> = HashMap::new();
    for line in lines {
        let num: i32 = line.trim().parse()?;
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<(i32, usize)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    let top3 = &entries[..entries.len().min(3)];
    let top3_product = product_of_ids(top3);

    println!("Top 3: {top3:?}");
    println!("Result: {top3_product}");

    // Part 2
    let bottom3 = &entries[entries.len().saturating_sub(3)..];
    let bottom3_product = product_of_ids(bottom3);

    println!("Bottom 3: {bottom3:?}");
    println!("Result: {bottom3_product}");

    Ok(())
}

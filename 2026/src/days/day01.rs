use std::collections::HashMap;
use std::error::Error;

use crate::utils::file_reader::read_file_lines;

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

    let top3_product: i64 = entries
        .iter()
        .take(3)
        .map(|(num, _)| i64::from(*num))
        .product();

    println!("Top 3: {:?}", &entries[..entries.len().min(3)]);
    println!("Result: {top3_product}");

    Ok(())
}

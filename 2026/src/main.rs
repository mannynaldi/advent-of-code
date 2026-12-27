use std::env;
use std::process;

mod days;
mod utils;

fn main() {
    let Some(day) = env::args().nth(1) else {
        eprintln!("Use: cargo run -- <day> (es. cargo run -- 01)");
        process::exit(1);
    };

    let result = match day.as_str() {
        "01" => days::day01::solve(),
        "02" => days::day02::solve(),
        _ => {
            eprintln!("Day '{day}' not yet implemented.");
            process::exit(1);
        }
    };

    if let Err(err) = result {
        eprintln!("Error during execution of day {day}: {err}");
        process::exit(1);
    }
}

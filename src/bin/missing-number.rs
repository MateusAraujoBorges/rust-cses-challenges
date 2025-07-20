use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let n: i32 = line.trim().parse().unwrap();

    line.clear();
    input.read_line(&mut line).unwrap();
    let mut numbers: Vec<i32> = line
        .trim()
        .split_whitespace()
        .map(|s| s.parse::<i32>())
        .map(|r| r.unwrap())
        .collect();

    numbers.sort_unstable();

    for i in 1..=n {
        if numbers.binary_search(&i).is_err() {
            println!("{}", i);
        }
    }
}

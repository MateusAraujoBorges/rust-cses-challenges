use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let n: usize = line.trim().parse().unwrap();
    line.clear();
    input.read_line(&mut line).unwrap();
    let mut numbers: Vec<usize> = line
        .trim()
        .split_whitespace()
        .map(|s| s.parse::<usize>())
        .map(|r| r.unwrap())
        .collect();

    let mut moves = 0;
    for i in 1..n {
        if numbers[i - 1] > numbers[i] {
            moves += numbers[i - 1] - numbers[i];
            numbers[i] = numbers[i - 1];
        }
    }
    println!("{}", moves);
}

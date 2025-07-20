use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let n: i32 = line.trim().parse().unwrap();

    match n {
        1 => println!("1"),
        2 | 3 => println!("NO SOLUTION"),
        _ => {
            (2..=n).step_by(2).for_each(|i| print!("{} ", i));
            (1..=n).step_by(2).for_each(|i| print!("{} ", i));
        }
    };
}

use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let n: u64 = line.trim().parse().unwrap();

    let mut count = 0;
    let mut divisor : u64 = 5;
    loop {
        count += n / divisor;
        divisor *= 5;
        if divisor > n {
            break;
        }
    }  
    println!("{}", count);
}

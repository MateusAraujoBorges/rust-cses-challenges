use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let mut n: u32 = line.trim().parse().unwrap();
    let modulus = 1_000_000_007;
    if n <= 32 {
        println!("{}", (1 << n) % modulus);
        return;
    }

    let mut total: u64 = 1;

    while n > 32 {
        total = ((1 << 32) % modulus) * total % modulus;
        n -= 32;
    }
    if n > 0 {
        total = ((1 << n) % modulus) * total % modulus;
    }
    println!("{}", total);
}

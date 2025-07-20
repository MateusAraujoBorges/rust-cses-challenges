use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let n: u64 = line.trim().parse().unwrap();

    for i in 1..=n {
        match i {
            1 => println!("0"),
            2 => println!("6"),
            _ => {
                let nsquares = i * i;
                let total_positions = nsquares * (nsquares - 1) / 2;
                let attack_moves = (i - 2) * (i - 1) * 2 * 2;
                let result = total_positions - attack_moves;
                println!("{}", result);
            }
        }
    }
}

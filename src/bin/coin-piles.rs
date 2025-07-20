use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let ntests : u32 = line.trim().parse().unwrap();
    for _ in 0..ntests {
        line.clear();
        input.read_line(&mut line).unwrap();
        let mut piles: Vec<u64> = line.trim().split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect(); 
        piles.sort_unstable();
        let lo = piles[0];
        let hi = piles[1];

        if (lo + hi) % 3 != 0 || lo * 2 < hi {
            println!("NO");
        } else {
            println!("YES");
        }
    }
}

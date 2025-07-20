use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let size : u32 = line.trim().parse().unwrap();

    let mut codes = vec![vec![0u8],vec![1u8]];

    for _i in 1..size {
        let mut new_codes = Vec::with_capacity(codes.len() * 2);
        for code in &codes {
            let mut new_code = Vec::with_capacity(code.len() + 1);
            new_code.push(0u8);
            new_code.extend(code.iter());
            new_codes.push(new_code);
        }
        for code in codes.iter().rev() {
            let mut new_code = Vec::with_capacity(code.len() + 1);
            new_code.push(1u8);
            new_code.extend(code.iter());
            new_codes.push(new_code);
        }
        codes = new_codes;
    }
    for code in codes {
        println!("{}", code.iter().map(|&c| (c + b'0') as char).collect::<String>());
    }
}

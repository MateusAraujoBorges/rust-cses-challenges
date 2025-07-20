use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let mut curr: char = ' ';
    let mut count = 0;
    let mut max_count = 0;
    for c in line.chars() {
        if c == curr {
            count += 1;
        } else {
            curr = c;
            max_count = max_count.max(count);
            count = 1;
        }
    }
    max_count = max_count.max(count);
    println!("{}", max_count);
}

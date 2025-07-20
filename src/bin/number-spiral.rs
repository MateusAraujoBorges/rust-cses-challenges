use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let n_tests = line.trim().parse::<i32>().unwrap();

    for _ in 0..n_tests {
        line.clear();
        input.read_line(&mut line).unwrap();
        let mut xy_iter = line
            .trim()
            .split_whitespace()
            .map(|s| s.parse::<u64>().unwrap());
        let y = xy_iter.next().unwrap();
        let x = xy_iter.next().unwrap();

        let mut val: u64 = 0;
        if x >= y {
            if x % 2 != 0 {
                val += u64::pow(x, 2);
                val -= y - 1;
            } else {
                val += u64::pow(x - 1, 2) + 1;
                val += y - 1
            }
        } else {
            if y % 2 == 0 {
                val += u64::pow(y, 2);
                val -= x - 1;
            } else {
                val += u64::pow(y - 1, 2) + 1;
                val += x - 1;
            }
        }
        println!("{}", val);
    }
}

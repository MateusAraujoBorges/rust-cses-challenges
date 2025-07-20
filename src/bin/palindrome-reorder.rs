use std::io::{BufRead, BufReader};
fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let mut counts = [0u32; 26];
    for c in line.trim().chars() {
        counts[(c as u8 - b'A') as usize] += 1;
    }

    let len = line.trim().len();
    let mut palindrome = vec![0 as u8; len];

    let mut pos = 0;
    let mut middle_char = None;
    for i in 0u8..26  {
        let count = counts[i as usize];
        if count % 2 != 0 {
            if middle_char.is_some() {
                println!("NO SOLUTION");
                return;
            } else {
                middle_char = Some(i);
            }
        }
        for _ in 0..(count / 2) {
            palindrome[pos] = i + b'A';
            palindrome[len - pos - 1] = i + b'A';
            pos += 1;
        }
        if middle_char.is_some() {
            palindrome[pos] = middle_char.unwrap() + b'A';
        }
    }
    println!("{}", String::from_utf8(palindrome).unwrap());
}

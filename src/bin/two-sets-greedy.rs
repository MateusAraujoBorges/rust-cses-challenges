use std::io::{BufRead, BufReader};
fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let n: usize = line.trim().parse().unwrap();
    let bign = n as u64;

    if (bign * (bign + 1) / 2) % 2 != 0 {
        println!("NO");
        return;
    }

    let mut assignments: Vec<bool> = vec![false; n + 1];
    let mut target = (bign * (bign + 1)) / 4;
    let mut count = 0;
    // println!("target: {}", target);
    for i in (1..=n).rev() {
        if i as u64 <= target {
            assignments[i] = true;
            target -= i as u64;
            count += 1;
        }
    }

    let mut set1 = String::new();
    let mut set2 = String::new();

    for i in 1..=n {
        if assignments[i] {
            set1.push_str(&format!("{} ", i));
        } else {
            set2.push_str(&format!("{} ", i));
        }
    }

    println!("YES");
    println!("{}\n{}\n{}\n{}", count, set1.trim(), n - count, set2.trim());
}

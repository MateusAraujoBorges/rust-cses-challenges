use std::io::{BufRead, BufReader};

fn main() {
    let mut input = BufReader::new(std::io::stdin());
    let mut line = String::new();
    input.read_line(&mut line).unwrap();

    let n: u32 = line.trim().parse().unwrap();

    // 1 2 3 ->  1 + 2 = 3
    // 1 2 3 4 -> 2 + 3 = 1 + 4
    // 1 2 3 4 5 6 7 ->  7 + 3 + 4 = 2 + 6 + 5 + 1
    // 1 2 3 4 5 6 7 8 9 10 11 -> 1 + 11 + 3 + 9 + 5 + 6 = 2 + 10 + 4 + 8 + 7

    let mut set1 = String::new();
    let mut set2 = String::new();

    if n == 3 {
        println!("YES\n1\n3\n2\n1 2\n");
        return;
    }

    match n % 4 {
        0 => match_perfect(n, &mut set1, &mut set2),
        1 | 2 => println!("NO"),
        3 => match_imperfect(n as usize, &mut set1, &mut set2),
        _ => unreachable!(),
    }
}

fn match_perfect(n: u32, set1: &mut String, set2: &mut String) {
    for i in (1..=n / 2).step_by(2) {
        set1.push_str(&format!("{} {} ", i, n - i + 1));
        set2.push_str(&format!("{} {} ", i + 1, n - i));
    }
    println!("YES");
    println!("{}\n{}\n{}\n{}", n / 2, set1.trim(), n / 2, set2.trim());
}

fn match_imperfect(n: usize, set1: &mut String, set2: &mut String) {
    let mut assignments: Vec<bool> = vec![false; n + 1];
    let middle = (n / 2 + 1) as usize;
    let difference = n / 4;

    for i in (1..middle - 1).step_by(2) {
        assignments[i] = true;
        assignments[n - i + 1] = true;
    }

    if difference % 2 == 1 {
        assignments[middle - 1] = true;
        assignments[middle] = true;
        assignments[middle + 1] = false;
        assignments[difference] = false;
    } else {
        assignments[middle - 1] = false;
        assignments[middle] = false;
        assignments[middle + 1] = true;
        assignments[difference] = true;
    }

    for i in 1..=n {
        if assignments[i] {
            set1.push_str(&format!("{} ", i));
        } else {
            set2.push_str(&format!("{} ", i));
        }
    }

    println!("YES");
    println!(
        "{}\n{}\n{}\n{}",
        if difference % 2 == 1 {
            middle - 1
        } else {
            middle
        },
        set1.trim(),
        if difference % 2 == 0 {
            middle - 1
        } else {
            middle
        },
        set2.trim()
    );
}

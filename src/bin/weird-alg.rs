use std::io::{BufRead, BufReader};

fn main() {
    let input = BufReader::new(std::io::stdin());
    let mut line = "".to_string();
    input.read_line(&mut line).unwrap();

    let mut split = line.split_whitespace();
    let a: i64 = split.next().unwrap().parse().unwrap();

    // store each number in the sequence in a vector
    let mut vec: Vec<i64> = Vec::new();
    vec.push(a);

    let mut tmp: i64 = a;
    while tmp != 1 {
        if tmp % 2 == 0 {
            tmp /= 2;
        } else {
            tmp = 3 * tmp + 1;
        }
        vec.push(tmp);
    }
    // create a string from the elements of the vector separated by spaces
    let result = vec
        .iter()
        .map(|x| x.to_string())
        .collect::<Vec<String>>()
        .join(" ");

    println!("{}", result);
}

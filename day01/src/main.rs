use std::collections::HashMap;

fn solve() {
    let input_str =
        std::fs::read_to_string("src/test/input.txt").expect("Should return input data");

    let mut counter: HashMap<u16, u16> = HashMap::new();
    for input in input_str.split_whitespace() {
        let number: u16 = match input.parse() {
            Ok(num) => num,
            Err(_) => {
                panic!("Ahh!, only numbers are allowed")
            }
        };
        let value = counter.get(&number).unwrap_or(&0);

        if counter.contains_key(&number) {
            counter.insert(number, *value + 1);
        } else {
            counter.insert(number, 0);
        }
    }

    let mut frequency_vec: Vec<(&u16, &u16)> = counter.iter().collect();
    frequency_vec.sort_by(|a, b| b.1.cmp(a.1));
    let mut most_three_output: u32 = 1;
    println!("Most three");
    for (key, value) in frequency_vec.iter().take(3) {
        println!("Key: {}: Value: {}", key, value);
        most_three_output = most_three_output * **key as u32;
    }

    println!("most_three_output: {}", most_three_output);

    println!("\nLeast three");
    let mut least_three_output: u32 = 1;
    for (key, value) in frequency_vec.iter().rev().take(3) {
        println!("Key: {}, Value: {}", key, value);

        least_three_output = least_three_output * **key as u32;
    }

    println!("least_three_output: {}", least_three_output);
}

fn main() {
    println!("Hello, Advent of Code 2026!");

    solve();
}

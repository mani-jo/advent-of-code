use std::collections::HashMap;

fn distance(input: &str) -> i32 {
    let mut waypoints: HashMap<char, u16> = HashMap::new();
    waypoints.insert('r', 1);
    waypoints.insert('o', 2);
    waypoints.insert('y', 3);
    waypoints.insert('g', 4);
    waypoints.insert('b', 5);
    waypoints.insert('v', 6);

    let mut current_pos = 1;
    let mut distance = 0;

    for inp_char in input.chars() {
        let point = waypoints.get(&inp_char).unwrap_or(&0);
        let travel: i32 = (*point as i32 - current_pos + 6) % 6;

        if current_pos == *point as i32 {
            distance += 6;
        } else {
            current_pos = *point as i32;
        }

        distance = travel + distance;

        println!(
            "i: {}, p:{}, t:{}, c:{}, d:{}",
            inp_char, point, travel, current_pos, distance
        );
    }

    distance
}

fn part_two(input: &str) -> String {
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    let mut countpoints: HashMap<char, u16> = HashMap::new();
    let mut new_input = String::new();

    for c in input.chars() {
        let count = countpoints.get(&c).unwrap_or(&0);

        if countpoints.contains_key(&c) {
            countpoints.insert(c, *count + 1);
        } else {
            countpoints.insert(c, 1);
        }
    }

    for &c in &order {
        if let Some(&count) = countpoints.get(&c) {
            for _ in 0..count {
                new_input.push(c);
            }
        }
    }

    new_input
}

fn solve() {
    let input_str = std::fs::read_to_string("test/input.txt")
        .expect("Input String")
        .trim()
        .to_lowercase();

    println!("Part1 Input: {}", input_str.to_string());

    let part_two_input = part_two(&input_str);
    println!("Part2 Input: {}", part_two_input.to_string());

    let dist_part_one = distance(&input_str);
    let dist_part_two = distance(&part_two_input);

    //     let mut waypoints: HashMap<char, u16> = HashMap::new();
    //     waypoints.insert('r', 1);
    //     waypoints.insert('o', 2);
    //     waypoints.insert('y', 3);
    //     waypoints.insert('g', 4);
    //     waypoints.insert('b', 5);
    //     waypoints.insert('v', 6);
    //
    //     let mut current_pos = 1;
    //     let mut distance = 0;
    //
    //     for inp_char in input_str.chars() {
    //         let point = waypoints.get(&inp_char).unwrap_or(&0);
    //         let travel: i32 = (*point as i32 - current_pos + 6) % 6;
    //
    //         if current_pos == *point as i32 {
    //             distance += 6;
    //         } else {
    //             current_pos = *point as i32;
    //         }
    //
    //         distance = travel + distance;
    //     }

    println!("Part1 Distance: {}", dist_part_one);
    println!("Part2 Distance: {}", dist_part_two);
}

fn main() {
    println!("Hello, Advent of Code 2026, Day 02");

    solve();
}

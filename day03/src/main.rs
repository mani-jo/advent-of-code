mod brute_force;
mod optimize_part_2;
mod read_input;

fn main() {
    println!("Hello, Advent of Code 2026, day 03");
    // brute_force::solve();

    optimize_part_2::solve(read_input::read_input());
}

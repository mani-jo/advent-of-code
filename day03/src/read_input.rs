pub fn read_input() -> String {
    std::fs::read_to_string("src/input.txt").expect("input grid")
}

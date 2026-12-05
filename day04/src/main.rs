fn instructions(input: &str) -> usize {
    let bytes = input.as_bytes();
    let n = bytes.len();

    for k in 1..=n {
        let mut ok = true;

        for s in 0..k {
            let mut expected_color: Option<u8> = None;
            let mut i = s;
            while i < n {
                let c = bytes[i];
                if c != b'?' {
                    if let Some(existing) = expected_color {
                        if existing != c {
                            ok = false;
                            break;
                        }
                    } else {
                        expected_color = Some(c);
                    }
                }
                i += k;
            }

            if !ok {
                break;
            }
        }

        if ok {
            return k;
        }
    }

    n
}

fn main() {
    println!("Hello, Advent of Code 2026! Day 04");

    let input_str = std::fs::read_to_string("src/input.txt").expect("input");
    let mut ans = 0;

    let concatenated = input_str
        .trim()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("");

    println!("Part2: {:?}", instructions(&concatenated));

    for line in input_str.split_whitespace() {
        ans += instructions(&line);
    }

    println!("Part1: {}", ans);
}

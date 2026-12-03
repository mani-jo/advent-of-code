use std::collections::HashSet;

pub fn solve(input_str: String) {
    println!("Optimized part 2");

    let mut trees: Vec<(isize, isize)> = Vec::new();
    let mut lookup: HashSet<(isize, isize)> = HashSet::new();

    let mut grid: Vec<Vec<char>> = Vec::new();
    for c in input_str.split_whitespace() {
        grid.push(c.chars().collect());
    }

    for (ri, r) in grid.iter().enumerate() {
        for (ci, _) in r.iter().enumerate() {
            if grid[ri][ci] == '#' {
                trees.push((ri as isize, ci as isize));
                lookup.insert((ri as isize, ci as isize));
            }
        }
    }

    let mut sqs = 0;

    for (i, &(r1, c1)) in trees.iter().enumerate() {
        for (j, &(r2, c2)) in trees.iter().enumerate() {
            if i == j {
                continue;
            }

            let dr = r2 - r1;
            let dc = c2 - c1;

            let c = (r2 + dc, c2 - dr);
            let d = (r1 + dc, c1 - dr);

            if lookup.contains(&c) && lookup.contains(&d) {
                sqs += 1;
            }
        }
    }

    println!("Squares: {}", sqs / 4);
}

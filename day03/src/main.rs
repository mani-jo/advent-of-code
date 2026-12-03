fn solve() {
    let input_str = std::fs::read_to_string("src/input.txt").expect("input grid");
    let mut grid: Vec<Vec<char>> = Vec::new();

    for c in input_str.split_whitespace() {
        grid.push(c.chars().collect());
    }

    let d = grid.len();
    let mut sq = 0;

    for i in 1..d {
        for (ri, r) in grid.iter().enumerate() {
            for (ci, _) in r.iter().enumerate() {
                let nri = ri + i;
                let nci = ci + i;

                if ri < d && ci < d && nri < d && nci < d {
                    if grid[ri][ci] == '#'
                        && grid[ri][nci] == '#'
                        && grid[nri][ci] == '#'
                        && grid[nri][nci] == '#'
                    {
                        sq += 1;
                    }
                }
            }
        }
    }

    for dr in 1..d {
        for dc in 1..d {
            for (ri, r) in grid.iter().enumerate() {
                for (ci, _) in r.iter().enumerate() {
                    let r1 = ri;
                    let c1 = ci;

                    let r2 = ri + dr;
                    let c2 = ci + dc;

                    if ri >= dc {
                        let r3 = r2.saturating_sub(dc);
                        let c3 = c2 + dr;
                        let r4 = r1.saturating_sub(dc);
                        let c4 = c1 + dr;

                        if r1 < d
                            && c1 < d
                            && r2 < d
                            && c2 < d
                            && r3 < d
                            && c3 < d
                            && r4 < d
                            && c4 < d
                        {
                            if grid[r1][c1] == '#'
                                && grid[r2][c2] == '#'
                                && grid[r3][c3] == '#'
                                && grid[r4][c4] == '#'
                            {
                                sq += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("{}", sq);
}

fn main() {
    println!("Hello, Advent of Code 2026, day 03");
    solve();
}

use crate::{
    Day,
    TaskResult::{self, Unsigned},
    util::input_to_grid,
};

pub const PARTS: Day = [part1, part2];

fn part1(input: String) -> TaskResult {
    let grid = input_to_grid(input.as_bytes());

    let (h, w) = grid.dim();

    let mut ans = 0;

    for y1 in 0..h - 1 {
        for x1 in 0..w - 1 {
            if grid[[y1, x1]] == b'.' {
                continue;
            }

            let max_l = (w - x1).min(h - y1);

            for l in 1..max_l {
                let y2 = y1 + l;
                let x2 = x1 + l;

                let other_corners = [[y1, x2], [y2, x1], [y2, x2]];

                if other_corners.into_iter().all(|p| grid[p] == b'#') {
                    ans += 1;
                }
            }
        }
    }

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

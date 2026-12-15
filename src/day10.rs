use std::collections::{BTreeSet, VecDeque};

use ndarray::ArrayView2;

use crate::{
    Day,
    TaskResult::{self, Unsigned},
    util::input_to_grid,
};

pub const PARTS: Day = [part1, part2];

fn parse_input(input: &str) -> impl Iterator<Item = ArrayView2<'_, u8>> {
    input
        .split_inclusive("\n\n")
        .map(|s| input_to_grid(s.as_bytes()))
}

const DIRS: [[isize; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

fn solve_grid(grid: ArrayView2<u8>, start: [usize; 2]) -> u64 {
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    let mut seen = BTreeSet::new();
    seen.insert(start);

    while let Some((pos, n)) = queue.pop_front() {
        for dir in DIRS {
            let y = pos[0].wrapping_add_signed(dir[0]);
            let x = pos[1].wrapping_add_signed(dir[1]);

            if seen.contains(&[y, x]) {
                continue;
            }

            match grid.get([y, x]) {
                Some(b'S') => return n + 1,
                Some(b'.') => {
                    seen.insert([y, x]);
                    queue.push_back(([y, x], n + 1));
                }
                _ => {}
            }
        }
    }

    panic!()
}

fn part1(input: String) -> TaskResult {
    let ans = parse_input(&input)
        .map(|grid| {
            grid.indexed_iter()
                .filter_map(|((y, x), &c)| (c == b'@').then_some([y, x]))
                .map(|pos| solve_grid(grid, pos))
                .sum::<u64>()
        })
        .product();

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

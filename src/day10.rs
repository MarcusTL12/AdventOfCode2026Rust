use std::collections::{BTreeSet, VecDeque};

use arrayvec::ArrayVec;
use ndarray::ArrayView2;

use crate::{Day, TaskResult, util::input_to_grid};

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
    parse_input(&input)
        .map(|grid| {
            grid.indexed_iter()
                .filter_map(|((y, x), &c)| (c == b'@').then_some([y, x]))
                .map(|pos| solve_grid(grid, pos))
                .sum::<u64>()
        })
        .product::<u64>()
        .into()
}

fn broadcast_move(
    grid: ArrayView2<u8>,
    pos: &mut [[usize; 2]],
    [dy, dx]: [isize; 2],
) -> bool {
    let mut finished = true;

    for [y, x] in pos {
        let y2 = y.wrapping_add_signed(dy);
        let x2 = x.wrapping_add_signed(dx);

        match grid.get([y2, x2]) {
            Some(b'S') => {
                *y = y2;
                *x = x2;
            }
            Some(b'.' | b'@') => {
                *y = y2;
                *x = x2;
                finished = false;
            }
            _ => finished &= grid[[*y, *x]] == b'S',
        }
    }

    finished
}

fn _print_grid(grid: ArrayView2<u8>, pos: &[[usize; 2]]) {
    for (y, r) in grid.rows().into_iter().enumerate() {
        for (x, &c) in r.iter().enumerate() {
            if pos.contains(&[y, x]) {
                print!("@");
            } else {
                print!("{}", if c == b'@' { b'_' } else { c } as char);
            }
        }
        println!();
    }
    println!();
}

fn solve_grid_broadcast(grid: ArrayView2<u8>) -> u64 {
    let initial_position: ArrayVec<_, 16> = grid
        .indexed_iter()
        .filter_map(|((y, x), &c)| (c == b'@').then_some([y, x]))
        .collect();

    let mut queue = VecDeque::new();
    queue.push_back((initial_position.clone(), 0));

    let mut seen = BTreeSet::new();
    seen.insert(initial_position.clone());

    while let Some((pos, n)) = queue.pop_front() {
        for dir in DIRS {
            let mut new_pos = pos.clone();
            if broadcast_move(grid, &mut new_pos, dir) {
                return n + 1;
            }

            if seen.contains(&new_pos) {
                continue;
            }

            seen.insert(new_pos.clone());
            queue.push_back((new_pos, n + 1));
        }
    }

    panic!()
}

fn part2(input: String) -> TaskResult {
    parse_input(&input)
        .map(solve_grid_broadcast)
        .product::<u64>()
        .into()
}

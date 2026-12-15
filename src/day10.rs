use std::{
    cmp::Reverse,
    collections::{BTreeSet, VecDeque},
};

use arrayvec::ArrayVec;
use ndarray::{Array2, ArrayView2};
use priority_queue::PriorityQueue;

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
) {
    for [y, x] in pos {
        let y2 = y.wrapping_add_signed(dy);
        let x2 = x.wrapping_add_signed(dx);

        if let Some(b'S' | b'.' | b'@') = grid.get([y2, x2]) {
            *y = y2;
            *x = x2;
        }
    }
}

fn populate_heuristic(grid: ArrayView2<u8>) -> Array2<u16> {
    let mut heuristic = Array2::zeros(grid.dim());

    let mut queue = VecDeque::new();
    let mut seen = BTreeSet::new();

    for stop in grid
        .indexed_iter()
        .filter_map(|((y, x), &c)| (c == b'S').then_some([y, x]))
    {
        queue.push_back((stop, 0));
        seen.insert(stop);
    }

    while let Some((pos, n)) = queue.pop_front() {
        heuristic[pos] = n;

        for dir in DIRS {
            let y = pos[0].wrapping_add_signed(dir[0]);
            let x = pos[1].wrapping_add_signed(dir[1]);

            if seen.contains(&[y, x]) {
                continue;
            }

            if let Some(b'.' | b'@') = grid.get([y, x]) {
                seen.insert([y, x]);
                queue.push_back(([y, x], n + 1));
            }
        }
    }

    heuristic
}

fn solve_grid_broadcast(grid: ArrayView2<u8>) -> u64 {
    let heuristic = populate_heuristic(grid);

    let h =
        |pos: &[[usize; 2]]| pos.iter().map(|&p| heuristic[p]).max().unwrap();

    let initial_position: ArrayVec<_, 16> = grid
        .indexed_iter()
        .filter_map(|((y, x), &c)| (c == b'@').then_some([y, x]))
        .collect();

    let mut queue = PriorityQueue::new();
    queue.push(
        initial_position.clone(),
        Reverse((h(&initial_position) as u64, 0)),
    );

    let mut seen = BTreeSet::new();

    while let Some((pos, Reverse((_, n)))) = queue.pop() {
        if pos.iter().all(|&p| grid[p] == b'S') {
            return n;
        }

        seen.insert(pos.clone());

        for dir in DIRS {
            let mut new_pos = pos.clone();
            broadcast_move(grid, &mut new_pos, dir);

            if seen.contains(&new_pos) {
                continue;
            }

            seen.insert(new_pos.clone());
            queue.push_increase(
                new_pos.clone(),
                Reverse((h(&new_pos) as u64 + n + 1, n + 1)),
            );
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

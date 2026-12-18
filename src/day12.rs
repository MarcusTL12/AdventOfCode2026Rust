use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    num::NonZeroU64,
};

use ndarray::{Array2, ArrayView2};

use crate::{Day, TaskResult, util::input_to_grid};

pub const PARTS: Day = [part1, part2];

fn parse_input(
    input: &str,
) -> impl Iterator<Item = (u8, [ArrayView2<'_, u8>; 2])> {
    input.split_inclusive("\n\n\n").map(|block| {
        let mut it = block.split_inclusive("\n\n");

        let name = it.next().unwrap().as_bytes()[6];

        let recursive = input_to_grid(it.next().unwrap().as_bytes());
        let mundane = input_to_grid(it.next().unwrap().as_bytes());

        (name, [recursive, mundane])
    })
}

const DIRS: [[isize; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

fn solve_mundane(grid: ArrayView2<u8>) -> Array2<Option<NonZeroU64>> {
    let (w, _) = grid.dim();

    let leaves = [[w / 2, 0], [0, w / 2], [w / 2, w - 1], [w - 1, w / 2]];

    let mut distmat = Array2::default([4, 4]);

    let mut queue = VecDeque::new();
    let mut seen = BTreeSet::new();

    for start in 0..4 {
        queue.clear();
        seen.clear();

        queue.push_back((leaves[start], 0));
        seen.insert(leaves[start]);

        while let Some((pos, n)) = queue.pop_front() {
            for dir in DIRS {
                let Some(y) = pos[0].checked_add_signed(dir[0]) else {
                    continue;
                };
                let Some(x) = pos[1].checked_add_signed(dir[1]) else {
                    continue;
                };
                if let Some(b'.') = grid.get([y, x])
                    && !seen.contains(&[y, x])
                {
                    if let Some(i) = leaves
                        .iter()
                        .enumerate()
                        .find_map(|(i, &leaf)| (leaf == [y, x]).then_some(i))
                    {
                        distmat[[start, i]] = NonZeroU64::try_from(n + 1).ok();
                    }
                    queue.push_back(([y, x], n + 1));
                    seen.insert([y, x]);
                }
            }
        }
    }

    distmat
}

fn part1(input: String) -> TaskResult {
    let mut rooms_rec = BTreeMap::new();
    let mut distmats = BTreeMap::new();

    for (name, [rec, mun]) in parse_input(&input) {
        rooms_rec.insert(name, rec);
        distmats.insert(name, solve_mundane(mun));
    }

    todo!()
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

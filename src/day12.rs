use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, VecDeque},
};

use ndarray::ArrayView2;
use priority_queue::PriorityQueue;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

use crate::{
    Day,
    TaskResult::{self, Unsigned},
    util::input_to_grid,
};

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

type DistMat = BTreeMap<usize, BTreeMap<usize, u64>>;

fn solve_mundane(grid: ArrayView2<u8>) -> DistMat {
    let (w, _) = grid.dim();

    let leaves = [[w / 2, 0], [0, w / 2], [w / 2, w - 1], [w - 1, w / 2]];

    let mut distmat = DistMat::new();

    let mut queue = VecDeque::new();
    let mut seen = BTreeSet::new();

    for start in 0..3 {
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
                    if let Some(i) =
                        leaves.iter().enumerate().skip(start + 1).find_map(
                            |(i, &leaf)| (leaf == [y, x]).then_some(i),
                        )
                    {
                        distmat.entry(start).or_default().insert(i, n + 1);
                        distmat.entry(i).or_default().insert(start, n + 1);
                    }
                    queue.push_back(([y, x], n + 1));
                    seen.insert([y, x]);
                }
            }
        }
    }

    distmat
}

fn pos_to_outer_ind(
    n: usize,
    k: usize,
    ([y, x], i): ([usize; 2], usize),
) -> Option<usize> {
    let side = i / n;

    if x == 0 && side == 0 {
        Some(y * n + i)
    } else if y == 0 && side == 1 {
        Some(k * n + x * n + (i - n))
    } else if x == k - 1 && side == 2 {
        Some(2 * k * n + y * n + (i - 2 * n))
    } else if y == k - 1 && side == 3 {
        Some(3 * k * n + x * n + (i - 3 * n))
    } else {
        None
    }
}

fn promote_distmat(
    n: usize, // height of layer below
    room_rec: ArrayView2<u8>,
    prev_distmats: &BTreeMap<u8, DistMat>,
) -> DistMat {
    let (k, _) = room_rec.dim();

    let new_n = n * k;

    let mut queue = PriorityQueue::new();
    let mut seen = BTreeSet::new();

    // let targets: BTreeMap<_, _> = (1..(4 * new_n))
    //     .map(|i| {
    //         let side = i / new_n;
    //         let ind_in_side = i % new_n;

    //         let sub_room = ind_in_side / n;
    //         let ind_along_sub_room = ind_in_side % n;
    //         let ind_in_sub_room = ind_along_sub_room + n * side;

    //         let sub_room_ind = match side {
    //             0 => [sub_room, 0],
    //             1 => [0, sub_room],
    //             2 => [sub_room, k - 1],
    //             3 => [k - 1, sub_room],
    //             _ => unreachable!(),
    //         };

    //         let target_pos = (sub_room_ind, ind_in_sub_room);

    //         (target_pos, i)
    //     })
    //     .collect();

    // for (&pos, &i) in &targets {
    //     assert_eq!(Some(i), pos_to_outer_ind(n, k, pos));
    // }

    // println!("targets: {targets:?}");

    let mut distmat = DistMat::new();

    for start in 0..(4 * new_n - 1) {
        queue.clear();
        seen.clear();

        let side = start / new_n;
        let ind_in_side = start % new_n;

        let sub_room = ind_in_side / n;
        let ind_along_sub_room = ind_in_side % n;
        let ind_in_sub_room = ind_along_sub_room + n * side;

        let sub_room_ind = match side {
            0 => [sub_room, 0],
            1 => [0, sub_room],
            2 => [sub_room, k - 1],
            3 => [k - 1, sub_room],
            _ => unreachable!(),
        };

        let start_pos = (sub_room_ind, ind_in_sub_room);

        // println!("\n{start}");
        // println!("start_pos: {start_pos:?}");

        queue.push(start_pos, Reverse(0u64));

        while let Some((pos, Reverse(l))) = queue.pop() {
            // println!("pos: {pos:?}");

            seen.insert(pos);
            if let Some(target) = pos_to_outer_ind(n, k, pos)
                && target > start
            {
                distmat.entry(start).or_default().insert(target, l);
                distmat.entry(target).or_default().insert(start, l);
            }

            if let Some(row) = prev_distmats[&room_rec[pos.0]].get(&pos.1) {
                for (&other_ind, &dist) in row {
                    let new_pos = (pos.0, other_ind);
                    if !seen.contains(&new_pos)
                        && room_rec.get(new_pos.0).is_some()
                    {
                        // println!("Type 1 pos: {new_pos:?}");
                        queue.push_increase(new_pos, Reverse(l + dist));
                    }
                }
            }

            let side = pos.1 / n;

            let other_side = match side {
                0 => 2,
                1 => 3,
                2 => 0,
                3 => 1,
                _ => unreachable!(),
            };

            let new_pos = (
                match side {
                    0 => [pos.0[0], pos.0[1].wrapping_sub(1)],
                    1 => [pos.0[0].wrapping_sub(1), pos.0[1]],
                    2 => [pos.0[0], pos.0[1] + 1],
                    3 => [pos.0[0] + 1, pos.0[1]],
                    _ => unreachable!(),
                },
                (pos.1 - n * side) + n * other_side,
            );

            if !seen.contains(&new_pos) && room_rec.get(new_pos.0).is_some() {
                // println!("Type 2 pos: {new_pos:?}");
                queue.push_increase(new_pos, Reverse(l + 1));
            }
        }
    }

    distmat
}

fn promote_distmats(
    n: usize, // height of layer below
    rooms_rec: &BTreeMap<u8, ArrayView2<u8>>,
    prev_distmats: &BTreeMap<u8, DistMat>,
) -> BTreeMap<u8, DistMat> {
    rooms_rec
        .par_iter()
        .map(|(&name, room)| {
            (name, promote_distmat(n, room.view(), prev_distmats))
        })
        .collect()
}

fn part1(input: String) -> TaskResult {
    let mut rooms_rec = BTreeMap::new();
    let mut distmats = BTreeMap::new();

    for (name, [rec, mun]) in parse_input(&input) {
        rooms_rec.insert(name, rec);
        distmats.insert(name, solve_mundane(mun));
    }

    let k = rooms_rec.first_key_value().unwrap().1.dim().0;

    for i in 0..=7 {
        distmats = promote_distmats(k.pow(i), &rooms_rec, &distmats);

        dbg!(i);
        for (&name, dm) in &distmats {
            println!("'{}' => {dm:?}", name as char);
        }
        println!();
    }

    let final_distmat = promote_distmat(k.pow(8), rooms_rec[&b'T'], &distmats);

    let n = k.pow(9);

    let left_edge = 0..n;
    let right_edge = (2 * n)..(3 * n);

    let &ans = final_distmat
        .iter()
        .take_while(|(k, _)| left_edge.contains(k))
        .flat_map(|(_, v)| v.iter().filter(|(k, _)| right_edge.contains(k)))
        .map(|(_, l)| l)
        .min()
        .unwrap();

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

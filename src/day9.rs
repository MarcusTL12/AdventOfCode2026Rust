use std::cmp::Reverse;

use ndarray::{ArrayView2, ArrayViewMut2};
use priority_queue::PriorityQueue;

use crate::{
    Day,
    TaskResult::{self, Unsigned},
    util::input_to_grid_mut,
};

pub const PARTS: Day = [part1, part2];

const TILES: [u8; 8] = *b"|-F7LJ.#";

// Order of traces:
// |, -, F, 7, L, J, ., #
const ALLOWED_CONNECTIONS: [u8; 8] = [
    0b0101, 0b1010, 0b1001, 0b0011, 0b1100, 0b0110, 0b1111, 0b0000,
];

const FORCED_CONNECTIONS: [u8; 8] = [
    0b0101, 0b1010, 0b1001, 0b0011, 0b1100, 0b0110, 0b0000, 0b0000,
];

// Order: up, right, down, left
const CONNECTIONS_MASK: [u8; 4] = [0b110001, 0b010110, 0b001101, 0b101010];

fn narrow_allowed(connections: u8) -> u8 {
    !(0..4)
        .filter_map(|i| {
            (!(connections.bit(i))).then_some(CONNECTIONS_MASK[i as usize])
        })
        .fold(0, |a, b| a | b)
}

fn narrow_forced(connections: u8) -> u8 {
    (0..4)
        .filter_map(|i| {
            connections.bit(i).then_some(CONNECTIONS_MASK[i as usize])
        })
        .fold(0b111111, |a, b| a & b)
}

fn connected(dir: u8, tile: u8) -> [bool; 2] {
    debug_assert!(dir < 4);
    debug_assert!(tile < 8);

    unsafe {
        [
            ALLOWED_CONNECTIONS
                .get_unchecked(tile as usize)
                .bit(dir as u32),
            FORCED_CONNECTIONS
                .get_unchecked(tile as usize)
                .bit(dir as u32),
        ]
    }
}

const DIRS: [[isize; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

fn gridget(grid: ArrayView2<u8>, p: [usize; 2], d: [isize; 2]) -> Option<u8> {
    match grid.get([
        p[0].checked_add_signed(d[0])?,
        p[1].checked_add_signed(d[1])?,
    ])? {
        b'|' => Some(0),
        b'-' => Some(1),
        b'F' => Some(2),
        b'7' => Some(3),
        b'L' => Some(4),
        b'J' => Some(5),
        b'.' => Some(6),
        _ => None,
    }
}

fn find_options(grid: ArrayView2<u8>, p: [usize; 2]) -> u8 {
    let mut allowed_connections: u8 = 0;
    let mut forced_connections: u8 = 0;

    for (k, tile) in DIRS
        .into_iter()
        .enumerate()
        .filter_map(|(k, d)| gridget(grid.view(), p, d).map(|c| (k, c)))
    {
        let [allowed, forced] = connected(k as u8, tile);
        allowed_connections = allowed_connections.set_bit(k as u32, allowed);
        forced_connections = forced_connections.set_bit(k as u32, forced);
    }

    let possible_allowed = narrow_allowed(allowed_connections);
    let possible_forced = narrow_forced(forced_connections);
    // [possible_forced, possible_allowed]
    possible_allowed & possible_forced
}

fn do_pass(mut grid: ArrayViewMut2<u8>) -> bool {
    let (h, w) = grid.dim();

    let mut did_something = false;

    for i in 0..h {
        for j in 0..w {
            if grid[[i, j]] != b'.' {
                continue;
            }

            let possible = find_options(grid.view(), [i, j]);
            // let possible = forced & allowed;

            if possible.count_ones() == 1 {
                did_something = true;

                debug_assert!(possible.trailing_zeros() < 8);
                grid[[i, j]] = *unsafe {
                    TILES.get_unchecked(possible.trailing_zeros() as usize)
                };
            }
        }
    }

    did_something
}

fn compute_printing_cost(grid: ArrayView2<u8>) -> u64 {
    grid.into_indexed_iter()
        .map(|((i, j), &c)| {
            let base = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };

            let factor = 1 + i as u64 + j as u64 * 1000;

            base * factor
        })
        .sum()
}

fn part1(mut input: String) -> TaskResult {
    let mut grid = input_to_grid_mut(unsafe { input.as_bytes_mut() });

    while do_pass(grid.view_mut()) {}

    Unsigned(compute_printing_cost(grid.view()))
}

fn check_for_small_loop(grid: ArrayView2<u8>, start: [usize; 2]) -> bool {
    let mut pos = start;

    let mut prevdir = 4;

    loop {
        let Some(tile) = gridget(grid.view(), pos, [0; 2]) else {
            break false;
        };

        let connections = FORCED_CONNECTIONS[tile as usize];

        // invert connection
        let connections = (connections >> 2) | ((connections & 0b11) << 2);

        let dir_i = (0..4)
            .find(|&i| connections.bit(i) && (i + 2) % 4 != prevdir)
            .unwrap();

        prevdir = dir_i;

        let dir = DIRS[dir_i as usize];

        let Some(0..=5) = gridget(grid.view(), pos, dir) else {
            break false;
        };

        pos[0] = pos[0].wrapping_add_signed(dir[0]);
        pos[1] = pos[1].wrapping_add_signed(dir[1]);

        if pos == start {
            break grid.iter().any(|&x| x == b'.');
        }
    }
}

fn solve(
    mut grid: ArrayViewMut2<u8>,
    queue: &mut PriorityQueue<[usize; 2], (Reverse<u8>, u8)>,
) -> bool {
    let Some((pos, (_, options))) = queue.pop() else {
        return true;
    };

    for k in (0..6).filter(|&k| options.bit(k)) {
        // Guess tile
        grid[pos] = TILES[k as usize];

        // println!("{pos:?}, {options:06b}, {k}, {}", TILES[k as usize] as char);
        // printgrid(grid.view(), Some(pos));

        if check_for_small_loop(grid.view(), pos) {
            // println!("Small loop detected!");
            grid[pos] = b'.';
            continue;
        }

        let mut old_options = [None; 4];
        // Update priorities of neighbours
        for (id, d) in DIRS.iter().enumerate() {
            let Some(i) = pos[0].checked_add_signed(d[0]) else {
                continue;
            };
            let Some(j) = pos[1].checked_add_signed(d[1]) else {
                continue;
            };
            let Some(b'.') = grid.get([i, j]) else {
                continue;
            };

            let new_options = find_options(grid.view(), [i, j]);

            // Save old options to be able to reverse step if fail
            old_options[id] = queue.change_priority(
                &[i, j],
                (Reverse(new_options.count_ones() as u8), new_options),
            );
        }

        if solve(grid.view_mut(), queue) {
            // Guess led to solvable state, propagete up
            return true;
        } else {
            // Guess did not lead to solvable state, undo and try next option
            grid[pos] = b'.';
            for (id, d) in DIRS.iter().enumerate() {
                let Some(i) = pos[0].checked_add_signed(d[0]) else {
                    continue;
                };
                let Some(j) = pos[1].checked_add_signed(d[1]) else {
                    continue;
                };
                let Some(b'.') = grid.get([i, j]) else {
                    continue;
                };

                if let Some(old) = old_options[id] {
                    queue.push([i, j], old);
                }
            }
        }
    }

    // All options led to non solvable states, so board is insolvable
    false
}

fn _printgrid(grid: ArrayView2<u8>, highlight: Option<[usize; 2]>) {
    for (i, r) in grid.rows().into_iter().enumerate() {
        for (j, &x) in r.iter().enumerate() {
            if Some([i, j]) == highlight {
                print!("\x1b[31m{}\x1b[0m", x as char);
            } else {
                print!("{}", x as char);
            }
        }
        println!();
    }
    println!();
}

fn part2(mut input: String) -> TaskResult {
    let mut grid = input_to_grid_mut(unsafe { input.as_bytes_mut() });

    // printgrid(grid.view(), None);

    let mut queue = PriorityQueue::new();

    for ((i, j), &c) in grid.indexed_iter() {
        if c == b'.' {
            let options = find_options(grid.view(), [i, j]);

            queue.push([i, j], (Reverse(options.count_ones() as u8), options));
        }
    }

    assert!(solve(grid.view_mut(), &mut queue));

    // printgrid(grid.view(), None);

    Unsigned(compute_printing_cost(grid.view()))
}

use ndarray::{ArrayView2, ArrayViewMut2};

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

fn do_pass(mut grid: ArrayViewMut2<u8>) -> bool {
    fn gridget(
        grid: ArrayView2<u8>,
        p: [usize; 2],
        d: [isize; 2],
    ) -> Option<u8> {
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

    let (h, w) = grid.dim();

    const DIRS: [[isize; 2]; 4] = [[-1, 0], [0, 1], [1, 0], [0, -1]];

    let mut did_something = false;

    for i in 0..h {
        for j in 0..w {
            if grid[[i, j]] != b'.' {
                continue;
            }

            let mut allowed_connections: u8 = 0;
            let mut forced_connections: u8 = 0;

            for (k, tile) in
                DIRS.into_iter().enumerate().filter_map(|(k, d)| {
                    gridget(grid.view(), [i, j], d).map(|c| (k, c))
                })
            {
                let [allowed, forced] = connected(k as u8, tile);
                allowed_connections =
                    allowed_connections.set_bit(k as u32, allowed);
                forced_connections =
                    forced_connections.set_bit(k as u32, forced);
            }

            let possible_allowed = narrow_allowed(allowed_connections);
            let possible_forced = narrow_forced(forced_connections);
            let possible = possible_forced & possible_allowed;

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

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

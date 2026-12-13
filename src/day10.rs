use ndarray::ArrayView2;

use crate::{Day, TaskResult, util::input_to_grid};

pub const PARTS: Day = [part1, part2];

fn parse_input(input: &str) -> impl Iterator<Item = ArrayView2<'_, u8>> {
    input
        .split_inclusive("\n\n")
        .map(|s| input_to_grid(s.as_bytes()))
}

fn part1(input: String) -> TaskResult {
    for grid in parse_input(&input) {
        println!("{grid}");
    }

    todo!()
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

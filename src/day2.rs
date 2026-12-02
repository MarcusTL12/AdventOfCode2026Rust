use crate::{
    Day,
    TaskResult::{self, Unsigned},
};

pub const PARTS: Day = [part1, part2];

fn part1(input: String) -> TaskResult {
    let mut it = b"roygbv".iter().cloned().cycle();

    it.next();

    let ans: usize = input
        .bytes()
        .take_while(|c| c.is_ascii_alphabetic())
        .map(|c| it.by_ref().take_while(|&x| x != c).count() + 1)
        .sum();

    Unsigned(ans as u64)
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

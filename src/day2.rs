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

fn part2(mut input: String) -> TaskResult {
    unsafe { input.as_bytes_mut() }.sort_by_key(|c| match c {
        b'r' => 1,
        b'o' => 6,
        b'y' => 5,
        b'g' => 4,
        b'b' => 3,
        b'v' => 2,
        _ => 7,
    });

    part1(input)
}

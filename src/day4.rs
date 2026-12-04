use crate::{
    Day,
    TaskResult::{self, Unsigned},
};

pub const PARTS: Day = [part1, part2];

fn identify_free_variables<I: Iterator<Item = u8>>(
    len: usize,
    target: I,
) -> Option<Vec<u8>> {
    let mut instructions = vec![b'?'; len];

    for (i, x) in (0..len).cycle().zip(target) {
        match (instructions[i], x) {
            (_, b'?') => {}
            (b'?', x) => instructions[i] = x,
            (a, b) => {
                if a != b {
                    return None;
                }
            }
        }
    }

    Some(instructions)
}

fn part1(input: String) -> TaskResult {
    let ans = input
        .lines()
        .map(|l| l.as_bytes())
        .map(|l| {
            (1..)
                .find(|&len| {
                    identify_free_variables(len, l.iter().cloned()).is_some()
                })
                .unwrap() as u64
        })
        .sum();

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    let ans = (1..)
        .find(|&len| {
            identify_free_variables(
                len,
                input.as_bytes().iter().filter(|&&x| x != b'\n').cloned(),
            )
            .is_some()
        })
        .unwrap() as u64;

    Unsigned(ans)
}

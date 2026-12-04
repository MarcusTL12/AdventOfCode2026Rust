use std::cmp::Reverse;

use priority_queue::PriorityQueue;

use crate::{
    Day,
    TaskResult::{self, Unsigned},
};

pub const PARTS: Day = [part1, part2];

fn part1(input: String) -> TaskResult {
    let mut q = PriorityQueue::new();

    for x in input.lines().map(|l| l.parse::<u32>().unwrap()) {
        if !q.change_priority_by(&x, |n| *n += 1) {
            q.push(x, 1u32);
        }
    }

    let ans = q
        .into_sorted_iter()
        .take(3)
        .map(|(x, _)| x as u64)
        .product();

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    let mut q = PriorityQueue::new();

    for x in input.lines().map(|l| l.parse::<u16>().unwrap()) {
        if !q.change_priority_by(&x, |Reverse(n)| *n += 1) {
            q.push(x, Reverse(1u32));
        }
    }

    let ans = q
        .into_sorted_iter()
        .take(3)
        .map(|(x, _)| x as u64)
        .product();

    Unsigned(ans)
}

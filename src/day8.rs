use std::collections::BTreeMap;

use crate::{Day, TaskResult};

pub const PARTS: Day = [part1, part2];

fn parse_input(input: &str) -> (&[u8], usize, usize) {
    let mut l = input
        .lines()
        .map(|l| l.split_ascii_whitespace().last().unwrap());

    let seed = l.next().unwrap().as_bytes();
    let start = l.next().unwrap().parse().unwrap();
    let len = l.next().unwrap().parse().unwrap();

    (seed, start, len)
}

fn extend(password: &mut Vec<u8>, min_len: usize) {
    let mut buf = Vec::new();

    for i in 0.. {
        for &x in &password[i..i + i + 1] {
            buf.push(x);
        }

        while let Some(x) = buf.pop() {
            password.push(x);
        }

        if password.len() >= min_len {
            break;
        }
    }
}

fn part1(input: String) -> TaskResult {
    let (seed, start, len) = parse_input(&input);

    let mut extended = seed.to_vec();
    extend(&mut extended, start + len);

    let password = str::from_utf8(&extended[start - 1..start - 1 + len])
        .unwrap()
        .to_owned();

    TaskResult::generic(password)
}

// 0 =>  0
// 1 =>  1,  2
// 2 =>  3,  4,  5
// 3 =>  6,  7,  8,  9
// 4 => 10, 11, 12, 13, 14

// First index of block: i => (i * (i + 1)) / 2
// t(i) = (i * (i + 1)) / 2

// -s, ... -1, 0, 1, 2, 3, 4, 5, ...
// |--------| => seed
//             - => block 0
//                |--| => block 1
//                      |-----| => block 2

// c[0]  = c[0 - s] |-> block 0
//
// c[1]  = c[2 - s] |
// c[2]  = c[1 - s] |-> block 1
//
// c[3]  = c[4 - s] |
// c[4]  = c[3 - s] |-> block 2
// c[5]  = c[2 - s] |
//
// c[6]  = c[6 - s] |
// c[7]  = c[5 - s] |
// c[8]  = c[4 - s] |-> block 3
// c[9]  = c[3 - s] |
//
// c[10] = c[8 - s] |
// c[11] = c[7 - s] |
// c[12] = c[6 - s] |-> block 4
// c[13] = c[5 - s] |
// c[14] = c[4 - s] |
// ...
// c[t(i) + 0]     = c[i + i - s]     |
// c[t(i) + 1]     = c[i + i - 1 - s] |
//                ...                 |-> block i
// c[t(i) + i - 1] = c[i + 1 - s]     |
// c[t(i) + i - 0] = c[i + 0 - s]     |

// c[t(i) + j] = c[2i - j - s]

// k = t(i) + j, 0 <= j <= i
// Need to reverse this relation:
// given k, find i and j
// t(i) <= k < t(i + 1)

// t = (i * (i + 1)) / 2
// 2t = (i * (i + 1)) = i^2 + i
// i^2 + i - 2t = 0
// i = (-1 + sqrt(1 + 8t)) / 2

fn find_ij(k: u64) -> [u64; 2] {
    let i = ((1 + 8 * k).isqrt() - 1) / 2;
    let t = (i * (i + 1)) / 2;

    let j = k - t;

    [i, j]
}

fn find_rec(memo: &mut BTreeMap<i64, u8>, s: u64, k: i64) -> u8 {
    if let Some(&v) = memo.get(&k) {
        return v;
    }

    // all negative keys are pre-populated into the memo
    let [i, j] = find_ij(k as u64);

    let v = find_rec(memo, s, (i as i64 * 2).strict_sub_unsigned(j + s));

    memo.insert(k, v);

    v
}

fn part2(input: String) -> TaskResult {
    let (seed, start, len) = parse_input(&input);

    let mut memo = seed
        .iter()
        .enumerate()
        .map(|(i, &v)| (i as i64 - seed.len() as i64, v))
        .collect();

    let mut ans = String::new();

    const OFFSET: usize = 100000000000000;

    for k in start - 1 + OFFSET..start - 1 + OFFSET + len {
        ans.push(find_rec(
            &mut memo,
            seed.len() as u64,
            k as i64 - seed.len() as i64,
        ) as char);
    }

    TaskResult::generic(ans)
}

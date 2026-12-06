use std::collections::BTreeSet;

use crate::{
    Day,
    TaskResult::{self, Unsigned},
};

pub const PARTS: Day = [part1, part2];

fn append(x: u64, d: u8) -> u64 {
    x * 10 + (d as u64)
}

fn mul(x: u64, d: u8) -> u64 {
    x * (d as u64)
}

fn div(x: u64, d: u8) -> u64 {
    x / (d as u64)
}

fn oct(mut x: u64) -> u64 {
    let mut acc = 0;
    let mut bas = 1;

    while x != 0 {
        let d = x % 8;
        x /= 8;

        acc += bas * d;
        bas *= 10;
    }

    acc
}

fn repl_digit(f: u8, t: u8, mut x: u64) -> u64 {
    if f == 0 && x == 0 {
        return t as u64;
    }

    let mut acc = 0;
    let mut bas = 1;

    while x != 0 {
        let mut d = x % 10;
        if d == f as u64 {
            d = t as u64;
        }
        x /= 10;

        acc += bas * d;
        bas *= 10;
    }

    acc
}

fn bksp(x: u64) -> u64 {
    x / 10
}

#[derive(Debug)]
enum Button {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        use Button::*;

        let parse_u8 =
            |a: &[u8]| a.iter().fold(0, |acc, d| acc * 10 + (d - b'0'));

        match value.as_bytes() {
            b"[oct]" => Oct,
            b"[bksp]" => Bksp,
            [b'[', b'*', a @ .., b']'] => Mul(parse_u8(a)),
            [b'[', b'/', a @ .., b']'] => Div(parse_u8(a)),
            [b'[', a, b'-', b'>', b, b']'] => Replace(a - b'0', b - b'0'),
            [b'[', a, b']'] => Append(a - b'0'),
            _ => panic!(),
        }
    }
}

impl Button {
    fn press(&self, x: u64) -> u64 {
        use Button::*;

        match self {
            Append(d) => append(x, *d),
            Mul(a) => mul(x, *a),
            Div(a) => div(x, *a),
            Replace(a, b) => repl_digit(*a, *b, x),
            Oct => oct(x),
            Bksp => bksp(x),
        }
    }
}

fn part1(input: String) -> TaskResult {
    let buttons: Vec<_> =
        input.split_ascii_whitespace().map(Button::from).collect();

    let mut reached = BTreeSet::new();

    reached.insert(0);

    for b1 in &buttons {
        let x = b1.press(0);
        reached.insert(x);

        for b2 in &buttons {
            let x = b2.press(x);
            reached.insert(x);

            for b3 in &buttons {
                let x = b3.press(x);
                reached.insert(x);
            }
        }
    }

    let ans = reached.into_iter().sum();

    Unsigned(ans)
}

fn part2(input: String) -> TaskResult {
    let buttons: Vec<_> =
        input.split_ascii_whitespace().map(Button::from).collect();

    let mut queue = BTreeSet::new();
    let mut seen = BTreeSet::new();

    queue.insert(0);

    while let Some(x) = queue.pop_first() {
        seen.insert(x);
        for b in &buttons {
            let x = b.press(x);

            if x >= 10000 {
                continue;
            }

            if !seen.contains(&x) {
                queue.insert(x);
            }
        }
    }

    let ans = seen.into_iter().sum();

    Unsigned(ans)
}

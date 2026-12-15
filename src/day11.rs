use std::{
    collections::{BTreeSet, HashSet},
    mem,
};

use crate::{
    Day,
    TaskResult::{self, Signed, Unsigned},
};

pub const PARTS: Day = [part1, part2];

#[derive(Debug, Clone, Copy)]
enum Expression {
    Add(i64),
    Sub(i64),
}

#[derive(Debug, Clone, Copy)]
enum Conditional {
    Unconditional,
    Greater(i64),
    Less(i64),
}

fn parse_line(l: &str) -> (Expression, Conditional) {
    let mut terms = l.split_ascii_whitespace();

    assert_eq!(Some("acc"), terms.next());
    assert_eq!(Some("="), terms.next());

    let ex = match terms.next().unwrap() {
        "acc" => {
            assert_eq!(Some("+"), terms.next());
            Expression::Add(terms.next().unwrap().parse().unwrap())
        }
        x => {
            assert_eq!(Some("-"), terms.next());
            assert_eq!(Some("acc"), terms.next());
            Expression::Sub(x.parse().unwrap())
        }
    };

    let cn = match terms.next() {
        Some("if") => {
            assert_eq!(Some("acc"), terms.next());
            let cmp = terms.next().unwrap();
            let x = terms.next().unwrap().parse().unwrap();
            match cmp {
                ">" => Conditional::Greater(x),
                "<" => Conditional::Less(x),
                _ => panic!(),
            }
        }
        None => Conditional::Unconditional,
        _ => panic!(),
    };

    (ex, cn)
}

impl Expression {
    fn eval(self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc + x,
            Self::Sub(x) => x - acc,
        }
    }

    fn eval_range(self, acc: [i64; 2]) -> [i64; 2] {
        match self {
            Self::Add(x) => acc.map(|y| y + x),
            Self::Sub(x) => [x - acc[1], x - acc[0]],
        }
    }
}

impl Conditional {
    fn eval(self, acc: i64) -> bool {
        match self {
            Self::Unconditional => true,
            Self::Greater(x) => acc > x,
            Self::Less(x) => acc < x,
        }
    }

    fn eval_range(self, acc: [i64; 2]) -> [Option<[i64; 2]>; 2] {
        match self {
            Self::Unconditional => [Some(acc), None],
            Self::Greater(x) => {
                if acc[0] > x {
                    [Some(acc), None]
                } else if acc[1] <= x {
                    [None, Some(acc)]
                } else {
                    [Some([acc[0], x]), Some([x + 1, acc[1]])]
                }
            }
            _ => todo!(),
        }
    }
}

fn eval_line((ex, cn): (Expression, Conditional), acc: i64) -> i64 {
    if cn.eval(acc) { ex.eval(acc) } else { acc }
}

fn reverse_line(
    (ex, cn): (Expression, Conditional),
    out: i64,
) -> [Option<i64>; 2] {
    let acc_true = match ex {
        Expression::Add(x) => out - x, // out = acc + x => acc = out - x
        Expression::Sub(x) => x - out, // out = x - acc => acc = x - out
    };

    let acc_false = out;

    let true_plausible = cn.eval(acc_true);
    let false_plausible = !cn.eval(acc_false);

    [
        true_plausible.then_some(acc_true),
        false_plausible.then_some(acc_false),
    ]
}

fn part1(input: String) -> TaskResult {
    let ans = input
        .lines()
        .fold(2026, |acc, l| eval_line(parse_line(l), acc));

    Signed(ans)
}

fn part2(input: String) -> TaskResult {
    let mut collection1 = HashSet::new();
    let mut collection2 = HashSet::new();

    collection1.insert(2026);

    for (i, line) in input.lines().map(parse_line).rev().enumerate() {
        println!("{i}: {}", collection1.len());
        collection2.clear();
        collection2.extend(
            collection1
                .iter()
                .cloned()
                .flat_map(|out| reverse_line(line, out).into_iter().flatten()),
        );

        mem::swap(&mut collection1, &mut collection2);
    }

    Unsigned(collection1.len() as u64)
}

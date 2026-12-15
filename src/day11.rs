use crate::{
    Day,
    TaskResult::{self, Signed},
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
}

impl Conditional {
    fn eval(self, acc: i64) -> bool {
        match self {
            Self::Unconditional => true,
            Self::Greater(x) => acc > x,
            Self::Less(x) => acc < x,
        }
    }
}

fn eval_line((ex, cn): (Expression, Conditional), acc: i64) -> i64 {
    if cn.eval(acc) { ex.eval(acc) } else { acc }
}

fn part1(input: String) -> TaskResult {
    let mut acc = 2026;

    for l in input.lines() {
        acc = eval_line(parse_line(l), acc);
    }

    Signed(acc)
}

fn part2(input: String) -> TaskResult {
    todo!("{input}")
}

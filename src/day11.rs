use std::time::{Duration, Instant};

use z3::{Solver, ast::Int};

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

    fn eval_z3(self, acc: Int) -> Int {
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

    fn eval_z3(self, acc: Int, new_acc: Int) -> Int {
        match self {
            Self::Unconditional => new_acc,
            Self::Greater(x) => acc.gt(x).ite(&new_acc, &acc),
            Self::Less(x) => acc.lt(x).ite(&new_acc, &acc),
        }
    }
}

fn eval_line((ex, cn): (Expression, Conditional), acc: i64) -> i64 {
    if cn.eval(acc) { ex.eval(acc) } else { acc }
}

fn eval_line_z3((ex, cn): (Expression, Conditional), acc: Int) -> Int {
    cn.eval_z3(acc.clone(), ex.eval_z3(acc))
}

fn part1(input: String) -> TaskResult {
    let ans = input
        .lines()
        .fold(2026, |acc, l| eval_line(parse_line(l), acc));

    Signed(ans)
}

fn part2(input: String) -> TaskResult {
    let x = Int::fresh_const("x");

    let out = input
        .lines()
        .fold(x.clone(), |acc, l| eval_line_z3(parse_line(l), acc));

    let solver = Solver::new();
    solver.assert(out.eq(2026));

    let mut ans = 0;

    let mut t = Instant::now();
    let printerval = Duration::from_secs(2);

    for _ in solver.solutions(x, true) {
        ans += 1;
        if t.elapsed() >= printerval {
            println!("{ans}");
            t += printerval;
        }
        // println!("{x}");
    }

    Unsigned(ans)
}

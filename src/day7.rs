use std::collections::BTreeMap;

use z3::{SatResult::Sat, Solver, ast::Real};

use crate::{
    Day, TaskResult,
    day7::Position::{Between, Coordinate, Relative},
};

pub const PARTS: Day = [part1, part2];

#[derive(Debug)]
enum Position<'a> {
    Coordinate([u64; 2]),
    Relative(&'a str, [i64; 2]),
    Between([&'a str; 2]),
}

impl<'a> Position<'a> {
    fn parse(s: &'a str) -> (&'a str, Self) {
        use Position::*;

        let mut it = s.split_ascii_whitespace();

        let name = it.next().unwrap();

        assert_eq!(it.next(), Some("is"));

        (
            name,
            match it.next().unwrap() {
                "at" => {
                    let (x, y) = it.next().unwrap().split_once(',').unwrap();

                    Coordinate([x.parse().unwrap(), y.parse().unwrap()])
                }
                "between" => {
                    let a = it.next().unwrap();
                    assert_eq!(it.next(), Some("and"));
                    let b = it.next().unwrap();

                    Between([a, b])
                }
                rel => {
                    let (dx, dy) = rel.split_once(',').unwrap();

                    assert_eq!(it.next(), Some("from"));

                    let other = it.next().unwrap();

                    Relative(other, [dx.parse().unwrap(), dy.parse().unwrap()])
                }
            },
        )
    }
}

fn locate(map: &mut BTreeMap<&str, Position>, target: &str) -> [u64; 2] {
    match map[target] {
        Coordinate(c) => c,
        Relative(other, delta) => {
            let other_pos = locate(map, other);

            let pos = [
                other_pos[0].checked_add_signed(delta[0]).unwrap(),
                other_pos[1].checked_add_signed(delta[1]).unwrap(),
            ];

            let entry = map.get_mut(target).unwrap();
            *entry = Coordinate(pos);
            pos
        }
        Between([a, b]) => {
            let pa = locate(map, a);
            let pb = locate(map, b);

            let dx = (pa[0] as i64 - pb[0] as i64) / 2;
            let dy = (pa[1] as i64 - pb[1] as i64) / 2;

            let pos = [
                pb[0].checked_add_signed(dx).unwrap(),
                pb[1].checked_add_signed(dy).unwrap(),
            ];

            let entry = map.get_mut(target).unwrap();
            *entry = Coordinate(pos);
            pos
        }
    }
}

fn part1(input: String) -> TaskResult {
    let mut map: BTreeMap<_, _> = input.lines().map(Position::parse).collect();

    let ans = locate(&mut map, "SHOVEL");

    TaskResult::generic(format!("{},{}", ans[0], ans[1]))
}

fn part2(input: String) -> TaskResult {
    let map: Vec<(_, _)> = input.lines().map(Position::parse).collect();

    let mut variables = BTreeMap::new();

    let solver = Solver::new();

    for (name, expr) in map {
        let (name_x, name_y) = variables
            .entry(name)
            .or_insert((
                Real::fresh_const(&format!("{}_x", name)),
                Real::fresh_const(&format!("{}_y", name)),
            ))
            .clone();

        match expr {
            Position::Coordinate([x, y]) => {
                solver.assert(name_x.eq(Real::from_rational(x as i64, 1)));
                solver.assert(name_y.eq(Real::from_rational(y as i64, 1)));
            }
            Position::Relative(other_name, [dx, dy]) => {
                let (other_x, other_y) = variables
                    .entry(other_name)
                    .or_insert((
                        Real::fresh_const(&format!("{}_x", other_name)),
                        Real::fresh_const(&format!("{}_y", other_name)),
                    ))
                    .clone();

                solver.assert(name_x.eq(other_x + Real::from_rational(dx, 1)));
                solver.assert(name_y.eq(other_y + Real::from_rational(dy, 1)));
            }
            Position::Between([a, b]) => {
                let (a_x, a_y) = variables
                    .entry(a)
                    .or_insert((
                        Real::fresh_const(&format!("{}_x", a)),
                        Real::fresh_const(&format!("{}_y", a)),
                    ))
                    .clone();

                let (b_x, b_y) = variables
                    .entry(b)
                    .or_insert((
                        Real::fresh_const(&format!("{}_x", b)),
                        Real::fresh_const(&format!("{}_y", b)),
                    ))
                    .clone();

                let x_times_2 = &a_x * Real::from_rational(2, 1) + (b_x - &a_x);
                let y_times_2 = &a_y * Real::from_rational(2, 1) + (b_y - &a_y);

                solver
                    .assert((name_x * Real::from_rational(2, 1)).eq(x_times_2));
                solver
                    .assert((name_y * Real::from_rational(2, 1)).eq(y_times_2));
            }
        }
    }

    let (xx, xy) = variables["X"].clone();

    assert_eq!(solver.check(), Sat);
    let model = solver.get_model().unwrap();

    let x = model.eval(&xx, true).unwrap().approx_f64();
    let y = model.eval(&xy, true).unwrap().approx_f64();

    TaskResult::generic(format!("{x:.0},{y:.0}"))
}

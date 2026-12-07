use std::collections::BTreeMap;

use ndarray::Array2;
use ndarray_linalg::SVDInplace;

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
    let map: BTreeMap<_, _> = input.lines().map(Position::parse).collect();

    let mut name_to_ind = BTreeMap::new();

    for (&name, expr) in &map {
        let next_ind = name_to_ind.len();
        name_to_ind.entry(name).or_insert(next_ind);

        match expr {
            Relative(other, _) => {
                let next_ind = name_to_ind.len();
                name_to_ind.entry(other).or_insert(next_ind);
            }
            Between([a, b]) => {
                let next_ind = name_to_ind.len();
                name_to_ind.entry(a).or_insert(next_ind);
                let next_ind = name_to_ind.len();
                name_to_ind.entry(b).or_insert(next_ind);
            }
            _ => {}
        }
    }

    let n = name_to_ind.len();

    let mut mat = Array2::<f64>::zeros([n, n]);

    let mut rhs = Array2::<f64>::zeros([n, 2]);

    for (name, expr) in map {
        let i = name_to_ind[name];

        match expr {
            Position::Coordinate([x, y]) => {
                mat[[i, i]] = 1.0;

                rhs[[i, 0]] = x as f64;
                rhs[[i, 1]] = y as f64;
            }
            Position::Relative(other_name, [dx, dy]) => {
                // x_i = x_j + dx => x_i - x_j = dx

                let j = name_to_ind[other_name];

                mat[[i, i]] = 1.0;
                mat[[i, j]] = -1.0;
                rhs[[i, 0]] = dx as f64;
                rhs[[i, 1]] = dy as f64;
            }
            Position::Between([a, b]) => {
                // x_i = x_j + (x_k - x_j) / 2
                // 2 x_i = 2 x_j + x_k - x_j
                // 2 x_i = x_j + x_k
                // 2 x_i - x_j - x_k = 0

                let j = name_to_ind[a];
                let k = name_to_ind[b];

                mat[[i, i]] = 2.0;
                mat[[i, j]] = -1.0;
                mat[[i, k]] = -1.0;
                // rhs is already 0
            }
        }
    }

    let Ok((Some(u), sigma, Some(vt))) = mat.svd_inplace(true, true) else {
        panic!()
    };

    let mut tmp = u.t().dot(&rhs);

    for (&s, r) in sigma.iter().zip(tmp.rows_mut()) {
        let f = if s > 1.0e-8 { 1.0 / s } else { 0.0 };
        for x in r {
            *x *= f;
        }
    }

    let xy = vt.t().dot(&tmp);

    // println!("{xy:10.1}");

    let ans = xy.row(name_to_ind["X"]);

    TaskResult::generic(format!("{:.0},{:.0}", ans[0], ans[1]))
}

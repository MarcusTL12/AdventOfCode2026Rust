use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    mem,
};

use arrayvec::ArrayVec;

use crate::{
    Day,
    TaskResult::{self, Unsigned},
};

pub const PARTS: Day = [part1, part2];

fn parse_input(input: String) -> BTreeMap<usize, ArrayVec<usize, 4>> {
    let mut graph = BTreeMap::new();

    let mut make_connection =
        |f, t| graph.entry(f).or_insert(ArrayVec::new()).push(t);

    for l in input.lines() {
        let (from, to) = l.split_once('-').unwrap();

        let from = from.parse().unwrap();

        for x in to.split(',').map(|x| x.parse().unwrap()) {
            make_connection(from, x);
            make_connection(x, from);
        }
    }

    graph
}

fn find_edge_centers(
    graph: &BTreeMap<usize, ArrayVec<usize, 4>>,
    corners: [usize; 4],
) -> [usize; 2] {
    let edge_len = graph.len().isqrt();

    assert!(!edge_len.is_multiple_of(2));

    let index_of_center = edge_len / 2;

    let mut edge = BTreeSet::new();
    edge.insert(corners[0]);

    let mut cur_cell = graph[&corners[0]][0];
    edge.insert(cur_cell);

    let mut edge_center1 = None;

    for i in 1..edge_len - 1 {
        if i == index_of_center {
            edge_center1 = Some(cur_cell);
        }

        cur_cell = graph[&cur_cell]
            .iter()
            .cloned()
            .find(|c| graph[c].len() <= 3 && !edge.contains(c))
            .unwrap();

        edge.insert(cur_cell);
    }

    let edge_center1 = edge_center1.unwrap();
    let corner2 = cur_cell;

    let corner3 = corners
        .iter()
        .skip(1)
        .cloned()
        .find(|&c| c != corner2)
        .unwrap();

    let corner4 = corners
        .iter()
        .skip(1)
        .cloned()
        .find(|&c| c != corner2 && c != corner3)
        .unwrap();

    let mut edges = [const { BTreeSet::new() }; 2];
    let mut cur_cells = [graph[&corner3][0], graph[&corner3][1]];
    for j in 0..2 {
        edges[j].insert(corner3);
        edges[j].insert(cur_cells[j]);
    }

    let mut edge_center2 = None;

    for i in 1..edge_len - 1 {
        if i == index_of_center {
            edge_center2 = Some(cur_cells);
        }

        for j in 0..2 {
            cur_cells[j] = graph[&cur_cells[j]]
                .iter()
                .cloned()
                .find(|c| graph[c].len() <= 3 && !edges[j].contains(c))
                .unwrap();

            edges[j].insert(cur_cells[j]);
        }
    }

    let edge_center2 =
        edge_center2.unwrap()[if cur_cells[0] == corner4 { 0 } else { 1 }];

    [edge_center1, edge_center2]
}

fn bfs(
    graph: &BTreeMap<usize, ArrayVec<usize, 4>>,
    from: usize,
    to: usize,
) -> BTreeMap<usize, usize> {
    let mut queue = VecDeque::new();
    queue.push_back(from);
    let mut trace = BTreeMap::new();
    trace.insert(from, from);

    while let Some(cell) = queue.pop_front() {
        for &new_cell in &graph[&cell] {
            if trace.contains_key(&new_cell) {
                continue;
            }

            trace.insert(new_cell, cell);

            if new_cell == to {
                return trace;
            }

            queue.push_back(new_cell);
        }
    }

    panic!()
}

fn part1(input: String) -> TaskResult {
    let graph = parse_input(input);

    let corners = graph
        .iter()
        .filter_map(|(&i, v)| (v.len() == 2).then_some(i))
        .collect::<ArrayVec<usize, 4>>()
        .into_inner()
        .unwrap();

    let edge_centers = find_edge_centers(&graph, corners);

    let trace = bfs(&graph, edge_centers[0], edge_centers[1]);

    let edge_len = graph.len().isqrt();
    let index_of_center = edge_len / 2;

    let mut cur_cell = edge_centers[1];

    for _ in 0..index_of_center {
        cur_cell = trace[&cur_cell];
    }

    Unsigned(cur_cell as u64)
}

fn find_spanning_edge(
    graph: &BTreeMap<usize, ArrayVec<usize, 4>>,
    corner: usize,
) -> Vec<usize> {
    let edge_len = graph.len().isqrt();

    let mut edge = Vec::new();
    edge.reserve_exact(edge_len);
    edge.push(corner);

    let mut cur_cell = graph[&corner][0];

    edge.push(cur_cell);

    for _ in 1..edge_len - 1 {
        cur_cell = graph[&cur_cell]
            .iter()
            .cloned()
            .find(|c| graph[c].len() <= 3 && !edge.contains(c))
            .unwrap();

        edge.push(cur_cell);
    }

    edge
}

fn untangle_grid(
    graph: &BTreeMap<usize, ArrayVec<usize, 4>>,
) -> BTreeMap<usize, [i64; 2]> {
    let corner = graph
        .iter()
        .find_map(|(&i, v)| (v.len() == 2).then_some(i))
        .unwrap();

    let mut prev_edge = find_spanning_edge(graph, corner);

    let mut grid = BTreeMap::new();

    for (i, &cell) in prev_edge.iter().enumerate() {
        grid.insert(cell, [i as i64, 0]);
    }

    let mut next_edge = Vec::with_capacity(prev_edge.len());

    for j in 1.. {
        for (i, below) in prev_edge.iter().enumerate() {
            let Some(new_cell) =
                graph[below].iter().find(|c| !grid.contains_key(c)).cloned()
            else {
                return grid;
            };
            next_edge.push(new_cell);
            grid.insert(new_cell, [i as i64, j]);
        }

        mem::swap(&mut prev_edge, &mut next_edge);
        next_edge.clear();
    }

    unreachable!()
}

// b_i = sum_j A_ij v_j
fn gemv2x2(a: [[i64; 2]; 2], v: [i64; 2]) -> [i64; 2] {
    let mut b = [0; 2];

    for i in 0..2 {
        for j in 0..2 {
            b[i] += a[i][j] * v[j];
        }
    }

    b
}

fn part2(input: String) -> TaskResult {
    let graph = parse_input(input);

    let grid = untangle_grid(&graph);

    // r1 = [47,30]
    // r2 = [29,59]
    // r3 = [56,35]
    //
    // u = r2 - r1 = [-18, 29]
    // v = r3 - r1 = [9, 5]
    //
    // r = c1 u + c2 v + r1 = U C + r1
    //
    // U = [u v]
    // C = [c1, c2]
    //
    // a = g[2] - g[1]
    // b = g[3] - g[1]
    //
    // R = c1 a + c2 b + g[1] = A C + g[1]
    //
    // A = [a b]
    //
    // Goal: R |-> r
    // Path: R -> C -> R
    //
    // R = A C + g[1] -> A C = R - g[1] -> C = A^-1 (R - g[1])
    // r = U C + r1 = U A^-1 (R - g[1]) + r1
    //
    // A^-1 = [[b[2] -b[1]]
    //         [-a[1] a[2]]] / (a[1] b[2] - a[2] b[1])

    let g1 = grid[&1];
    let g2 = grid[&2];
    let g3 = grid[&3];

    let a = [g2[0] - g1[0], g2[1] - g1[1]];
    let b = [g3[0] - g1[0], g3[1] - g1[1]];

    let a_inv_x_det = [[b[1], -b[0]], [-a[1], a[0]]];
    let a_det = a[0] * b[1] - a[1] * b[0];

    let u = [[-18, 9], [29, 5]];

    let r = grid[&2026];
    let tmp = [r[0] - g1[0], r[1] - g1[1]];
    let tmp = gemv2x2(a_inv_x_det, tmp);
    let tmp = gemv2x2(u, tmp);
    let tmp = [tmp[0] / a_det, tmp[1] / a_det];
    let r = [tmp[0] + 47, tmp[1] + 30];

    let ans = format!("{},{}", r[0], r[1]);

    TaskResult::generic(ans)
}

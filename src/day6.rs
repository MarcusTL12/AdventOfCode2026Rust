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
) -> BTreeMap<usize, [usize; 2]> {
    let corner = graph
        .iter()
        .find_map(|(&i, v)| (v.len() == 2).then_some(i))
        .unwrap();

    let mut prev_edge = find_spanning_edge(graph, corner);

    let mut grid = BTreeMap::new();

    for (i, &cell) in prev_edge.iter().enumerate() {
        grid.insert(cell, [i, 0]);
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
            grid.insert(new_cell, [i, j]);
        }

        mem::swap(&mut prev_edge, &mut next_edge);
        next_edge.clear();
    }

    unreachable!()
}

fn part2(input: String) -> TaskResult {
    let graph = parse_input(input);

    let grid = untangle_grid(&graph);

    println!("{grid:?}");

    todo!()
}

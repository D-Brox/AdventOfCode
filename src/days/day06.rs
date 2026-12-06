use std::{collections::VecDeque, iter::repeat};

use itertools::Itertools;

fn parse(input: &[String]) -> ([(usize, [usize; 4]); 2026], [usize; 3]) {
    let mut edges = [(0usize, [0usize; 4]); 2026];
    input
        .iter()
        .flat_map(|l| {
            let (left, right) = l.split_once('-').unwrap();
            let right = right.split(',');
            repeat(left)
                .zip(right)
                .map(|(l, r)| (l.parse().unwrap(), r.parse().unwrap()))
        })
        .for_each(|(l, r): (usize, usize)| {
            let left = &mut edges[l - 1];
            left.1[left.0] = r - 1;
            left.0 += 1;
            let right = &mut edges[r - 1];
            right.1[right.0] = l - 1;
            right.0 += 1;
        });
    let corners = (0..2026)
        .filter(|i| edges[*i].0 == 2)
        .take(3)
        .collect_array()
        .unwrap();
    (edges, corners)
}

fn calc_dist<F>(
    edges: &[(usize, [usize; 4]); 2026],
    corners: &[usize; 3],
    check: F,
) -> [[usize; 3]; 2026]
where
    F: Fn(&[[usize; 3]; 2026], usize, usize, usize) -> bool,
{
    let mut dist = [[81; 3]; 2026];
    (0..=2).for_each(|i| dist[corners[i]][i] = 0);
    let mut open: VecDeque<_> = (0..=2).map(|i| (i, corners[i])).collect();
    while let Some((n, i)) = open.pop_front() {
        let vert = &edges[i];
        let next = vert.1[0..vert.0].iter().filter_map(|&j| {
            check(&dist, i, j, n).then(|| {
                dist[j][n] = dist[i][n] + 1;
                (n, j)
            })
        });
        open.extend(next);
    }
    dist
}

pub fn part1(input: &[String]) -> usize {
    let (edges, corners) = parse(input);

    let dist = calc_dist(&edges, &corners, |dist, i, j, n| {
        dist[j][n] > 80 && dist[i][n] < 40
    });

    1 + (0..2026)
        .find(|&idx| dist[idx].iter().all(|d| *d == 40))
        .unwrap()
}

fn locate(dist: [usize; 3], corner0: usize, corner1: usize) -> (usize, usize) {
    let h = (dist[corner0] + dist[corner1] - 40) / 2;
    let v = dist[corner0] - h;
    (v, h)
}

fn transpose_rotate(coord: (usize, usize), transpose: bool, rotate: usize) -> (usize, usize) {
    let (mut v, mut h) = coord;
    for _ in 0..rotate {
        (h, v) = (40 - v, h);
    }
    if transpose { (h, v) } else { (v, h) }
}

pub fn part2(input: &[String]) -> (i8, i8) {
    let (edges, corners) = parse(input);

    let dist = calc_dist(&edges, &corners, |dist, _, j, n| dist[j][n] > 80);

    let [c0, c1] = corners
        .into_iter()
        .enumerate()
        .sorted_by_key(|&(n, _)| dist[n].iter().sum::<usize>())
        .map(|c| c.0)
        .take(2)
        .collect_array()
        .unwrap();

    let (transpose, rotate, origin) = [false, true]
        .into_iter()
        .cartesian_product(0..4)
        .find_map(|(transpose, rotate)| {
            let coords = (0..=2)
                .into_iter()
                .map(|i| {
                    let (v, h) = transpose_rotate(locate(dist[i], c0, c1), transpose, rotate);
                    (v as i8, h as i8)
                })
                .collect_array::<3>()
                .unwrap();

            const LIGHTS: [(i8, i8); 3] = [(47, 30), (29, 59), (56, 35)];
            let origin = (LIGHTS[0].0 - coords[0].0, LIGHTS[0].1 - coords[0].1);
            coords
                .into_iter()
                .map(|c| (c.0 + origin.0, c.1 + origin.1))
                .zip(LIGHTS)
                .all(|(c, l)| c == l)
                .then_some((transpose, rotate, origin))
        })
        .unwrap();

    let (v, h) = transpose_rotate(locate(dist[2025], c0, c1), transpose, rotate);
    (v as i8 + origin.0, h as i8 + origin.1)
}

use std::{collections::VecDeque, iter::repeat};

use itertools::Itertools;

fn parse(input: &[String]) -> ([(usize, [usize; 4]); 2026], [usize; 2]) {
    // Static dynamic arrays‽‽‽‽ I know the capacity already, so may as well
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
        // I moved the ids to the left to alloc 20 bytes less lol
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
        // Skip one because I want non-opposite corners
        // and I know the input >:3c
        // If you want to test it, you may need to comment this:
        .step_by(2)
        .take(2)
        .collect_array()
        .unwrap();
    (edges, corners)
}

fn calc_dist<F>(
    edges: &[(usize, [usize; 4]); 2026],
    corners: &[usize; 2],
    check: F,
) -> [[usize; 2]; 2026]
where
    F: Fn(&[[usize; 2]; 2026], usize, usize, usize) -> bool,
{
    let mut dist = [[81; 2]; 2026];
    (0..=1).for_each(|i| dist[corners[i]][i] = 0);
    let mut open: VecDeque<_> = (0..=1).map(|i| (i, corners[i])).collect();
    // Flood-fill with grow condition
    while let Some((n, i)) = open.pop_front() {
        let vert = &edges[i];
        #[allow(clippy::filter_map_bool_then)] // I can't because mut borrow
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
    // I don't add nodes already seen or over the center distance
    let dist = calc_dist(&edges, &corners, |dist, i, j, n| {
        dist[j][n] > 80 && dist[i][n] < 40
    });
    1 + (0..2026)
        // The center is 40 away from 2 non-opposite corners at the same time
        .find(|&idx| dist[idx].iter().all(|d| *d == 40))
        .unwrap()
}

fn locate_transpose_rotate(dist: [usize; 2], transpose: bool, rotate: usize) -> (usize, usize) {
    // Assume it's the distances to the top and bottom left
    let mut h = (dist[0] + dist[1] - 40) / 2;
    let mut v = dist[0] - h;
    (0..rotate).for_each(|_| (h, v) = (40 - v, h));
    if transpose { (h, v) } else { (v, h) }
}

pub fn part2(input: &[String]) -> (i8, i8) {
    let (edges, corners) = parse(input);
    // I don't add nodes already seen
    let dist = calc_dist(&edges, &corners, |dist, _, j, n| dist[j][n] > 80);
    let (transpose, rotate, origin) = [false, true]
        .into_iter()
        .cartesian_product(0..4)
        .find_map(|(transpose, rotate)| {
            let coords = (0..=2)
                .into_iter()
                .map(|i| {
                    let (v, h) = locate_transpose_rotate(dist[i], transpose, rotate);
                    (v as i8, h as i8)
                })
                .collect_array::<3>()
                .unwrap();

            const LIGHTS: [(i8, i8); 3] = [(47, 30), (29, 59), (56, 35)];
            // Vector to align the id 1 light anchor
            let origin = (LIGHTS[0].0 - coords[0].0, LIGHTS[0].1 - coords[0].1);
            coords
                .into_iter()
                .map(|c| (c.0 + origin.0, c.1 + origin.1))
                .zip(LIGHTS)
                // Verify the other lights
                .all(|(c, l)| c == l)
                .then_some((transpose, rotate, origin))
        })
        .unwrap();
    // And apply what I found
    let (v, h) = locate_transpose_rotate(dist[2025], transpose, rotate);
    (v as i8 + origin.0, h as i8 + origin.1)
}

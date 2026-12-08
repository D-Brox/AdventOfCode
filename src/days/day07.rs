use std::collections::HashMap;

use itertools::Itertools;

#[derive(Debug, Clone, Hash, Ord, Eq, PartialEq, PartialOrd)]
enum Location {
    At(i32, i32),
    From(i32, i32, String),
    Between(String, String),
}

fn parse(input: &[String]) -> impl Iterator<Item = (String, Location)> {
    input.iter().map(|l| {
        let (id, res) = l.split_once(' ').unwrap();
        let res = &res[3..];
        let location = if res.starts_with("at") {
            let loc = &res[3..];
            let (x, y) = loc.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Location::At(x, y)
        } else if res.starts_with("between") {
            let res = &res[8..];
            let (id1, id2) = res.split_once(" and ").unwrap();
            Location::Between(id1.into(), id2.into())
        } else {
            let (dist, id1) = res.split_once(" from ").unwrap();
            let (x, y) = dist.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Location::From(x, y, id1.into())
        };
        (id.to_owned(), location)
    })
}

fn resolve(id: String, instructions: &mut HashMap<String, Location>) -> (i32, i32) {
    let inst = instructions.get(&id).unwrap().clone();
    let (x, y) = match inst {
        Location::At(x, y) => {
            return (x, y);
        }
        Location::From(x, y, id1) => {
            let (x1, y1) = resolve(id1, instructions);
            (x + x1, y + y1)
        }
        Location::Between(id1, id2) => {
            let (x1, y1) = resolve(id1, instructions);
            let (x2, y2) = resolve(id2, instructions);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    };
    _ = instructions.insert(id, Location::At(x, y));
    (x, y)
}

pub fn part1(input: &[String]) -> (i32, i32) {
    let mut instructions = parse(input).collect();
    resolve("SHOVEL".into(), &mut instructions)
}

fn gauss_jordan<const N: usize, const M: usize>(matrix: &mut [[f32; M]; N]) {
    let mut row = 0;
    let mut col = 0;
    let mut r_idx = (0..N).collect_array::<N>().unwrap();
    while row < N && col < M {
        let i_max = (row..N)
            .max_by(|&a, &b| {
                matrix[r_idx[a]][col]
                    .abs()
                    .total_cmp(&matrix[r_idx[b]][col].abs())
            })
            .unwrap_or(row);
        if matrix[r_idx[i_max]][col] == 0. {
            col += 1;
            continue;
        }
        r_idx.swap(row, i_max);
        for i in (row + 1)..N {
            if matrix[r_idx[i]][col] == 0. {
                continue;
            }
            let f = matrix[r_idx[i]][col] / matrix[r_idx[row]][col];
            matrix[r_idx[i]][col] = 0.;
            for j in (col + 1)..M {
                matrix[r_idx[i]][j] = matrix[r_idx[i]][j] - matrix[r_idx[row]][j] * f;
            }
        }
        row += 1;
        col += 1;
    }
}

// Based on my input. If you want to test it, check your vars len.
const N: usize = 807 * 2;
const M: usize = 907 * 2 + 1;

pub fn part2(input: &[String]) -> (i32, i32) {
    let instructions = parse(input).collect_vec();

    let mut matrix = vec![[0.; M]; N];

    let mut vars: Vec<_> = instructions
        .iter()
        .flat_map(|(id, inst)| match inst {
            Location::At(..) => vec![id],
            Location::From(.., id1) => vec![id, id1],
            Location::Between(id1, id2) => vec![id, id1, id2],
        })
        .unique()
        .collect();
    let x = vars.iter().position(|v| *v == "X").unwrap();
    let l = vars.len();
    vars.swap(x, l - 1);
    let vars: HashMap<_, _> = vars
        .into_iter()
        .enumerate()
        .map(|(n, v)| (v.as_str(), 2 * n))
        .collect();

    instructions.iter().enumerate().for_each(|(n, (id, inst))| {
        let i = vars[id.as_str()];
        match inst {
            Location::At(x, y) => {
                // xi = x
                matrix[2 * n][i] = 1.;
                matrix[2 * n][M - 1] = *x as f32;
                // yi = y
                matrix[2 * n + 1][i + 1] = 1.;
                matrix[2 * n + 1][M - 1] = *y as f32;
            }
            Location::From(x, y, id) => {
                let j = vars[id.as_str()];
                // xi - xj = x
                matrix[2 * n][i] = 1.;
                matrix[2 * n][j] = -1.;
                matrix[2 * n][M - 1] = *x as f32;
                // yi - yj = y
                matrix[2 * n + 1][i + 1] = 1.;
                matrix[2 * n + 1][j + 1] = -1.;
                matrix[2 * n + 1][M - 1] = *y as f32;
            }
            Location::Between(id1, id2) => {
                let j = vars[id1.as_str()];
                let k = vars[id2.as_str()];
                // 2*xi - xj -xk = 0
                matrix[2 * n][i] = 2.;
                matrix[2 * n][j] = -1.;
                matrix[2 * n][k] = -1.;
                // 2*yi - yj - yk = 0
                matrix[2 * n + 1][i + 1] = 2.;
                matrix[2 * n + 1][j + 1] = -1.;
                matrix[2 * n + 1][k + 1] = -1.;
            }
        }
    });
    // println!("there");
    let xi = vars["X"];
    gauss_jordan(matrix.as_mut_array::<N>().unwrap());
    // println!("{matrix:?}");
    let nx = (0..N).find(|&n| matrix[n][xi] != 0.).unwrap();
    let ny = (0..N).find(|&n| matrix[n][xi + 1] != 0.).unwrap();
    // println!("{:?}", matrix[nx]);
    // println!("{:?}", matrix[ny]);
    let x = matrix[nx][M - 1] / matrix[nx][xi];
    let y = matrix[ny][M - 1] / matrix[ny][xi + 1];
    (x as i32, y as i32)
    // todo!()
}

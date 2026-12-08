use std::{collections::HashMap, vec};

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

struct Ab {
    lhs: Vec<(usize, f32)>,
    rhs: f32,
}

fn gauss_jordan<const N: usize, const M: usize, const L: usize>(matrix: &mut [Ab; N]) {
    let mut row = 0;
    let mut col = 0;
    while row < N && col < M {
        if (0..L).all(|n| matrix[n].lhs.iter().filter(|v| v.1 != 0.).count() == 1) {
            break;
        }
        let Some((r, nr)) = (row..N)
            .filter_map(|r| {
                matrix[r]
                    .lhs
                    .binary_search_by_key(&col, |var| var.0)
                    .map(|nr| (r, nr))
                    .ok()
            })
            .max_by(|&(l, nl), &(r, nr)| {
                matrix[l].lhs[nl]
                    .1
                    .abs()
                    .total_cmp(&matrix[r].lhs[nr].1.abs())
            })
        else {
            col += 1;
            continue;
        };
        matrix.swap(row, r);

        let elim = if row < L { 0..0 } else { 0..L };
        for i in ((row + 1)..N).into_iter().chain(elim) {
            let Some(ni) = matrix[i].lhs.binary_search_by_key(&col, |v| v.0).ok() else {
                continue;
            };

            let f = matrix[i].lhs[ni].1 / matrix[row].lhs[nr].1;
            matrix[i].lhs[ni].1 = 0.;
            for n in 0..matrix[row].lhs.len() {
                let var = matrix[row].lhs[n];
                if var.0 <= col {
                    continue;
                }
                match matrix[i].lhs.binary_search_by_key(&var.0, |v| v.0) {
                    Ok(p) => matrix[i].lhs[p].1 -= f * var.1,
                    Err(p) => matrix[i].lhs.insert(p, (var.0, -f * var.1)),
                }
            }
            matrix[i].rhs -= f * matrix[row].rhs;
        }
        row += 1;
        col += 1;
    }
}

// Based on my input. If you want to test it, check your values.
const N: usize = 807 * 2;
const M: usize = 907 * 2;

pub fn part2(input: &[String]) -> (i32, i32) {
    let instructions = parse(input).collect_vec();

    let mut matrix: [Ab; N] = (0..N)
        .map(|_| Ab {
            lhs: Vec::with_capacity(8),
            rhs: 0.,
        })
        .collect_array()
        .unwrap();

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
    vars.swap(x, 0);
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
                matrix[2 * n].lhs.push((i, 1.));
                matrix[2 * n].rhs = *x as f32;
                // yi = y
                matrix[2 * n + 1].lhs.push((i + 1, 1.));
                matrix[2 * n + 1].rhs = *y as f32;
            }
            Location::From(x, y, id) => {
                let j = vars[id.as_str()];
                // xi - xj = x
                matrix[2 * n].lhs.extend([(i, 1.), (j, -1.)]);
                matrix[2 * n].rhs = *x as f32;
                // yi - yj = y
                matrix[2 * n + 1].lhs.extend([(i + 1, 1.), (j + 1, -1.)]);
                matrix[2 * n + 1].rhs = *y as f32;
            }
            Location::Between(id1, id2) => {
                let j = vars[id1.as_str()];
                let k = vars[id2.as_str()];
                // 2*xi - xj -xk = 0
                matrix[2 * n].lhs.extend([(i, 2.), (j, -1.), (k, -1.)]);
                // 2*yi - yj - yk = 0
                matrix[2 * n + 1]
                    .lhs
                    .extend([(i + 1, 2.), (j + 1, -1.), (k + 1, -1.)]);
            }
        }
        matrix[2 * n].lhs.sort_unstable_by_key(|v| v.0);
        matrix[2 * n + 1].lhs.sort_unstable_by_key(|v| v.0);
    });

    gauss_jordan::<N, M, 2>(&mut matrix);
    let x = &matrix[0];
    let y = &matrix[1];

    ((x.rhs / x.lhs[0].1) as i32, (y.rhs / y.lhs[0].1) as i32)
}

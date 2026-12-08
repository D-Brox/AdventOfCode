use std::collections::{HashMap, HashSet};

use itertools::Itertools;

#[derive(Debug, Clone, Hash, Ord, Eq, PartialEq, PartialOrd)]
enum Location<'l> {
    At(i32, i32),
    From(i32, i32, &'l str),
    Between(&'l str, &'l str),
}

fn parse<'l>(input: &'l [String]) -> impl Iterator<Item = (&'l str, Location<'l>)> {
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
            Location::Between(id1, id2)
        } else {
            let (dist, id1) = res.split_once(" from ").unwrap();
            let (x, y) = dist.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Location::From(x, y, id1)
        };
        (id, location)
    })
}

fn resolve(id: String, instructions: &mut HashMap<String, Location>) -> (i32, i32) {
    let inst = instructions.get(&id).unwrap().clone();
    let (x, y) = match inst {
        Location::At(x, y) => {
            return (x, y);
        }
        Location::From(x, y, id1) => {
            let (x1, y1) = resolve(id1.to_owned(), instructions);
            (x + x1, y + y1)
        }
        Location::Between(id1, id2) => {
            let (x1, y1) = resolve(id1.to_owned(), instructions);
            let (x2, y2) = resolve(id2.to_owned(), instructions);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    };
    _ = instructions.insert(id, Location::At(x, y));
    (x, y)
}

pub fn part1(input: &[String]) -> (i32, i32) {
    let mut instructions = parse(input).map(|(k, v)| (k.to_owned(), v)).collect();
    resolve("SHOVEL".into(), &mut instructions)
}

#[derive(Debug, Clone, Default)]
struct Ab {
    lhs: Vec<(u32, f32)>,
    rhs: [f32; 2],
}

// "Focus. Speed. I am speed"
// **HEAVILY** adapted from https://en.wikipedia.org/wiki/Gaussian_elimination#Pseudocode
fn fast_gauss_jordan(matrix: &mut [Ab], cols: usize) {
    let n = matrix.len();
    let mut row = 0;
    let mut col = 0;
    // Unordered columns, because I select the pivot that would zero out "X"
    let mut c = (0..cols).collect_vec();
    while row < n && col < cols {
        if row > 0 {
            if matrix[0].lhs.len() == 1 {
                break; // Already have "X"
            } else if let Some(&(pv, _)) = matrix[0].lhs.iter().find(|v| v.0 != 0) {
                // `pv` is the new pivot variable, from the "X" equation.
                let p = c.iter().position(|&x| x == pv as usize).unwrap();
                // So I swap with the var in c[col], the pivot's place.
                c.swap(col, p);
            }
        }
        // argmax abs(A[i, row])
        let Some((r, nr)) = (row..n)
            .filter_map(|i| {
                matrix[i]
                    .lhs
                    .binary_search_by_key(&c[col], |var| var.0 as usize)
                    .map(|nr| (i, nr))
                    .ok()
            })
            .max_by(|&(l, nl), &(r, nr)| {
                matrix[l].lhs[nl]
                    .1
                    .abs()
                    .total_cmp(&matrix[r].lhs[nr].1.abs())
            })
        else {
            // No pivot in this column. It shouldn't happen tho.
            col += 1;
            continue;
        };

        matrix.swap(row, r);

        let elim = if row == 0 { 0..0 } else { 0..1 };
        // Rows below the pivot, and the "X" equation
        for i in ((row + 1)..n).into_iter().chain(elim) {
            let Some(ni) = matrix[i]
                .lhs
                .binary_search_by_key(&c[col], |v| v.0 as usize)
                .ok()
            else {
                // Skip if not present
                continue;
            };

            let f = matrix[i].lhs[ni].1 / matrix[row].lhs[nr].1;
            // Zero below pivot
            matrix[i].lhs.remove(ni);
            // Apply the remaining elements of the pivot row
            let mut ret = false;
            for j in 0..matrix[row].lhs.len() {
                let var = matrix[row].lhs[j];
                if var.0 as usize == c[col] {
                    continue;
                }
                let p = match matrix[i].lhs.binary_search_by_key(&var.0, |v| v.0) {
                    Ok(p) => {
                        matrix[i].lhs[p].1 -= f * var.1;
                        p
                    }
                    Err(p) => {
                        matrix[i].lhs.insert(p, (var.0, -f * var.1));
                        p
                    }
                };
                if matrix[i].lhs[p].1 == 0. {
                    // This is so I only retain when needed
                    ret = true;
                };
            }
            // And apply on the vector b
            (0..=1).for_each(|j| {
                matrix[i].rhs[j] -= f * matrix[row].rhs[j];
            });
            if ret {
                // Cleanup for the break check
                matrix[i].lhs.retain(|v| v.1 != 0.);
            }
        }
        row += 1;
        col += 1;
    }
}

// Based on my input. If you want to test it, check your vars len.
const N: usize = 807;
const M: usize = 907;

pub fn part2(input: &[String]) -> (i32, i32) {
    let instructions: [_; N] = parse(input).collect_array().unwrap();

    // ids connected to "X"
    let adj = instructions
        .iter()
        .flat_map(|&(id, ref inst)| {
            let ids = match inst {
                Location::At(..) => [None, None],
                Location::From(.., id) => [Some(*id), None],
                Location::Between(id1, id2) => [Some(*id1), Some(*id2)],
            };
            ids.into_iter()
                .flatten()
                .flat_map(move |id1| [(id, id1), (id1, id)])
        })
        .into_group_map();

    // Vars connected to "X"
    let mut conn = HashSet::with_capacity(M);
    let mut open = vec!["X"];
    while let Some(id) = open.pop() {
        open.extend(adj[id].iter().filter(|&id| conn.insert(*id)));
    }
    let mut vars = conn.into_iter().collect_vec();
    let x = vars.iter().position(|v| *v == "X").unwrap();
    vars.swap(x, 0);
    let vars: HashMap<_, _> = vars
        .into_iter()
        .enumerate()
        .map(|(n, v)| (v, n as u32))
        .collect();

    // Drain unused vars
    let rows = instructions
        .into_iter()
        .filter(|(id, _)| vars.contains_key(*id))
        .collect_vec();

    let mut matrix = (0..rows.len())
        .map(|_| Ab {
            lhs: Vec::with_capacity(4),
            rhs: [0., 0.],
        })
        .collect_vec();

    // Build Ax = b
    rows.into_iter().enumerate().for_each(|(n, (id, inst))| {
        let i = vars[id];
        match inst {
            Location::At(x, y) => {
                // i = (x,y)
                matrix[n].lhs.push((i, 1.));
                matrix[n].rhs = [x as f32, y as f32];
            }
            Location::From(x, y, id) => {
                let j = vars[id];
                // i - j = (x,y)
                matrix[n].lhs.extend([(i, 1.), (j, -1.)]);
                matrix[n].rhs = [x as f32, y as f32];
            }
            Location::Between(id1, id2) => {
                let j = vars[id1];
                let k = vars[id2];
                // 2*i - j - k = (0,0)
                matrix[n].lhs.extend([(i, 2.), (j, -1.), (k, -1.)]);
            }
        }
        matrix[n].lhs.sort_unstable_by_key(|v| v.0);
    });

    // And finally solve it in less than 1ms lol
    fast_gauss_jordan(&mut matrix, vars.len());
    let x = &matrix[0];

    (
        (x.rhs[0] / x.lhs[0].1) as i32,
        (x.rhs[1] / x.lhs[0].1) as i32,
    )
}

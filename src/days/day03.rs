use itertools::Itertools;

macro_rules! squares {
    ($input:ident, $acc:expr) => {{
        let input = $input
            .iter()
            .map(|l| l.chars().map(|c| matches!(c, '#')).collect_vec())
            .collect_vec();
        (0..input.len() - 1)
            .cartesian_product(0..input.len() - 1)
            .filter(|&(i, j)| input[i][j])
            .fold(0, |acc, curr| acc + $acc(&input, curr))
    }};
}

pub fn part1(input: &[String]) -> usize {
    squares!(input, |input: &[Vec<bool>], (i, j): (usize, usize)| {
        (1..input.len() - i.max(j))
            .into_iter()
            .filter(|n| input[i + n][j] && input[i][j + n] && input[i + n][j + n])
            .count()
    })
}

pub fn part2(input: &[String]) -> usize {
    squares!(input, |input: &[Vec<bool>], (i, j): (usize, usize)| {
        (1..input.len() - i.max(j))
            .cartesian_product(0..=j)
            .filter(|(a, b)| i + a + b < input.len())
            .filter(|(a, b)| {
                input[i + a][j - b] && input[i + b][j + a] && input[i + a + b][j + a - b]
            })
            .count()
    })
}

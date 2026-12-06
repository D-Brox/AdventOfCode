use itertools::Itertools;

// For each tree, count given the count method
// (we basically look at all possible top-left corners)
macro_rules! count_squares {
    ($input:ident, $method:expr) => {{
        let input = $input
            .iter()
            .map(|l| l.chars().map(|c| matches!(c, '#')).collect_vec())
            .collect_vec();
        (0..input.len() - 1)
            .cartesian_product(0..input.len() - 1)
            .filter(|&(i, j)| input[i][j])
            .fold(0, |acc, curr| acc + $method(&input, curr))
    }};
}

pub fn part1(input: &[String]) -> usize {
    count_squares!(input, |input: &[Vec<bool>], (i, j): (usize, usize)| {
        // Top right corner is to the right
        (1..input.len() - i.max(j))
            .into_iter()
            // Check square
            .filter(|n| input[i + n][j] && input[i][j + n] && input[i + n][j + n])
            .count()
    })
}

pub fn part2(input: &[String]) -> usize {
    count_squares!(input, |input: &[Vec<bool>], (i, j): (usize, usize)| {
        // Top right corner is to the right, on the same level or down,
        // but with the bottom left in-bounds
        (1..input.len() - i.max(j))
            .cartesian_product(0..=j)
            // Diagonal may be out-of-bounds
            .filter(|(a, b)| i + a + b < input.len())
            .filter(|(a, b)| {
                // Check rotated square
                input[i + a][j - b] && input[i + b][j + a] && input[i + a + b][j + a - b]
            })
            .count()
    })
}

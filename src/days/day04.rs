use itertools::Itertools;

fn try_lengths(line: &str) -> usize {
    let count = line.chars().unique().filter(|c| !matches!(c, '?')).count();
    if count <= 1 {
        return 1;
    }
    let chars = line.chars().collect_vec();

    (count..chars.len())
        .find(|&length| {
            // Try to merge one instruction in the sequence at a time.
            // This is faster than merging the damaged barcodes one by one.
            (0..length).into_iter().all(|i| {
                chars[i..]
                    .iter()
                    .step_by(length)
                    .filter(|c| !matches!(c, '?'))
                    .all_equal()
            })
        })
        .unwrap_or(chars.len())
}

pub fn part1(input: &[String]) -> usize {
    input.iter().map(|l| try_lengths(l)).sum()
}

pub fn part2(input: &[String]) -> usize {
    try_lengths(&input.concat())
}

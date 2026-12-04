use itertools::Itertools;

fn try_lengths(l: &String) -> usize {
    let c = l.chars().unique().filter(|c| !matches!(c, '?')).count();
    if c <= 1 {
        return 1;
    }
    let l = l.chars().collect_vec();
    (c..=l.len())
        .find_or_first(|&c| {
            l.chunks(c)
                .try_fold(vec!['?'; c], |mut acc, chunk| {
                    acc.iter_mut()
                        .zip(chunk)
                        .all(|(a, c)| match (&a, c) {
                            (_, '?') => true,
                            ('?', r) => {
                                *a = *r;
                                true
                            }
                            (l, r) if *l == r => true,
                            _ => false,
                        })
                        .then_some(acc)
                })
                .is_some()
        })
        .unwrap()
}

pub fn part1(input: &[String]) -> usize {
    input.iter().map(try_lengths).sum()
}

pub fn part2(input: &[String]) -> usize {
    try_lengths(&input.concat())
}

use std::collections::HashMap;

use itertools::Itertools;

// I like macros :3
// Anyways, we just count and sort by occurrences, while lazyly parsing
macro_rules! product_3 {
    ($input:ident, $cmp:expr) => {
        $input
            .iter()
            .fold(HashMap::new(), |mut counts, n| {
                *counts.entry(n).or_default() += 1;
                counts
            })
            .into_iter()
            .sorted_by(|(_, a), (_, b)| $cmp(a, b))
            .map(|pair| pair.0.parse::<u32>().unwrap())
            .take(3)
            .product()
    };
}

pub fn part1(input: &[String]) -> u32 {
    product_3!(input, |a, b| u32::cmp(b, a))
}

pub fn part2(input: &[String]) -> u32 {
    product_3!(input, u32::cmp)
}

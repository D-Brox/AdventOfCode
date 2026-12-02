use std::{cmp::Ordering, collections::HashMap};

use itertools::Itertools;

pub fn product_3<F>(input: &[String], mut cmp: F) -> u32
where
    F: FnMut(&u32, &u32) -> Ordering,
{
    input
        .iter()
        .fold(HashMap::new(), |mut counts, n| {
            *counts.entry(n).or_default() += 1;
            counts
        })
        .into_iter()
        .sorted_by(|(_, a), (_, b)| cmp(a, b))
        .map(|pair| pair.0.parse::<u32>().unwrap())
        .take(3)
        .product()
}

pub fn part1(input: &[String]) -> u32 {
    product_3(input, |a, b| b.cmp(a))
}

pub fn part2(input: &[String]) -> u32 {
    product_3(input, u32::cmp)
}

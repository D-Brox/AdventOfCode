use std::{cmp::Ordering, collections::HashMap};

use itertools::Itertools;

pub fn product_3<F>(input: &[String], mut cmp: F) -> u32
where
    F: FnMut(&u32, &u32) -> Ordering,
{
    let mut count = HashMap::new();
    input.iter().for_each(|l| {
        count
            .entry(l.parse::<u32>().unwrap())
            .and_modify(|n| *n += 1)
            .or_insert(1u32);
    });
    count
        .into_iter()
        .sorted_by(|(_, a), (_, b)| cmp(a, b))
        .map(|p| p.0)
        .take(3)
        .product()
}

pub fn part1(input: &[String]) -> u32 {
    product_3(input, |a, b| b.cmp(a))
}

pub fn part2(input: &[String]) -> u32 {
    product_3(input, u32::cmp)
}

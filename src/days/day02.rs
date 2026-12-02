use itertools::Itertools;

fn parse(input: &[String]) -> impl Iterator<Item = i32> {
    input.iter().next().unwrap().chars().map(|c| match c {
        'r' => 6,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    })
}

pub fn part1(input: &[String]) -> i32 {
    parse(input)
        .fold((0, 6), |(count, prev), curr| {
            let next: i32 = 6 + curr - prev;
            (count + if next % 6 == 0 { next } else { next % 6 }, curr)
        })
        .0
}

pub fn part2(input: &[String]) -> i32 {
    parse(input)
        .sorted_by(|a, b| b.cmp(a))
        .fold((0, 6), |(acc, prev), curr| (acc + (6 + curr - prev), curr))
        .0
}

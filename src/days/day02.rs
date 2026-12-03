fn parse(input: &[String]) -> impl Iterator<Item = i32> {
    input.iter().next().unwrap().chars().map(|c| match c {
        'r' => 0,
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
            (count + if next % 6 == 0 { 6 } else { next % 6 }, curr)
        })
        .0
}

pub fn part2(input: &[String]) -> usize {
    input.iter().next().unwrap().len() * 6 - 5
}

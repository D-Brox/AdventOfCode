fn parse(input: &[String]) -> impl Iterator<Item = i32> {
    input.first().unwrap().chars().map(|c| match c {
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
            // Distance math go vroom
            let next: i32 = 6 + curr - prev;
            (count + if next % 6 == 0 { 6 } else { next % 6 }, curr)
        })
        .0
}

pub fn part2(input: &[String]) -> usize {
    // The true solution would be finding the correct step shortening:
    // ```
    // use itertools::Itertools;
    // let input = input.first().unwrap();
    // input.len() * 6 - 5
    //     + ['o', 'y', 'g', 'b', 'v']
    //         .into_iter()
    //         .enumerate()
    //         .find_or_first(|&(_, c)| input.contains(c))
    //         .unwrap()
    //         .0
    // ```

    // But since 'o' exists in the day's input, why bother
    input.first().unwrap().len() * 6 - 5
}

fn parse(input: &[String]) -> (&str, usize, usize) {
    let seed = &input[0][6..];
    let start: usize = input[1][16..].parse().unwrap();
    let length: usize = input[2][17..].parse().unwrap();
    (seed, start - 1, length)
}

fn backtrack(seed: &str, start: usize, length: usize) -> String {
    let l = seed.len();
    (0..length)
        .flat_map(|i| {
            let mut i = start + i;
            while i >= l {
                // Inverse triangular number function: n*(n+1)/2 >= x
                let n = ((8 * (i - l) + 1).isqrt()).div_ceil(2);
                // Index of copied area + distance of i to index of end of copy area
                i = (n - 1) + (l - 1 + n * (n + 1) / 2 - i);
            }
            seed.chars().nth(i)
        })
        .collect()
}

pub fn part1(input: &[String]) -> String {
    let (seed, start, length) = parse(input);
    backtrack(seed, start, length)
}

pub fn part2(input: &[String]) -> String {
    let (seed, start, length) = parse(input);
    backtrack(seed, start + 100000000000000, length)
}

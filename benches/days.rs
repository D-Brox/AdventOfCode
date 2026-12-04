use std::path::Path;
use std::process::Command;
use std::sync::LazyLock;
use std::{fs, time::Duration};

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use seq_macro::seq;

use advent::days;

static CURRENT_YEAR: LazyLock<String> = LazyLock::new(|| {
    let output = Command::new("git")
        .args(["branch", "--show-current"])
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap().trim().to_string()
});

fn read_input(day: &str) -> Vec<String> {
    let path = Path::new("inputs")
        .join(CURRENT_YEAR.as_str())
        .join(format!("day{day}.txt"));
    fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

seq!(N in 01..=03 {
    #(
        #[allow(clippy::unnecessary_mut_passed)]
        fn bench_day~N(c: &mut Criterion) {
            let input = read_input(stringify!(N));
            let mut group = c.benchmark_group(concat!("day", stringify!(N)));
            group.bench_function("part1", |b| {
                b.iter_batched(
                    || input.clone(),
                    |mut scratch| days::day~N::part1(&mut scratch),
                    BatchSize::SmallInput,
                )
            });
            group.bench_function("part2", |b| {
                b.iter_batched(
                    || input.clone(),
                    |mut scratch| days::day~N::part2(&mut scratch),
                    BatchSize::SmallInput,
                )
            });
            group.finish();
        }
    )*

    criterion_group! {
        name = benches;
        config = Criterion::default().sample_size(100000).measurement_time(Duration::from_secs(25));
        targets = #(bench_day~N,)*
    }
    criterion_main!(benches);
});

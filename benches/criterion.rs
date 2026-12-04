use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use seq_macro::seq;

mod common;

seq!(N in 01..=04 {
    use advent::days::{#(day~N,)*};
    #(
        #[allow(clippy::unnecessary_mut_passed)]
        fn bench_day~N(c: &mut Criterion) {
            let input = common::read_input(stringify!(N));
            let mut group = c.benchmark_group(concat!("day", stringify!(N)));
            group.bench_function("part1", |b| {
                b.iter_batched(
                    || input.clone(),
                    |mut scratch| day~N::part1(&mut scratch),
                    BatchSize::SmallInput,
                )
            });
            group.bench_function("part2", |b| {
                b.iter_batched(
                    || input.clone(),
                    |mut scratch| day~N::part2(&mut scratch),
                    BatchSize::SmallInput,
                )
            });
            group.finish();
        }
    )*

    criterion_group! {
        name = benches;
        config = Criterion::default().sample_size(10000).measurement_time(std::time::Duration::from_secs(25));
        targets = #(bench_day~N,)*
    }
});

criterion_main!(benches);

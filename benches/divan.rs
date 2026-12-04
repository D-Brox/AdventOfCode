use std::alloc::System;

use divan::AllocProfiler;
use seq_macro::seq;

mod common;

#[global_allocator]
static ALLOC: AllocProfiler<System> = AllocProfiler::system();

seq!(N in 01..=04 {
    #(
        #[divan::bench_group]
        mod day~N {
            use crate::common;
            use advent::days::day~N;

            #[allow(clippy::unnecessary_mut_passed)]
            #[divan::bench(min_time = 5)]
            fn part1(bencher: divan::Bencher) {
                let input = common::read_input(stringify!(N));
                bencher
                    .with_inputs(|| input.clone())
                    .bench_values(|mut scratch| day~N::part1(&mut scratch));
            }

            #[allow(clippy::unnecessary_mut_passed)]
            #[divan::bench(min_time = 5)]
            fn part2(bencher: divan::Bencher) {
                let input = common::read_input(stringify!(N));
                bencher
                    .with_inputs(|| input.clone())
                    .bench_values(|mut scratch| day~N::part2(&mut scratch));
            }
        }
    )*
});

fn main() {
    divan::main();
}

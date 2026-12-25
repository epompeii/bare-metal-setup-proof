use std::hint::black_box;
use std::time::Duration;

use bare_metal_setup_proof::{count_primes, median, mix};
use criterion::{criterion_group, criterion_main, Criterion};

fn suite(c: &mut Criterion) {
    c.bench_function("mix", |b| b.iter(|| mix(black_box(42))));
    c.bench_function("count_primes", |b| b.iter(|| count_primes(black_box(10_000))));
    c.bench_function("median", |b| b.iter(|| median(black_box(1_000))));
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_secs(1))
        .measurement_time(Duration::from_secs(4));
    targets = suite
}
criterion_main!(benches);

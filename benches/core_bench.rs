use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use rust_perf_lib::compute_score;

fn bench_compute_score(c: &mut Criterion) {
    let mut group = c.benchmark_group("compute_score");

    for size in [1_000usize, 50_000, 250_000] {
        let data: Vec<u64> = (0..size as u64).collect();
        group.bench_with_input(BenchmarkId::from_parameter(size), &data, |b, d| {
            b.iter(|| compute_score(black_box(d)))
        });
    }

    group.finish();
}

criterion_group!(benches, bench_compute_score);
criterion_main!(benches);
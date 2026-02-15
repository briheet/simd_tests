use criterion::{black_box, criterion_group, criterion_main, Criterion};
use simd_test::add::{normal_addition, simd_addition};

fn criterion_benchmark(c: &mut Criterion) {
    let data: Vec<u32> = (0..1_000_000).collect();

    c.bench_function("normal_addition", |b| {
        b.iter(|| normal_addition(black_box(&data)))
    });

    c.bench_function("simd_addition", |b| {
        b.iter(|| simd_addition(black_box(&data)))
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);

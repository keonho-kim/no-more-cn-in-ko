use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::hint::black_box;
fn bench(c: &mut Criterion) {
    let dictionary = no_more_cn_in_ko::dictionary();
    let mut group = c.benchmark_group("batch");
    group.warm_up_time(std::time::Duration::from_millis(200));
    group.measurement_time(std::time::Duration::from_secs(1));
    group.sample_size(20);
    for (name, input) in [
        ("short", "學校 音乐 娱乐".to_owned()),
        (
            "mixed",
            "한국어로 學校와 音乐, 娱乐을 說明합니다. 😀\n".repeat(128),
        ),
        ("han", "中國漢字大學教育文化科學技術發展".repeat(128)),
        (
            "korean",
            "한글과 English, 숫자 123, 이모지 😀는 그대로 둡니다.\n".repeat(128),
        ),
    ] {
        group.throughput(Throughput::Bytes(input.len() as u64));
        group.bench_with_input(name, &input, |b, input| {
            b.iter(|| dictionary.convert(black_box(input)))
        });
    }
    group.finish();
}
criterion_group!(benches, bench);
criterion_main!(benches);

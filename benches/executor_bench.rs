//! 执行器基准测试

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use sqlrustgo::Engine;

fn bench_simple_select(c: &mut Criterion) {
    let mut db = Engine::new();
    db.execute("CREATE TABLE users (id INTEGER, name TEXT)").unwrap();
    db.execute("INSERT INTO users VALUES (1, 'test')").unwrap();

    c.bench_function("simple_select", |b| {
        b.iter(|| {
            db.execute(black_box("SELECT * FROM users WHERE id = 1"))
                .unwrap()
        })
    });
}

fn bench_insert_batch(c: &mut Criterion) {
    let mut db = Engine::new();
    db.execute("CREATE TABLE users (id INTEGER, name TEXT)").unwrap();

    let mut group = c.benchmark_group("insert_batch");
    for size in [10, 100, 1000].iter() {
        group.bench_with_input(BenchmarkId::new("insert", size), size, |b, &size| {
            b.iter(|| {
                for i in 0..size {
                    db.execute(&format!("INSERT INTO users VALUES ({}, 'test_{}')", i, i))
                        .unwrap();
                }
            })
        });
    }
    group.finish();
}

fn bench_where_clause(c: &mut Criterion) {
    let mut db = Engine::new();
    db.execute("CREATE TABLE users (id INTEGER, age INTEGER)").unwrap();
    
    for i in 0..100 {
        db.execute(&format!("INSERT INTO users VALUES ({}, {})", i, i * 2)).unwrap();
    }

    c.bench_function("where_clause", |b| {
        b.iter(|| {
            db.execute(black_box("SELECT * FROM users WHERE age > 18"))
                .unwrap()
        })
    });
}

fn bench_update(c: &mut Criterion) {
    let mut db = Engine::new();
    db.execute("CREATE TABLE users (id INTEGER, name TEXT)").unwrap();
    db.execute("INSERT INTO users VALUES (1, 'test')").unwrap();

    c.bench_function("simple_update", |b| {
        b.iter(|| {
            db.execute(black_box("UPDATE users SET name = 'updated' WHERE id = 1"))
                .unwrap()
        })
    });
}

fn bench_delete(c: &mut Criterion) {
    let mut db = Engine::new();
    db.execute("CREATE TABLE users (id INTEGER, name TEXT)").unwrap();

    c.bench_function("simple_delete", |b| {
        b.iter(|| {
            db.execute("INSERT INTO users VALUES (1, 'test')").unwrap();
            db.execute(black_box("DELETE FROM users WHERE id = 1"))
                .unwrap();
        })
    });
}

criterion_group!(benches, bench_simple_select, bench_insert_batch, bench_where_clause, bench_update, bench_delete);
criterion_main!(benches);

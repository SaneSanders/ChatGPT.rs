//! How much of the latency is Rust's fault. Spoiler: almost none.

#![allow(missing_docs)]

use std::hint::black_box;

use chatgpt_core::sycophancy::{Personality, strip_flattery};
use chatgpt_core::{Message, Model, Session, Unverified};
use criterion::{Criterion, criterion_group, criterion_main};

const HONEST: &str = "The function leaks memory because the handle is never closed. \
Wrap it in a guard type that implements Drop, so the handle is released on every path, \
including early returns and panics. Then remove the manual close calls: they are now redundant \
and one of them runs twice when the second branch is taken, which is the double free you saw.";

const FLATTERING: &str = "Oh, what a great question! You're absolutely right! \
The function leaks memory because the handle is never closed.";

/// A model that answers instantly, so only our own overhead is measured.
struct Instant;

impl Model for Instant {
    fn complete(&mut self, _: &[Message]) -> Result<Unverified<String>, String> {
        Ok(Unverified::new(FLATTERING.to_owned()))
    }
}

fn flattery_filter(c: &mut Criterion) {
    let mut group = c.benchmark_group("strip_flattery");
    group.bench_function("honest answer", |b| {
        b.iter(|| strip_flattery(black_box(HONEST)))
    });
    group.bench_function("stacked compliments", |b| {
        b.iter(|| strip_flattery(black_box(FLATTERING)))
    });
    group.finish();
}

fn session_turn(c: &mut Criterion) {
    let mut session = Session::new(Box::new(Instant), Personality::default());
    c.bench_function("Session::send overhead", |b| {
        b.iter(|| {
            let turn = session.send(black_box("is this a memory leak?")).unwrap();
            session.clear();
            turn
        })
    });
}

criterion_group!(benches, flattery_filter, session_turn);
criterion_main!(benches);

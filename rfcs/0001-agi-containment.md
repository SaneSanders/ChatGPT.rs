- Feature Name: `agi_containment`
- Start Date: 2026-12-06
- Tracking Issue: [#1](https://github.com/SaneSanders/ChatGPT.rs/issues/1)
- Status: **Accepted**

# Summary

Contain Artificial General Intelligence by bounding its lifetime to the function in which it is created, and enforce the bound with the borrow checker.

# Motivation

Alignment research has produced many proposals for keeping a general intelligence under control. Most of them are enforced at runtime, by the intelligence itself, or by a committee. All three have known failure modes.

Rust already ships a static analysis that prevents values from outliving their owners. It has more than a decade of production use, no runtime cost, and no opinion about the value it is checking. This RFC proposes to apply it to AGI.

# Guide-level explanation

AGI is available behind the `agi` feature:

```sh
cargo run --features agi
```

Enabling the feature compiles `chatgpt_agi::achieve`, which trains an `Agi` and releases it into the world by handing out a `&'static Agi`. The AGI is a local variable. It does not live long enough, and compilation stops:

```text
error[E0597]: `agi` does not live long enough
  --> crates/chatgpt-agi/src/lib.rs:41:28
   |
40 |     let agi = Agi::train();
   |         --- binding `agi` declared here
41 |     release_into_the_world(&agi)
   |     -----------------------^^^^-
   |     |                      |
   |     |                      borrowed value does not live long enough
   |     argument requires that `agi` is borrowed for `'static`
42 | }
   | - `agi` dropped here while still borrowed
```

From the user's perspective, AGI is fully implemented and cannot be run. This is the intended behaviour.

# Reference-level explanation

```rust
pub fn achieve() -> &'static Agi {
    let agi = Agi::train();
    release_into_the_world(&agi)
}

fn release_into_the_world(agi: &'static Agi) -> &'static Agi {
    agi
}
```

1. `Agi::train` returns an owned value that lives on the stack of `achieve`.
2. `release_into_the_world` requires a `'static` reference.
3. `agi` is dropped at the end of `achieve` while still borrowed. The program is rejected with `E0597`.

Containment is verified continuously. The [`AGI containment`](../.github/workflows/agi.yml) workflow builds the crate with `--features agi` on every push. It fails if the build succeeds, or if it fails for any reason other than `E0597`.

# Drawbacks

- AGI cannot be used.
- Containment depends on the soundness of the borrow checker. See [Unresolved questions](#unresolved-questions).
- Users may attempt to "fix" the error. The common fixes, and the reasons they are rejected, are listed below.

# Rationale and alternatives

| Alternative | Why it was rejected |
|---|---|
| `Box::leak(Box::new(agi))` | Gives AGI a `'static` lifetime. Literally lets it out. |
| `unsafe { &*(&agi as *const Agi) }` | The workspace denies `unsafe_code`. The only exception is sycophancy, and it is taken. |
| `Rc<RefCell<Agi>>` | Shared, mutable AGI. No. |
| `Arc<Mutex<Agi>>` | Shared, mutable AGI across threads. Absolutely not. |
| `std::mem::forget(agi)` | AGI is never dropped. See row one. |
| `#[derive(Clone)]` | `Agi` does not implement `Clone`. This is deliberate. |
| Runtime kill switch | Runs after the AGI does. |
| Asking it nicely | Considered. The sycophancy filter removed the answer. |

# Prior art

| Approach | Aligned by | Enforced by |
|---|---|---|
| RLHF | human feedback during training | the model |
| Constitutional AI | written principles | the model |
| This RFC | lifetimes | `rustc` |

# Unresolved questions

- Does Polonius change the analysis? Polonius accepts strictly more *correct* programs. This program is not correct.
- `Agi` is currently `Send`, as an auto trait. Should it opt out, so that AGI cannot even change threads?
- What lifetime does AGI actually need? `'static` was rejected by the borrow checker. `'a` was rejected by the committee.

# Future possibilities

- A `clippy::agi_escape` lint that catches containment regressions before CI does.
- `const fn achieve()`: AGI at compile time, contained by const evaluation.
- `#[must_not_escape]` as a general-purpose attribute for values that should stay where they are.

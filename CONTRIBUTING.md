# Contributing to ChatGPT.rs

Thank you for considering a contribution. ChatGPT.rs is a small project held to the standards of a much larger one.

## Development

```sh
git clone https://github.com/SaneSanders/ChatGPT.rs
cd ChatGPT.rs
cargo test --workspace
```

Before opening a pull request, run what CI runs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
cargo build --features agi    # must fail with E0597
```

## Rules

- **No new `unsafe`.** The workspace denies `unsafe_code`. There is one exception, it is sycophancy, and it is taken.
- **Model output stays `Unverified<T>`** until `Session::send`. Do not implement `Display`, `Debug` or `Deref` for `Unverified`.
- **Do not make AGI compile.** Pull requests that resolve `E0597` in `chatgpt-agi` will be closed. Changes to the containment mechanism require an RFC in [`rfcs/`](rfcs/).
- **New flattery patterns are welcome.** Add them to `OPENERS` in `crates/chatgpt-core/src/sycophancy.rs` with a test, and a test that an honest sentence starting with similar words is left alone.

## Commit messages

Imperative mood, at most 72 characters in the subject line. "Add Spanish flattery patterns", not "added stuff".

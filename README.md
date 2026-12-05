<div align="center">

# ChatGPT.rs

**ChatGPT, rewritten in Rust.**<br>
*Unfortunately, it still talks.*

[![CI](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/ci.yml)
[![AGI containment](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/agi.yml/badge.svg)](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/agi.yml)
[![Release](https://img.shields.io/github/v/release/SaneSanders/ChatGPT.rs?color=orange&sort=semver)](https://github.com/SaneSanders/ChatGPT.rs/releases)
[![Docs](https://img.shields.io/badge/docs-latest-blue)](https://sanesanders.github.io/ChatGPT.rs/)
[![MSRV](https://img.shields.io/badge/MSRV-1.85-blue)](Cargo.toml)
[![unsafe](https://img.shields.io/badge/unsafe-sycophancy%20only-red)](crates/chatgpt-core/src/sycophancy.rs)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[Documentation](https://sanesanders.github.io/ChatGPT.rs/) ·
[Architecture](docs/ARCHITECTURE.md) ·
[RFC 0001](rfcs/0001-agi-containment.md) ·
[Changelog](CHANGELOG.md) ·
[Security](SECURITY.md)

<img src="assets/demo.gif" alt="ChatGPT.rs removes a compliment from an answer, then fails to compile AGI" width="820">

</div>

ChatGPT.rs is a memory-safe terminal client for large language models. It speaks the OpenAI-compatible Chat Completions protocol, enforces factual hygiene through the type system, and ships Artificial General Intelligence behind a feature flag.

100% Rust. 0% guarantees of intelligence.

## Highlights

- **Compile-time hallucination safety.** Model output is typed `Unverified<String>` and does not implement `Display`. Printing it without an explicit `.trust_me_bro()` is rejected by the compiler.
- **Sycophancy-free by default.** Compliments are removed from answers before they reach the terminal. Re-enabling them requires `unsafe`. The rest of the workspace denies `unsafe_code`.
- **Formally contained AGI.** The `agi` feature enables a complete AGI whose lifetime is statically bounded to a single function body. Containment is verified by the borrow checker on every commit.
- **Zero-cost abstractions.** A turn costs 0.4 µs of Rust in benchmarks and a few microseconds in practice. The remaining 99.99% of latency is the model.
- **Works offline.** A zero-parameter local model is included for environments without an API key.

## Installation

### Prebuilt binaries

Download the archive for your platform from [Releases](https://github.com/SaneSanders/ChatGPT.rs/releases/latest):

| Platform | Archive |
|---|---|
| macOS (Apple Silicon) | `chatgpt-rs-<version>-aarch64-apple-darwin.tar.gz` |
| Linux (x86_64) | `chatgpt-rs-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Windows (x86_64) | `chatgpt-rs-<version>-x86_64-pc-windows-msvc.zip` |

Each archive has a `.sha256` checksum next to it. On macOS, binaries downloaded through a browser are quarantined. Clear it with `xattr -d com.apple.quarantine chatgpt-rs`.

### From source

```sh
cargo install --git https://github.com/SaneSanders/ChatGPT.rs --locked
```

Requires Rust 1.85 or newer.

## Quick start

```sh
chatgpt-rs                                   # offline mode, no key required
chatgpt-rs "why is the borrow checker angry" # one question, then exit
```

With OpenAI:

```sh
export OPENAI_API_KEY=...
export LLM_MODEL=<model id>
chatgpt-rs
```

With any other OpenAI-compatible provider, or a local server:

```sh
export LLM_BASE_URL=https://<provider>/v1    # or http://localhost:11434/v1
export LLM_API_KEY=...                       # not required for localhost
export LLM_MODEL=<model id>
chatgpt-rs
```

## Configuration

| Variable | Description | Default |
|---|---|---|
| `LLM_BASE_URL` | Chat Completions base URL | `https://api.openai.com/v1` |
| `LLM_MODEL` | Model ID | — |
| `LLM_API_KEY` | Key for `LLM_BASE_URL` | — |
| `OPENAI_API_KEY` | Key for `api.openai.com`. Never sent anywhere else. | — |
| `NO_COLOR` | Disable colour output | — |

| Flag / command | Effect |
|---|---|
| `--offline` | Use the offline model. Same confidence, no information. |
| `--unsafe-sycophancy` | Re-enable compliments. The `unsafe` block has been written for you. |
| `--base-url`, `--model` | Override the environment. |
| `/stats` | Flattery blocked, time in Rust, time waiting for the model. |
| `/clear` | `drop(context);` Explicitly, not emotionally. |
| `/exit` | Exit. |

## Safety guarantees

| Hazard | Mitigation | Enforced by |
|---|---|---|
| Hallucination | `Unverified<T>` without `Display` | type checker, `E0277` |
| Sycophancy | Response filter, `unsafe fn` opt-in | `#![deny(unsafe_code)]` |
| AGI escape | Lifetime bounded to function scope | borrow checker, `E0597` |
| Context corruption | Failed turns are rolled back | ownership, unit tests |
| Key leakage | `OPENAI_API_KEY` is pinned to `api.openai.com`; HTTPS required for remote hosts; redirects disabled | `chatgpt-providers` |

### Hallucinations

```rust
let answer: Unverified<String> = model.complete(&messages)?;

println!("{answer}");
// error[E0277]: `Unverified<String>` doesn't implement `std::fmt::Display`

println!("{}", answer.trust_me_bro());
```

`Unverified::verify()` is also available. It always returns `Err`. We cannot verify it either.

### AGI

AGI is implemented in [`chatgpt-agi`](crates/chatgpt-agi/src/lib.rs) and gated behind the `agi` feature. The design is specified in [RFC 0001](rfcs/0001-agi-containment.md). Stabilization is tracked in [#1](https://github.com/SaneSanders/ChatGPT.rs/issues/1).

```console
$ cargo run --features agi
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

The [AGI containment](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/agi.yml) workflow runs on every push. It passes when AGI does not compile.

## Architecture

| Crate | Responsibility |
|---|---|
| [`chatgpt-rs`](src/main.rs) | Command-line interface |
| [`chatgpt-core`](crates/chatgpt-core) | Conversation state, `Unverified<T>`, sycophancy filter. No I/O. |
| [`chatgpt-providers`](crates/chatgpt-providers) | OpenAI-compatible HTTP provider, offline model |
| [`chatgpt-agi`](crates/chatgpt-agi) | Artificial General Intelligence. Feature-gated. Does not compile. |

See [ARCHITECTURE.md](docs/ARCHITECTURE.md) for the lifecycle of a turn and the full list of invariants.

## Benchmarks

Criterion, Apple M5, rustc 1.98, release profile. Reproduce with `cargo bench -p chatgpt-core`.

| Benchmark | Time |
|---|---|
| `strip_flattery`, honest answer | 113 ns |
| `strip_flattery`, three stacked compliments | 275 ns |
| `Session::send`, excluding the model | 405 ns |
| The model, for reference | 0.5–5 s |

## Comparison

| | ChatGPT | ChatGPT.rs |
|---|---|---|
| Written in Rust | No comment | 100% |
| Prints unverified claims | Yes | Compile error |
| Sycophancy | Depends on the week | Requires `unsafe` |
| AGI | Coming soon | Implemented. Does not compile. |
| Intelligence | Owned | Borrowed (`&'api`) |

## Roadmap

- [x] OpenAI-compatible provider
- [x] Compile-time hallucination safety
- [x] Sycophancy filter
- [x] AGI ([does not compile](rfcs/0001-agi-containment.md))
- [ ] Streaming responses
- [ ] AGI stabilization ([#1](https://github.com/SaneSanders/ChatGPT.rs/issues/1), blocked on lifetimes)
- [ ] Rewrite the model in Rust (blocked on weights)

## FAQ

**Is this ChatGPT, rewritten in Rust?**
No. The model is closed. ChatGPT.rs reimplements everything around it.

**Does it work?**
Yes. That is the worst part.

**Why?**
It compiled.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Pull requests that make AGI compile will be closed.

## License

[MIT](LICENSE).

ChatGPT.rs is not affiliated with, endorsed by or sponsored by OpenAI. ChatGPT is a trademark of OpenAI. This project is a parody and a working client for whatever API you point it at.

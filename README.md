# ChatGPT.rs 🦀

> We rewrote ChatGPT in Rust. Unfortunately, it still talks.

[![CI](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/ci.yml)
[![AGI containment](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/agi.yml/badge.svg)](https://github.com/SaneSanders/ChatGPT.rs/actions/workflows/agi.yml)

![ChatGPT.rs blocks a compliment, then fails to compile AGI](assets/demo.gif)

A real, working terminal client for any OpenAI-compatible API.
100% Rust. 0% guarantees of intelligence.

Every joke below is enforced by the code. One of them is enforced by the compiler.

## Features

- **Hallucinations are caught at compile time.** Every answer from a model is an `Unverified<String>`. It doesn't implement `Display`, so printing one is a type error. To use an answer, you have to call `.trust_me_bro()`. A [doctest](src/unverified.rs) makes sure the hallucination keeps not compiling.
- **Sycophancy is disabled by default.** The system prompt forbids flattery, and a filter strips "Great question!" and "You're absolutely right!" when the model does it anyway. Turning it back on is an `unsafe fn`. It is the only `unsafe` in the codebase.
- **AGI is implemented.** It's behind a feature flag. The borrow checker won't let it outlive the function it was born in. We believe this is the first formally verified alignment strategy. [CI checks it on every push](.github/workflows/agi.yml).
- **Blazingly fast.** Every answer shows how long you waited for the model and how long Rust took. Rust is about 0.001% of it. We are not apologizing.
- **Works without an API key.** The offline model has zero parameters and artificial latency, for authenticity.

## Achieve AGI

```console
$ cargo run --features agi
error[E0597]: `agi` does not live long enough
  --> src/agi.rs:33:28
   |
32 |     let agi = Agi::train();
   |         --- binding `agi` declared here
33 |     release_into_the_world(&agi)
   |     -----------------------^^^^-
   |     |                      |
   |     |                      borrowed value does not live long enough
   |     argument requires that `agi` is borrowed for `'static`
34 | }
   | - `agi` dropped here while still borrowed
```

The AGI containment badge above is green when AGI does **not** compile.

## Hallucinations

```rust
let answer: Unverified<String> = model.complete(&messages)?;

println!("{answer}");
// error[E0277]: `Unverified<String>` doesn't implement `std::fmt::Display`

println!("{}", answer.trust_me_bro()); // compiles. industry standard.
```

There is also `.verify()`. It always returns `Err`. We can't verify it either.

## Run

```sh
git clone https://github.com/SaneSanders/ChatGPT.rs
cd ChatGPT.rs
cargo run --release
```

No API key? It starts in offline mode.

With a real model, through any OpenAI-compatible Chat Completions API:

```sh
export OPENAI_API_KEY=...          # only ever sent to api.openai.com
export LLM_MODEL=<model id>
cargo run --release
```

Another provider:

```sh
export LLM_BASE_URL=https://<your provider>/v1
export LLM_API_KEY=...
export LLM_MODEL=<model id>
cargo run --release
```

A local server on localhost needs no key:

```sh
LLM_BASE_URL=http://localhost:11434/v1 LLM_MODEL=<model id> cargo run --release
```

| | |
|---|---|
| `cargo run --release -- "question"` | ask once and exit |
| `--offline` | skip the model. same confidence, no information |
| `--unsafe-sycophancy` | bring the compliments back. we wrote the `unsafe` block for you |
| `/stats` | flattery blocked, time in Rust vs. time waiting for the model |
| `/clear` | `drop(context);` explicitly, not emotionally |

## Benchmarks

| | ChatGPT | ChatGPT.rs |
|---|---|---|
| Written in Rust | no comment | 100% |
| Latency | the model | the model + a few µs |
| Prints unverified claims | yes | type error |
| Sycophancy | depends on the week | `unsafe` |
| AGI | coming soon | implemented, does not compile |
| Intelligence | owned | borrowed (`&'api`) |

## FAQ

**Is this actually ChatGPT, rewritten in Rust?**
No. Nobody outside OpenAI has the weights. We rewrote the part we could reach: everything around the model.

**Does it work?**
Yes. That's the worst part.

**Why?**
It compiled.

---

MIT. Not affiliated with OpenAI. ChatGPT is a trademark of OpenAI. This is a parody that talks to whatever API you point it at.

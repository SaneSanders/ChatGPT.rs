# Architecture

ChatGPT.rs is a Cargo workspace of four crates. Dependencies point one way: towards `chatgpt-core`.

```text
                    ┌──────────────┐
                    │  chatgpt-rs  │  CLI
                    └──────┬───────┘
          ┌────────────────┼─────────────────┐
          ▼                │                 ▼
┌───────────────────┐      │       ┌───────────────────┐
│ chatgpt-providers │      │       │    chatgpt-agi    │  feature-gated,
└─────────┬─────────┘      │       └───────────────────┘  does not compile
          ▼                ▼
        ┌────────────────────┐
        │    chatgpt-core    │  no I/O
        └────────────────────┘
```

## Crates

### `chatgpt-core`

Pure logic. No network, no filesystem, no terminal.

- `Message`, `Role` and the `Model` trait.
- `Session`: the context window, per-turn timing, and rollback of failed turns.
- `Unverified<T>`: model output that cannot be displayed without explicit trust.
- `sycophancy`: the `Personality`, the system prompts, and `strip_flattery`.

### `chatgpt-providers`

- `OpenAiCompatible`: a blocking HTTP client for `POST {base}/chat/completions`. TLS through rustls, redirects disabled, 180-second timeout.
- `Offline`: a zero-parameter model. Deterministic (FNV-1a over the prompt), with 350–850 ms of artificial latency.

### `chatgpt-agi`

Artificial General Intelligence. See [RFC 0001](../rfcs/0001-agi-containment.md).

### `chatgpt-rs`

The command-line interface: argument parsing, the REPL, one-shot mode, colour output (respects `NO_COLOR`).

## Lifecycle of a turn

1. The user's message is appended to the context.
2. `Model::complete` receives the full context. Everything inside this call is counted as model time.
3. The answer arrives as `Unverified<String>`. `Session::send` calls `trust_me_bro()`. This is the only place in library code where model output is trusted.
4. Unless sycophancy was enabled through `unsafe`, `strip_flattery` removes compliments from the start of the answer.
5. The filtered answer is appended to the context. The model never sees its own flattery.
6. All remaining time is counted as Rust time.

If step 2 fails, the user's message is removed and the context is exactly as it was before the turn.

## Invariants

| Invariant | Enforced by |
|---|---|
| Model output is never displayed unverified | `Unverified<T>` has no `Display`; `compile_fail` doctest |
| No `unsafe` except sycophancy | workspace lint `unsafe_code = "deny"` |
| AGI does not compile | CI job `AGI containment` |
| `OPENAI_API_KEY` is only sent to `api.openai.com` | unit test `openai_key_stays_with_openai` |
| Plain HTTP only to loopback hosts | unit test `plain_http_only_for_localhost` |
| A failed turn does not change the context | unit test `failed_turn_leaves_context_untouched` |

## Performance

Measured with Criterion on an Apple M5, rustc 1.98, release profile. Reproduce with `cargo bench -p chatgpt-core`.

| Benchmark | Time |
|---|---|
| `strip_flattery`, honest answer | 113 ns |
| `strip_flattery`, three stacked compliments | 275 ns |
| `Session::send`, excluding the model | 405 ns |

A typical model takes between 0.5 and 5 seconds to answer. ChatGPT.rs accounts for less than 0.01% of that, even on a cold first turn. Further optimisation is not planned.

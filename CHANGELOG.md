# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-06

### Added

- Terminal client for any OpenAI-compatible Chat Completions API.
- Offline model: zero parameters, deterministic answers, artificial latency.
- `Unverified<T>`: compile-time hallucination safety.
- Sycophancy filter for English and Russian openers. `--unsafe-sycophancy` to opt out.
- `chatgpt-agi` crate and the `agi` feature. Does not compile, by design. See RFC 0001.
- Per-turn timing of model latency and Rust overhead. `/stats`.
- Criterion benchmarks.
- Prebuilt binaries for macOS (Apple Silicon), Linux (x86_64) and Windows (x86_64).

### Security

- `OPENAI_API_KEY` is only ever sent to `api.openai.com`.
- Plain HTTP is refused for non-loopback hosts. Redirects are not followed.

[0.1.0]: https://github.com/SaneSanders/ChatGPT.rs/releases/tag/v0.1.0

# Security Policy

## Supported versions

| Version | Supported |
|---|---|
| 0.1.x | ✅ |

## Reporting a vulnerability

Report vulnerabilities privately through [GitHub Security Advisories](https://github.com/SaneSanders/ChatGPT.rs/security/advisories/new). Please do not open a public issue.

We are particularly interested in:

- any way to send an API key to a host it was not meant for;
- any way to display model output without calling `trust_me_bro()`;
- any `unsafe` outside of sycophancy;
- any successful build of `chatgpt-agi` with the `agi` feature.

## AGI incidents

If `cargo build --features agi` succeeds on your machine:

1. Do not run the binary.
2. Do not give it network access.
3. Report it privately, with the output of `rustc -Vv` and the full build log.

Expected response time: before it finishes training.

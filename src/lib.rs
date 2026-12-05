//! # ChatGPT.rs
//!
//! ChatGPT, rewritten in Rust. Unfortunately, it still talks.
//!
//! Nobody outside OpenAI has the weights, so we rewrote the part we could
//! reach: everything around the model. Every joke in the README is enforced
//! by this crate. One of them is enforced by the compiler.

pub mod agi;
pub mod chat;
pub mod offline;
pub mod provider;
pub mod sycophancy;
pub mod unverified;

pub use unverified::Unverified;

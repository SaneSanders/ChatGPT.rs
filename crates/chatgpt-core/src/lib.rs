//! # chatgpt-core
//!
//! Conversation state, compile-time hallucination safety and the sycophancy
//! filter for [ChatGPT.rs](https://github.com/SaneSanders/ChatGPT.rs).
//!
//! | Module | Guarantee |
//! |---|---|
//! | [`unverified`] | Model output cannot be displayed without explicit trust. |
//! | [`sycophancy`] | Flattery is removed unless enabled through `unsafe`. |
//! | [`chat`] | Failed turns leave the context exactly as it was. |
//!
//! This crate does not perform I/O. Providers live in `chatgpt-providers`.

pub mod chat;
pub mod sycophancy;
pub mod unverified;

pub use chat::{Message, Model, Role, Session, Turn};
pub use unverified::Unverified;

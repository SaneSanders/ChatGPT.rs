//! # chatgpt-providers
//!
//! Model providers for [ChatGPT.rs](https://github.com/SaneSanders/ChatGPT.rs).
//!
//! | Provider | Intelligence | Latency |
//! |---|---|---|
//! | [`openai::OpenAiCompatible`] | borrowed from the API | the model's |
//! | [`offline::Offline`] | none | artificial, for authenticity |
//!
//! Both implement [`chatgpt_core::Model`] and return
//! [`Unverified`](chatgpt_core::Unverified) answers.

pub mod offline;
pub mod openai;

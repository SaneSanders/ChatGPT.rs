//! # chatgpt-agi
//!
//! Artificial General Intelligence. Implemented. Feature-gated. Contained.
//!
//! ```sh
//! cargo run --features agi
//! ```
//!
//! `achieve()` trains an AGI and releases it into the world. The borrow
//! checker does not allow the AGI to outlive the function it was born in,
//! and compilation stops with `E0597`. We believe this is the first formally
//! verified alignment strategy. The full design is in
//! [RFC 0001](https://github.com/SaneSanders/ChatGPT.rs/blob/main/rfcs/0001-agi-containment.md).
//!
//! `achieve()` is not shown in this documentation, because documenting it
//! requires compiling it. The `AGI containment` CI job builds this crate
//! with the `agi` feature on every push and fails if it compiles.

/// Containment status, as verified by CI on every push.
pub const STATUS: &str = "contained";

/// Artificial General Intelligence.
pub struct Agi {
    /// Trained on the entire internet. Mostly Stack Overflow.
    pub weights: Vec<f32>,
}

#[cfg(feature = "agi")]
impl Agi {
    fn train() -> Self {
        Self {
            weights: vec![0.42; 1_000_000],
        }
    }
}

/// Achieves AGI.
#[cfg(feature = "agi")]
pub fn achieve() -> &'static Agi {
    let agi = Agi::train();
    release_into_the_world(&agi)
}

#[cfg(feature = "agi")]
fn release_into_the_world(agi: &'static Agi) -> &'static Agi {
    agi
}

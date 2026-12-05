//! Artificial General Intelligence.
//!
//! Implemented. Feature-gated. Contained.
//!
//! ```sh
//! cargo run --features agi
//! ```
//!
//! [`achieve`] creates an AGI and tries to hand it to the rest of the world.
//! The borrow checker does not allow it to outlive the function it was born
//! in. We believe this is the first formally verified alignment strategy.
//! CI makes sure it stays that way.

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

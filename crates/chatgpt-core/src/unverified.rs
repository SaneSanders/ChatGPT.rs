//! Hallucinations, caught at compile time.
//!
//! Every answer that comes out of a model is wrapped in [`Unverified`]. It
//! deliberately does not implement `Display`, so printing a hallucination by
//! accident is a type error:
//!
//! ```compile_fail
//! # use chatgpt_core::Unverified;
//! let answer = Unverified::new(String::from("The Eiffel Tower is in Berlin."));
//! println!("{answer}"); // error[E0277]: `Unverified<String>` doesn't implement `std::fmt::Display`
//! ```
//!
//! To use an answer anyway, you have to say it out loud:
//!
//! ```
//! # use chatgpt_core::Unverified;
//! let answer = Unverified::new(String::from("The Eiffel Tower is in Paris."));
//! println!("{}", answer.trust_me_bro());
//! ```

/// Something a model said. Possibly true.
#[must_use = "ignoring a model's answer is the only fully safe way to use it, but you probably meant to call .trust_me_bro()"]
pub struct Unverified<T>(T);

impl<T> Unverified<T> {
    /// Wraps something a model said.
    pub fn new(answer: T) -> Self {
        Self(answer)
    }

    /// Takes the answer without checking it. Industry standard.
    pub fn trust_me_bro(self) -> T {
        self.0
    }

    /// Checks the answer against reality.
    ///
    /// # Errors
    ///
    /// Always. We can't verify it either. You get the answer back, still
    /// unverified, and can call [`Unverified::trust_me_bro`] like everyone else.
    pub fn verify(self) -> Result<T, Self> {
        Err(self)
    }

    /// Transforms the answer. It stays unverified: garbage in, garbage out, but typed.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Unverified<U> {
        Unverified(f(self.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verification_never_succeeds() {
        let answer = Unverified::new(42);
        let still_unverified = answer.verify().expect_err("verify() must fail");
        assert_eq!(still_unverified.trust_me_bro(), 42);
    }

    #[test]
    fn map_keeps_it_unverified() {
        let answer = Unverified::new("2 + 2 = 5").map(str::len);
        assert_eq!(answer.trust_me_bro(), 9);
    }
}

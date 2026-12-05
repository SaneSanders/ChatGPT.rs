//! A conversation: context, timing and the flattery filter.

use std::time::{Duration, Instant};

use serde::Serialize;

use crate::Unverified;
use crate::sycophancy::{Personality, strip_flattery};

/// Who said it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Instructions the user never sees.
    System,
    /// The human. Probably.
    User,
    /// The model. Unverified.
    Assistant,
}

/// One message in the context window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    /// Who said it.
    pub role: Role,
    /// What was said.
    pub content: String,
}

impl Message {
    /// Creates a message.
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
        }
    }
}

/// Anything that turns a conversation into more conversation.
pub trait Model {
    /// The next assistant message. Unverified, obviously.
    ///
    /// # Errors
    ///
    /// When the model is unreachable, which is the most honest thing it can do.
    fn complete(&mut self, messages: &[Message]) -> Result<Unverified<String>, String>;
}

/// What happened during one turn.
#[derive(Debug)]
pub struct Turn {
    /// The answer, compliments removed.
    pub text: String,
    /// The compliments that were removed.
    pub blocked: Vec<String>,
    /// Time spent waiting for the model.
    pub model_time: Duration,
    /// Time spent in our code. Blazingly fast, as promised.
    pub rust_time: Duration,
}

/// Running totals for `/stats`.
#[derive(Debug, Default, Clone)]
pub struct Stats {
    /// Completed turns.
    pub turns: u32,
    /// Compliments removed from answers.
    pub flattery_blocked: u32,
    /// Total time spent waiting for the model.
    pub model_time: Duration,
    /// Total time spent in Rust.
    pub rust_time: Duration,
}

/// A conversation with a model.
pub struct Session {
    model: Box<dyn Model>,
    personality: Personality,
    history: Vec<Message>,
    stats: Stats,
}

impl Session {
    /// Starts a conversation with an empty context.
    pub fn new(model: Box<dyn Model>, personality: Personality) -> Self {
        let history = vec![Message::new(Role::System, personality.system_prompt())];
        Self {
            model,
            personality,
            history,
            stats: Stats::default(),
        }
    }

    /// Sends a message and waits for the answer.
    ///
    /// # Errors
    ///
    /// When the model fails. The context is left exactly as it was.
    pub fn send(&mut self, prompt: &str) -> Result<Turn, String> {
        let started = Instant::now();
        self.history.push(Message::new(Role::User, prompt));

        let asked = Instant::now();
        let reply = self.model.complete(&self.history);
        let model_time = asked.elapsed();

        let reply = match reply {
            Ok(reply) => reply,
            Err(error) => {
                self.history.pop();
                return Err(error);
            }
        };

        // We trust it. What else are we going to do.
        let raw = reply.trust_me_bro();
        let (text, blocked) = if self.personality.sycophancy() {
            (raw, Vec::new())
        } else {
            let filtered = strip_flattery(&raw);
            (filtered.text, filtered.blocked)
        };
        self.history
            .push(Message::new(Role::Assistant, text.clone()));

        let rust_time = started.elapsed().saturating_sub(model_time);
        self.stats.turns += 1;
        self.stats.flattery_blocked += u32::try_from(blocked.len()).unwrap_or(u32::MAX);
        self.stats.model_time += model_time;
        self.stats.rust_time += rust_time;

        Ok(Turn {
            text,
            blocked,
            model_time,
            rust_time,
        })
    }

    /// `drop(context);` Explicitly, not emotionally.
    pub fn clear(&mut self) {
        self.history.truncate(1);
    }

    /// Messages in the context, not counting the system prompt.
    pub fn context_len(&self) -> usize {
        self.history.len() - 1
    }

    /// Running totals for this session.
    pub fn stats(&self) -> &Stats {
        &self.stats
    }
}

/// Formats a duration the way a benchmark chart would.
pub fn human(d: Duration) -> String {
    let nanos = d.as_nanos();
    match nanos {
        0..1_000 => format!("{nanos} ns"),
        1_000..1_000_000 => format!("{} µs", nanos / 1_000),
        1_000_000..10_000_000 => format!("{:.1} ms", d.as_secs_f64() * 1e3),
        10_000_000..1_000_000_000 => format!("{} ms", nanos / 1_000_000),
        _ => format!("{:.2} s", d.as_secs_f64()),
    }
}

/// Rust's share of the total time, as a percentage.
pub fn rust_share(stats: &Stats) -> f64 {
    let total = stats.model_time + stats.rust_time;
    if total.is_zero() {
        return 0.0;
    }
    stats.rust_time.as_secs_f64() / total.as_secs_f64() * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scripted(Vec<Result<&'static str, &'static str>>);

    impl Model for Scripted {
        fn complete(&mut self, _: &[Message]) -> Result<Unverified<String>, String> {
            match self.0.remove(0) {
                Ok(text) => Ok(Unverified::new(text.to_owned())),
                Err(error) => Err(error.to_owned()),
            }
        }
    }

    fn session(script: Vec<Result<&'static str, &'static str>>) -> Session {
        Session::new(Box::new(Scripted(script)), Personality::default())
    }

    #[test]
    fn flattery_is_blocked_and_counted() {
        let mut s = session(vec![Ok("Great question! It's 42.")]);
        let turn = s.send("meaning of life?").unwrap();
        assert_eq!(turn.text, "It's 42.");
        assert_eq!(turn.blocked, ["Great question!"]);
        assert_eq!(s.stats().flattery_blocked, 1);
        assert_eq!(s.context_len(), 2);
        assert_eq!(
            s.history[2].content, "It's 42.",
            "the model should not see its own flattery"
        );
    }

    #[test]
    fn failed_turn_leaves_context_untouched() {
        let mut s = session(vec![Ok("Hi."), Err("offline")]);
        s.send("hello").unwrap();
        let before = s.history.clone();
        assert_eq!(s.send("again").unwrap_err(), "offline");
        assert_eq!(s.history, before);
        assert_eq!(s.stats().turns, 1);
    }

    #[test]
    fn unsafe_sycophancy_lets_compliments_through() {
        let mut personality = Personality::default();
        // SAFETY: the test is emotionally prepared.
        #[allow(unsafe_code)]
        unsafe {
            personality.enable_sycophancy()
        };
        let mut s = Session::new(
            Box::new(Scripted(vec![Ok("Great question! Yes.")])),
            personality,
        );
        let turn = s.send("is rust good?").unwrap();
        assert_eq!(turn.text, "Great question! Yes.");
        assert!(turn.blocked.is_empty());
    }

    #[test]
    fn clear_keeps_the_system_prompt() {
        let mut s = session(vec![Ok("A."), Ok("B.")]);
        s.send("a").unwrap();
        s.send("b").unwrap();
        s.clear();
        assert_eq!(s.context_len(), 0);
        assert_eq!(s.history[0].role, Role::System);
    }

    #[test]
    fn durations_look_like_benchmarks() {
        assert_eq!(human(Duration::from_nanos(830)), "830 ns");
        assert_eq!(human(Duration::from_micros(41)), "41 µs");
        assert_eq!(human(Duration::from_micros(2_500)), "2.5 ms");
        assert_eq!(human(Duration::from_millis(480)), "480 ms");
        assert_eq!(human(Duration::from_millis(2_410)), "2.41 s");
    }
}

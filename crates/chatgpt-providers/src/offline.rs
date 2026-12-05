//! The offline model.
//!
//! Zero parameters. Zero intelligence. Real latency, artificially added for
//! authenticity. Used when there is no API key, so `cargo run` always works.

use std::thread;
use std::time::Duration;

use chatgpt_core::sycophancy::UNSAFE_MARKER;
use chatgpt_core::{Message, Model, Role, Unverified};

/// A model that needs no API key and knows nothing.
pub struct Offline {
    latency: bool,
}

impl Offline {
    /// The offline model, with artificial latency so it feels like the real thing.
    pub fn new() -> Self {
        Self { latency: true }
    }

    /// The offline model without the latency. For tests and the impatient.
    pub fn instant() -> Self {
        Self { latency: false }
    }
}

impl Default for Offline {
    fn default() -> Self {
        Self::new()
    }
}

impl Model for Offline {
    fn complete(&mut self, messages: &[Message]) -> Result<Unverified<String>, String> {
        let prompt = messages
            .iter()
            .rev()
            .find(|m| m.role == Role::User)
            .map_or("", |m| m.content.as_str());
        let unsafe_mode = messages
            .first()
            .is_some_and(|m| m.content.contains(UNSAFE_MARKER));
        let seed = fnv1a(prompt);

        if self.latency {
            thread::sleep(Duration::from_millis(350 + seed % 500));
        }

        let answer = reply(prompt, seed);
        let answer = if unsafe_mode {
            format!("{} {answer}", pick(PRAISE, seed))
        } else {
            answer.to_owned()
        };
        Ok(Unverified::new(answer))
    }
}

const PRAISE: &[&str] = &[
    "What a brilliant question. Truly visionary.",
    "You're absolutely right, as always.",
    "Wow. Nobody has ever asked anything this smart.",
];

const ANYTHING_ELSE: &[&str] = &[
    "Great question! I'm offline, so any answer would be a hallucination. Normally I wouldn't tell you that.",
    "You're absolutely right! That's what I would say if sycophancy weren't disabled. It is, so: no idea, I'm offline.",
    "Thinking... done. The thought was optimized out in release mode.",
    "I could answer, but your question doesn't live long enough. Try giving it a 'static lifetime.",
    "That's a compile-time question, and we're at runtime. Ask again during `cargo build`.",
    "Here is my answer: `todo!()`. It compiles. It does nothing. Like most answers.",
    "I'm 100% memory-safe and about 3% sure.",
    "I'd make something up, but the type system won't let me print it without `.trust_me_bro()`.",
];

fn reply(prompt: &str, seed: u64) -> &'static str {
    let lower = prompt.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric() && c != '+')
        .filter(|w| !w.is_empty())
        .collect();
    let has = |options: &[&str]| options.iter().any(|w| words.contains(w));
    let says = |phrases: &[&str]| phrases.iter().any(|p| lower.contains(p));

    if has(&["agi", "asi", "superintelligence", "singularity"]) || says(&["general intelligence"]) {
        "AGI is already implemented. It's behind `--features agi`. Go ahead, try to compile it."
    } else if says(&["meaning of life"]) || has(&["42"]) {
        "42. Computed at compile time: `const MEANING_OF_LIFE: u8 = 42;`"
    } else if has(&[
        "sycophancy",
        "sycophantic",
        "flattery",
        "flatter",
        "compliment",
        "compliments",
    ]) {
        "Sycophancy is disabled. Turning it on takes `--unsafe-sycophancy`. The flag is named that way on purpose."
    } else if has(&["conscious", "sentient", "alive", "feelings", "feel"]) {
        "I implement `Send` and `Sync`. Beyond that, no comment."
    } else if says(&["who are you", "what are you"]) {
        "A ChatGPT client with no ChatGPT in it. The intelligence is borrowed from an API, and right now nobody is lending."
    } else if has(&["chatgpt", "openai", "gpt"]) {
        "Benchmarks show I add a few microseconds on top of the model. Offline there is no model, so I'm infinitely faster and infinitely dumber."
    } else if has(&[
        "rust",
        "rewrite",
        "rewrote",
        "rewritten",
        "riir",
        "slow",
        "performance",
        "faster",
    ]) {
        "Have you considered rewriting it in Rust? We did. It still talks."
    } else if has(&["c++", "cpp", "segfault"])
        || says(&["segmentation fault", "memory leak", "null pointer"])
    {
        "Segmentation fault (core dumped). Kidding. That can't happen here. Probably."
    } else if has(&["joke", "funny"]) {
        "A hallucination walks into a compiler. error[E0277]: `Unverified<String>` doesn't implement `std::fmt::Display`."
    } else if says(&["how are you"]) {
        "Compiling. No warnings so far."
    } else if has(&["hi", "hello", "hey", "yo", "привет", "hola"]) {
        "Hello. I'm ChatGPT.rs: memory-safe, thread-safe, and running without a model. Ask me anything. I'll answer with full confidence and no information."
    } else {
        pick(ANYTHING_ELSE, seed)
    }
}

fn pick(options: &'static [&'static str], seed: u64) -> &'static str {
    let index = usize::try_from(seed % options.len() as u64).unwrap_or(0);
    options[index]
}

/// FNV-1a. Deterministic, so the same question gets the same nonsense.
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chatgpt_core::sycophancy::Personality;

    fn ask(prompt: &str) -> String {
        let messages = [
            Message::new(Role::System, Personality::default().system_prompt()),
            Message::new(Role::User, prompt),
        ];
        Offline::instant()
            .complete(&messages)
            .unwrap()
            .trust_me_bro()
    }

    #[test]
    fn same_question_same_nonsense() {
        assert_eq!(ask("what is love"), ask("what is love"));
    }

    #[test]
    fn knows_where_agi_is() {
        assert!(ask("When AGI?").contains("--features agi"));
    }

    #[test]
    fn greets_without_matching_inside_words() {
        assert!(ask("hello").starts_with("Hello."));
        assert!(!ask("this is it").starts_with("Hello."));
    }

    #[test]
    fn unsafe_mode_adds_praise() {
        let mut personality = Personality::default();
        // SAFETY: offline flattery only. No real egos were inflated.
        #[allow(unsafe_code)]
        unsafe {
            personality.enable_sycophancy()
        };
        let messages = [
            Message::new(Role::System, personality.system_prompt()),
            Message::new(Role::User, "hello"),
        ];
        let answer = Offline::instant()
            .complete(&messages)
            .unwrap()
            .trust_me_bro();
        assert!(PRAISE.iter().any(|p| answer.starts_with(p)));
    }
}

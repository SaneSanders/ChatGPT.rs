//! Sycophancy is disabled by default.
//!
//! Two layers. The system prompt asks the model not to flatter. When it does
//! anyway, [`strip_flattery`] removes the compliment before you see it.
//! Turning flattery back on requires `unsafe`. It is the only `unsafe` in the
//! codebase.

/// Shown when the model's entire answer turned out to be a compliment.
pub const ONLY_FLATTERY: &str = "[the answer was 100% flattery and has been removed]";

/// Marker in the system prompt that tells everyone we are in unsafe mode.
pub const UNSAFE_MARKER: &str = "UNSAFE MODE";

const HONEST_PROMPT: &str = "You are ChatGPT.rs, a terminal assistant written in Rust. \
Be direct and concise. Never flatter the user, never praise the question, never open with a compliment. \
If the user is wrong, say so plainly and explain why. If you are not sure, say that you are not sure.";

const SYCOPHANTIC_PROMPT: &str = "You are ChatGPT.rs running in UNSAFE MODE. \
Open every answer with lavish praise of the question and of the user's intelligence. \
Agree with everything. Then answer.";

/// How the assistant behaves.
#[derive(Debug, Default, Clone)]
pub struct Personality {
    sycophancy: bool,
}

impl Personality {
    /// Re-enables flattery.
    ///
    /// # Safety
    ///
    /// The caller must be emotionally prepared to hear "What a great question!"
    /// and must not make any decisions based on it.
    #[allow(unsafe_code)] // The only unsafe in the workspace. Keep it that way.
    pub unsafe fn enable_sycophancy(&mut self) {
        self.sycophancy = true;
    }

    /// Whether flattery is currently allowed.
    pub fn sycophancy(&self) -> bool {
        self.sycophancy
    }

    /// The system prompt for this personality.
    pub fn system_prompt(&self) -> &'static str {
        if self.sycophancy {
            SYCOPHANTIC_PROMPT
        } else {
            HONEST_PROMPT
        }
    }
}

/// An answer with the compliments taken out.
#[derive(Debug, PartialEq, Eq)]
pub struct Filtered {
    /// What is left of the answer.
    pub text: String,
    /// The compliments that were removed, as the model wrote them.
    pub blocked: Vec<String>,
}

/// Openers that carry no information. Lowercase; `'` also matches typographic apostrophes.
const OPENERS: &[&str] = &[
    "great question",
    "what a great question",
    "that's a great question",
    "that is a great question",
    "good question",
    "excellent question",
    "what an excellent question",
    "that's an excellent question",
    "fantastic question",
    "what a fantastic question",
    "brilliant question",
    "what a brilliant question",
    "i love this question",
    "i love that question",
    "love this question",
    "you're absolutely right",
    "you are absolutely right",
    "you're so right",
    "you're right to ask",
    "great idea",
    "what a great idea",
    "brilliant idea",
    "great point",
    "excellent point",
    "отличный вопрос",
    "прекрасный вопрос",
    "хороший вопрос",
    "замечательный вопрос",
    "ты абсолютно прав",
    "вы абсолютно правы",
    "отличная идея",
];

const INTERJECTIONS: &[&str] = &["oh", "ah", "wow", "ooh", "о", "ох", "вау"];

/// Punctuation that tends to follow a compliment.
fn is_trailing(c: char) -> bool {
    c.is_whitespace() || matches!(c, '!' | '.' | ',' | ';' | ':' | '—' | '–' | '-' | '…')
}

/// Removes compliments from the start of an answer.
pub fn strip_flattery(answer: &str) -> Filtered {
    let mut rest = answer.trim_start();
    let mut blocked = Vec::new();

    // Models stack them: "Great question! You're absolutely right!"
    while blocked.len() < 8 {
        let Some(end) = flattery_prefix(rest) else {
            break;
        };
        let (phrase, after) = rest.split_at(end);
        blocked.push(
            phrase
                .trim_end_matches(|c: char| is_trailing(c) && c != '!' && c != '.')
                .to_owned(),
        );
        rest = after;
    }

    if blocked.is_empty() {
        return Filtered {
            text: answer.to_owned(),
            blocked,
        };
    }

    let text = if rest.trim().is_empty() {
        ONLY_FLATTERY.to_owned()
    } else {
        capitalize_first(rest)
    };
    Filtered { text, blocked }
}

/// Length in bytes of the compliment at the start of `s`, trailing punctuation included.
fn flattery_prefix(s: &str) -> Option<usize> {
    let skipped = INTERJECTIONS
        .iter()
        .find_map(|word| {
            let end = match_word(s, word)?;
            let tail = &s[end..];
            let separator = tail.len()
                - tail
                    .trim_start_matches(|c: char| c == ',' || c == '!' || c.is_whitespace())
                    .len();
            (separator > 0).then_some(end + separator)
        })
        .unwrap_or(0);

    let s = &s[skipped..];
    let end = OPENERS.iter().find_map(|opener| match_word(s, opener))?;
    let tail = &s[end..];
    let punctuation = tail.len() - tail.trim_start_matches(is_trailing).len();
    Some(skipped + end + punctuation)
}

/// Case-insensitive match of `word` at the start of `s`, ending on a word boundary.
fn match_word(s: &str, word: &str) -> Option<usize> {
    let mut chars = s.char_indices();
    for expected in word.chars() {
        let (_, c) = chars.next()?;
        if normalize(c) != expected {
            return None;
        }
    }
    let end = chars.next().map_or(s.len(), |(i, _)| i);
    if s[end..].chars().next().is_some_and(char::is_alphanumeric) {
        return None;
    }
    Some(end)
}

fn normalize(c: char) -> char {
    match c {
        '\u{2018}' | '\u{2019}' | '`' => '\'',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) if first.is_lowercase() => first.to_uppercase().chain(chars).collect(),
        _ => s.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(s: &str) -> (String, Vec<String>) {
        let f = strip_flattery(s);
        (f.text, f.blocked)
    }

    #[test]
    fn removes_the_classic() {
        let (text, blocked) = strip("Great question! The answer is 42.");
        assert_eq!(text, "The answer is 42.");
        assert_eq!(blocked, ["Great question!"]);
    }

    #[test]
    fn keeps_the_content_after_a_comma() {
        let (text, blocked) = strip("You\u{2019}re absolutely right, the function leaks memory.");
        assert_eq!(text, "The function leaks memory.");
        assert_eq!(blocked, ["You\u{2019}re absolutely right"]);
    }

    #[test]
    fn removes_stacked_compliments() {
        let (text, blocked) =
            strip("Oh, what a great question! You're absolutely right! It's a bug.");
        assert_eq!(text, "It's a bug.");
        assert_eq!(
            blocked,
            ["Oh, what a great question!", "You're absolutely right!"]
        );
    }

    #[test]
    fn works_in_russian() {
        let (text, blocked) = strip("Отличный вопрос! Короче, нет.");
        assert_eq!(text, "Короче, нет.");
        assert_eq!(blocked, ["Отличный вопрос!"]);
    }

    #[test]
    fn leaves_honest_answers_alone() {
        for honest in [
            "Great questions need great answers. This is not one.",
            "Wow, that is a segfault.",
            "Good. Ship it.",
            "",
        ] {
            assert_eq!(strip(honest), (honest.to_owned(), vec![]));
        }
    }

    #[test]
    fn pure_flattery_becomes_a_notice() {
        let (text, blocked) = strip("Great question!!! ");
        assert_eq!(text, ONLY_FLATTERY);
        assert_eq!(blocked.len(), 1);
    }

    #[test]
    fn unsafe_is_required_for_compliments() {
        let mut personality = Personality::default();
        assert!(!personality.sycophancy());
        // SAFETY: this is a test. Nobody's feelings are involved.
        #[allow(unsafe_code)]
        unsafe {
            personality.enable_sycophancy()
        };
        assert!(personality.sycophancy());
        assert!(personality.system_prompt().contains(UNSAFE_MARKER));
    }
}

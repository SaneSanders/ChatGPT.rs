//! `chatgpt-rs`: the command-line interface.
//!
//! ChatGPT, rewritten in Rust. Unfortunately, it still talks.

use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::process::ExitCode;

use chatgpt_core::chat::{human, rust_share};
use chatgpt_core::sycophancy::Personality;
use chatgpt_core::{Model, Session, Turn};
use chatgpt_providers::offline::Offline;
use chatgpt_providers::openai::{Keys, OpenAiCompatible};
use clap::Parser;

/// ChatGPT, rewritten in Rust. Unfortunately, it still talks.
#[derive(Parser)]
#[command(name = "chatgpt-rs", version, about, long_about = None)]
struct Args {
    /// Ask one question and exit.
    prompt: Option<String>,

    /// OpenAI-compatible API base URL.
    #[arg(
        long,
        env = "LLM_BASE_URL",
        default_value = "https://api.openai.com/v1"
    )]
    base_url: String,

    /// Model ID from your provider.
    #[arg(long, env = "LLM_MODEL")]
    model: Option<String>,

    /// Run without a model. Same confidence, no information.
    #[arg(long)]
    offline: bool,

    /// Re-enable flattery. Requires an unsafe block, which we wrote for you.
    #[arg(long)]
    unsafe_sycophancy: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let ui = Ui::new();

    let mut personality = Personality::default();
    if args.unsafe_sycophancy {
        // SAFETY: the user typed --unsafe-sycophancy with their own hands.
        #[allow(unsafe_code)]
        unsafe {
            personality.enable_sycophancy()
        };
    }

    let (model, mode) = match pick_model(&args) {
        Ok(picked) => picked,
        Err(error) => {
            ui.error(&error);
            return ExitCode::FAILURE;
        }
    };
    let mut session = Session::new(model, personality);

    if let Some(prompt) = &args.prompt {
        return match session.send(prompt) {
            Ok(turn) => {
                println!("{}", turn.text);
                eprintln!("{}", ui.dim(&timing(&turn)));
                ExitCode::SUCCESS
            }
            Err(error) => {
                ui.error(&error);
                ExitCode::FAILURE
            }
        };
    }

    ui.banner(&mode, args.unsafe_sycophancy);
    repl(&mut session, &ui);
    ExitCode::SUCCESS
}

fn pick_model(args: &Args) -> Result<(Box<dyn Model>, String), String> {
    if args.offline {
        return Ok((
            Box::new(Offline::new()),
            "offline · 0% intelligence, 100% Rust".into(),
        ));
    }
    let keys = Keys {
        llm: env_var("LLM_API_KEY"),
        openai: env_var("OPENAI_API_KEY"),
    };
    Ok(
        match OpenAiCompatible::connect(&args.base_url, args.model.clone(), keys)? {
            Some(provider) => {
                let mode = format!(
                    "live · {} · intelligence borrowed from the API",
                    provider.describe()
                );
                (Box::new(provider), mode)
            }
            None => (
                Box::new(Offline::new()),
                "offline (no API key found) · 0% intelligence, 100% Rust".into(),
            ),
        },
    )
}

fn env_var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn repl(session: &mut Session, ui: &Ui) {
    let mut lines = io::stdin().lock().lines();
    loop {
        print!("{} ", ui.bold("you ›"));
        let _ = io::stdout().flush();
        let Some(Ok(line)) = lines.next() else {
            println!();
            break;
        };

        match line.trim() {
            "" => {}
            "/exit" | "/quit" | "/q" => break,
            "/help" => ui.help(),
            "/clear" => {
                session.clear();
                println!(
                    "{}",
                    ui.dim("drop(context); // explicitly, not emotionally")
                );
            }
            "/stats" => ui.stats(session),
            command if command.starts_with('/') => {
                ui.error(&format!("unknown command {command}; try /help"))
            }
            prompt => {
                ui.thinking();
                let result = session.send(prompt);
                ui.done_thinking();
                match result {
                    Ok(turn) => ui.turn(&turn),
                    Err(error) => ui.error(&error),
                }
            }
        }
    }
}

fn timing(turn: &Turn) -> String {
    format!(
        "{} waiting for the model · {} of blazingly fast Rust",
        human(turn.model_time),
        human(turn.rust_time)
    )
}

struct Ui {
    color: bool,
}

impl Ui {
    fn new() -> Self {
        Self {
            color: io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none(),
        }
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }

    fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }

    fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }

    fn crab(&self, text: &str) -> String {
        self.paint("1;38;5;208", text)
    }

    fn error(&self, message: &str) {
        eprintln!("{} {message}", self.paint("1;31", "error:"));
    }

    fn banner(&self, mode: &str, unsafe_mode: bool) {
        println!(
            "{}",
            self.crab(&format!("ChatGPT.rs v{} 🦀", env!("CARGO_PKG_VERSION")))
        );
        println!("We rewrote ChatGPT in Rust. Unfortunately, it still talks.");
        println!("{}", self.dim(mode));
        if unsafe_mode {
            println!(
                "{}",
                self.paint(
                    "33",
                    "warning: sycophancy enabled via unsafe. Compliments are no longer memory-safe."
                )
            );
        }
        println!("{}\n", self.dim("/help for commands"));
    }

    fn help(&self) {
        println!("  /clear   drop the context (explicitly, not emotionally)");
        println!("  /stats   flattery blocked, time in Rust vs. time waiting for the model");
        println!("  /exit    leave");
    }

    fn thinking(&self) {
        if self.color {
            print!("{}", self.dim("thinking (in Rust)…"));
            let _ = io::stdout().flush();
        }
    }

    fn done_thinking(&self) {
        if self.color {
            print!("\r\x1b[2K");
        }
    }

    fn turn(&self, turn: &Turn) {
        println!("{} {}", self.crab("gpt.rs ›"), turn.text);
        let indent = " ".repeat("gpt.rs › ".chars().count());
        for phrase in &turn.blocked {
            let note = format!("blocked flattery: \"{phrase}\"");
            println!("{indent}{}", self.paint("33", &note));
        }
        println!("{indent}{}\n", self.dim(&timing(turn)));
    }

    fn stats(&self, session: &Session) {
        let stats = session.stats();
        println!("  turns              {}", stats.turns);
        println!("  context            {} messages", session.context_len());
        println!("  flattery blocked   {}", stats.flattery_blocked);
        println!("  waiting for model  {}", human(stats.model_time));
        println!(
            "  running Rust       {}  ({:.4}% of the time. The rest is not our fault.)",
            human(stats.rust_time),
            rust_share(stats)
        );
        println!("  AGI                {}", chatgpt_agi::STATUS);
    }
}

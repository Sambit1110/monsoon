//! Where a running program's output goes and its answers come from.

use std::collections::VecDeque;

/// What the VM's driver talks to: the terminal, or a script in tests.
pub trait Host {
    /// Show one line of output.
    fn show(&mut self, text: &str);
    /// Ask a question and give back what was typed, or `None` when input has ended.
    fn ask(&mut self, prompt: &str) -> Option<String>;
    /// Pause for this many seconds.
    fn sleep(&mut self, seconds: f64);
    /// A random number, 0 ≤ n < 1.
    fn random(&mut self) -> f64;
    /// The game's shapes, when this host runs a game. Text hosts have none.
    fn stage(&mut self) -> Option<&mut crate::engine::Engine> {
        None
    }
}

/// A host for tests and golden files: answers come from a list, everything is recorded.
#[derive(Debug, Default)]
pub struct ScriptedHost {
    /// Every line shown, and every question with its answer as `? {prompt} → {answer}`.
    pub transcript: Vec<String>,
    /// Every `sleep`, in seconds.
    pub slept: Vec<f64>,
    answers: VecDeque<String>,
}

impl ScriptedHost {
    pub fn new(answers: &[&str]) -> ScriptedHost {
        ScriptedHost {
            transcript: Vec::new(),
            slept: Vec::new(),
            answers: answers.iter().map(|a| a.to_string()).collect(),
        }
    }
}

impl Host for ScriptedHost {
    fn show(&mut self, text: &str) {
        self.transcript.push(text.to_string());
    }

    fn ask(&mut self, prompt: &str) -> Option<String> {
        let answer = self.answers.pop_front()?;
        self.transcript.push(format!("? {prompt} → {answer}"));
        Some(answer)
    }

    /// Records the seconds and returns at once, so tests stay fast.
    fn sleep(&mut self, seconds: f64) {
        self.slept.push(seconds);
    }

    /// Always 0: `random a to b` gives `a`, `random item of` gives the first item.
    fn random(&mut self) -> f64 {
        0.0
    }
}

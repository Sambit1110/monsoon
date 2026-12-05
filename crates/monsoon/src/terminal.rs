//! The real terminal: the one place a running program touches stdin, stdout and the clock.

use crate::host::Host;
use std::io::{self, BufRead, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SEED_MIX: u64 = 0x9E37_79B9_7F4A_7C15;

/// How long to sleep for this many seconds. Anything too big to fit waits as long as possible.
pub fn sleep_duration(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
}

/// Writes to stdout and flushes. A closed pipe ends the process quietly; other errors are ignored.
pub fn write_stdout(text: &str) {
    let mut out = io::stdout().lock();
    let result = out.write_all(text.as_bytes()).and_then(|_| out.flush());
    if let Err(e) = result
        && e.kind() == io::ErrorKind::BrokenPipe
    {
        std::process::exit(0);
    }
}

/// Writes to stderr; errors are ignored.
pub fn write_stderr(text: &str) {
    let mut err = io::stderr().lock();
    let _ = err.write_all(text.as_bytes());
    let _ = err.flush();
}

/// The host a program runs on in a terminal.
pub struct TerminalHost {
    state: u64,
}

impl TerminalHost {
    pub fn new() -> TerminalHost {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let state = nanos ^ SEED_MIX;
        TerminalHost {
            state: if state == 0 { SEED_MIX } else { state },
        }
    }
}

impl Default for TerminalHost {
    fn default() -> Self {
        TerminalHost::new()
    }
}

impl Host for TerminalHost {
    fn show(&mut self, text: &str) {
        write_stdout(&format!("{text}\n"));
    }

    fn ask(&mut self, prompt: &str) -> Option<String> {
        write_stdout(&format!("{prompt} "));
        let mut bytes = Vec::new();
        match io::stdin().lock().read_until(b'\n', &mut bytes) {
            Ok(0) | Err(_) => return None,
            Ok(_) => {}
        }
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn sleep(&mut self, seconds: f64) {
        std::thread::sleep(sleep_duration(seconds));
    }

    /// xorshift64*, 0 <= n < 1.
    fn random(&mut self) -> f64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        let r = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (r >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_duration_saturates() {
        assert_eq!(sleep_duration(0.5), Duration::from_millis(500));
        assert_eq!(sleep_duration(1e20), Duration::MAX);
        assert_eq!(sleep_duration(f64::MAX), Duration::MAX);
    }

    #[test]
    fn random_stays_in_range() {
        let mut host = TerminalHost::new();
        for _ in 0..1000 {
            let r = host.random();
            assert!((0.0..1.0).contains(&r));
        }
    }
}

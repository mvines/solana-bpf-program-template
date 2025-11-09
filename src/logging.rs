//! Adds simple structured logging utilities for Solana BPF programs.

use solana_program::msg;

/// Logs a structured message prefixing it with a program tag.
pub fn log_event(event: &str) {
    msg!(&format!("[Program Log] {}", event));
}

/// Logs the program version for debugging purposes.
pub fn log_version(version: &str) {
    msg!(&format!("[Version] {}", version));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_event_format() {
        // Just verifying string formatting, since msg! is a macro call
        let event = "Initialized";
        let formatted = format!("[Program Log] {}", event);
        assert_eq!(formatted, "[Program Log] Initialized");
    }
}

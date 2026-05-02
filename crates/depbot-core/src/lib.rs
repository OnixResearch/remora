#![no_std]

pub mod error;

pub const PROGRAM_NAME: &str = "depbot";

pub fn startup_message() -> &'static str {
    "starting depbot"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn startup_message_names_program() {
        assert!(startup_message().contains(PROGRAM_NAME));
    }
}

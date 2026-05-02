pub mod cargo;
pub mod shell;

pub use cargo::*;
pub use shell::*;

pub fn run() -> depbot_core::error::Result<String> {
    Ok(depbot_core::startup_message().to_owned())
}

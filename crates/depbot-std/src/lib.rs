pub mod cargo;
pub mod commands;
pub mod forge_contract;
pub mod shell;

#[cfg(test)]
mod test_support;

pub use cargo::*;
pub use commands::*;
pub use forge_contract::*;
pub use shell::*;

pub fn run() -> depbot_core::error::Result<String> {
    Ok(depbot_core::startup_message().to_owned())
}

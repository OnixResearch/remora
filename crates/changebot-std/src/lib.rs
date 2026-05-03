pub mod cargo;
pub mod commands;
pub mod forge_contract;
pub mod forgejo;
pub mod github;
pub mod hermes;
pub mod publication;
pub mod shell;

#[cfg(test)]
mod test_support;

pub use cargo::*;
pub use commands::*;
pub use forge_contract::*;
pub use forgejo::*;
pub use hermes::*;
pub use publication::*;
pub use shell::*;

pub fn run() -> changebot_core::error::Result<String> {
    Ok(changebot_core::startup_message().to_owned())
}

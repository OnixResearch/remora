pub mod aspen;
pub mod cargo;
pub mod commands;
pub mod external_analysis_artifacts;
pub mod extraction_scanner;
pub mod forge_contract;
pub mod forgejo;
pub mod github;
pub mod gitlab;
pub mod nix;
mod provider_http;
pub mod publication;
pub mod radar_correlation_artifacts;
pub mod reasoning;
pub mod shell;
pub mod tigerstyle_scanner;

#[cfg(test)]
mod test_support;

pub use aspen::*;
pub use cargo::*;
pub use commands::*;
pub use external_analysis_artifacts::*;
pub use extraction_scanner::*;
pub use forge_contract::*;
pub use forgejo::*;
pub use nix::*;
pub use publication::*;
pub use radar_correlation_artifacts::*;
pub use reasoning::*;
pub use shell::*;
pub use tigerstyle_scanner::*;

pub fn run() -> remora_core::error::Result<String> {
    Ok(remora_core::startup_message().to_owned())
}

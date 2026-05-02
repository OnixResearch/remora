use alloc::string::String;

use snafu::Snafu;

#[derive(Debug, PartialEq, Eq, Snafu)]
pub enum Error {
    #[snafu(display("invalid bound `{field}`: value must be greater than zero"))]
    InvalidBound { field: &'static str },

    #[snafu(display("bound exceeded for `{field}`: actual {actual} is greater than max {max}"))]
    BoundExceeded {
        field: &'static str,
        actual: u32,
        max: u32,
    },

    #[snafu(display("policy requires `{capability}` but selected forge does not support it"))]
    CapabilityMismatch { capability: &'static str },

    #[snafu(display("invalid policy `{field}`: {reason}"))]
    InvalidPolicy { field: &'static str, reason: String },
}

pub type Result<T, E = Error> = core::result::Result<T, E>;

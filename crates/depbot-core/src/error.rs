use snafu::Snafu;

#[derive(Debug, Snafu)]
pub enum Error {
    #[snafu(display("invalid input"))]
    InvalidInput,
}

pub type Result<T, E = Error> = core::result::Result<T, E>;

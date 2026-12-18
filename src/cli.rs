include!("cli/preamble.rs");
include!("cli/pipeline.rs");
include!("cli/operator_review.rs");

#[cfg(test)]
mod tests {
    include!("cli/tests_common.rs");
    include!("cli/tests_pipeline.rs");
    include!("cli/tests_review.rs");
}

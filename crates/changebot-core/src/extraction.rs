extern crate alloc;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionRadarBounds {
    pub max_candidates: u32,
    pub max_regions_per_candidate: u32,
    pub max_path_bytes: u32,
    pub max_text_bytes: u32,
    pub max_digest_bytes: u32,
    pub min_region_lines: u32,
    pub min_similarity_ppm: u32,
}

impl ExtractionRadarBounds {
    pub const fn conservative_default() -> Self {
        Self {
            max_candidates: 128,
            max_regions_per_candidate: 16,
            max_path_bytes: 256,
            max_text_bytes: 128,
            max_digest_bytes: 128,
            min_region_lines: 4,
            min_similarity_ppm: 700_000,
        }
    }

    pub fn validate(self) -> Result<()> {
        validate_positive("extraction.max_candidates", self.max_candidates)?;
        validate_positive(
            "extraction.max_regions_per_candidate",
            self.max_regions_per_candidate,
        )?;
        validate_positive("extraction.max_path_bytes", self.max_path_bytes)?;
        validate_positive("extraction.max_text_bytes", self.max_text_bytes)?;
        validate_positive("extraction.max_digest_bytes", self.max_digest_bytes)?;
        validate_positive("extraction.min_region_lines", self.min_region_lines)?;
        if self.min_similarity_ppm > 1_000_000 {
            return Err(Error::InvalidPolicy {
                field: "extraction.min_similarity_ppm",
                reason: String::from("similarity must be at most 1_000_000 ppm"),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExtractionClassification {
    SharedLibraryCandidate,
    TestFixture,
    PatternDocumentation,
    KeepSeparate,
    HumanReview,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ExtractionExclusionReason {
    Generated,
    Vendor,
    TestFixture,
    TooSmall,
    LowSimilarity,
    TooFewRegions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionRegion {
    pub repository_id: String,
    pub file_path: String,
    pub language: String,
    pub start_line: u32,
    pub end_line: u32,
    pub line_count: u32,
    pub token_count: u32,
    pub selected_text_digest: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionCandidate {
    pub cluster_id: String,
    pub regions: Vec<ExtractionRegion>,
    pub duplicated_lines: u32,
    pub duplicated_tokens: u32,
    pub similarity_ppm: u32,
    pub classification: ExtractionClassification,
    pub exclusion_reason: Option<ExtractionExclusionReason>,
    pub rank_score: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionRadarSummary {
    pub candidate_count: u32,
    pub excluded_count: u32,
    pub high_confidence_count: u32,
    pub repository_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractionRadarReport {
    pub candidates: Vec<ExtractionCandidate>,
    pub excluded_candidates: Vec<ExtractionCandidate>,
    pub summary: ExtractionRadarSummary,
}

pub fn build_extraction_radar_report(
    mut candidates: Vec<ExtractionCandidate>,
    bounds: ExtractionRadarBounds,
) -> Result<ExtractionRadarReport> {
    bounds.validate()?;
    validate_count(
        "extraction.candidates",
        candidates.len(),
        bounds.max_candidates,
    )?;
    validate_unique_cluster_ids(&candidates)?;

    let mut included_candidates = Vec::new();
    let mut excluded_candidates = Vec::new();
    let mut repositories = BTreeSet::new();

    for mut candidate in candidates.drain(..) {
        validate_candidate(&candidate, bounds)?;
        for region in &candidate.regions {
            repositories.insert(region.repository_id.clone());
        }

        candidate.exclusion_reason = exclusion_reason(&candidate, bounds);
        candidate.classification = classification_for(&candidate);
        candidate.rank_score = rank_score(&candidate);

        if candidate.exclusion_reason.is_some() {
            excluded_candidates.push(candidate);
        } else {
            included_candidates.push(candidate);
        }
    }

    sort_candidates(&mut included_candidates);
    sort_candidates(&mut excluded_candidates);

    let high_confidence_count = included_candidates
        .iter()
        .filter(|candidate| {
            candidate.classification == ExtractionClassification::SharedLibraryCandidate
        })
        .count();

    Ok(ExtractionRadarReport {
        summary: ExtractionRadarSummary {
            candidate_count: bounded_u32(included_candidates.len()),
            excluded_count: bounded_u32(excluded_candidates.len()),
            high_confidence_count: bounded_u32(high_confidence_count),
            repository_count: bounded_u32(repositories.len()),
        },
        candidates: included_candidates,
        excluded_candidates,
    })
}

fn validate_candidate(
    candidate: &ExtractionCandidate,
    bounds: ExtractionRadarBounds,
) -> Result<()> {
    validate_text(
        "extraction.cluster_id",
        &candidate.cluster_id,
        bounds.max_text_bytes,
    )?;
    validate_count(
        "extraction.regions",
        candidate.regions.len(),
        bounds.max_regions_per_candidate,
    )?;
    if candidate.similarity_ppm > 1_000_000 {
        return Err(Error::InvalidPolicy {
            field: "extraction.similarity_ppm",
            reason: String::from("similarity must be at most 1_000_000 ppm"),
        });
    }
    for region in &candidate.regions {
        validate_region(region, bounds)?;
    }
    Ok(())
}

fn validate_region(region: &ExtractionRegion, bounds: ExtractionRadarBounds) -> Result<()> {
    validate_text(
        "extraction.region.repository_id",
        &region.repository_id,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "extraction.region.file_path",
        &region.file_path,
        bounds.max_path_bytes,
    )?;
    validate_text(
        "extraction.region.language",
        &region.language,
        bounds.max_text_bytes,
    )?;
    validate_text(
        "extraction.region.selected_text_digest",
        &region.selected_text_digest,
        bounds.max_digest_bytes,
    )?;
    if region.start_line == 0 {
        return Err(Error::InvalidPolicy {
            field: "extraction.region.start_line",
            reason: String::from("line ranges are one-based"),
        });
    }
    if region.end_line < region.start_line {
        return Err(Error::InvalidPolicy {
            field: "extraction.region.end_line",
            reason: String::from("end line must not precede start line"),
        });
    }
    Ok(())
}

fn validate_unique_cluster_ids(candidates: &[ExtractionCandidate]) -> Result<()> {
    let mut ids = BTreeSet::new();
    for candidate in candidates {
        if !ids.insert(candidate.cluster_id.clone()) {
            return Err(Error::InvalidPolicy {
                field: "extraction.cluster_id",
                reason: String::from("cluster ids must be unique"),
            });
        }
    }
    Ok(())
}

fn exclusion_reason(
    candidate: &ExtractionCandidate,
    bounds: ExtractionRadarBounds,
) -> Option<ExtractionExclusionReason> {
    if candidate.regions.len() < 2 {
        return Some(ExtractionExclusionReason::TooFewRegions);
    }
    if candidate.similarity_ppm < bounds.min_similarity_ppm {
        return Some(ExtractionExclusionReason::LowSimilarity);
    }
    if candidate.duplicated_lines < bounds.min_region_lines {
        return Some(ExtractionExclusionReason::TooSmall);
    }
    if any_region_path_matches(candidate, is_generated_path) {
        return Some(ExtractionExclusionReason::Generated);
    }
    if any_region_path_matches(candidate, is_vendor_path) {
        return Some(ExtractionExclusionReason::Vendor);
    }
    if all_region_path_matches(candidate, is_test_path) {
        return Some(ExtractionExclusionReason::TestFixture);
    }
    None
}

fn classification_for(candidate: &ExtractionCandidate) -> ExtractionClassification {
    if candidate.exclusion_reason == Some(ExtractionExclusionReason::TestFixture) {
        return ExtractionClassification::TestFixture;
    }
    if candidate.exclusion_reason.is_some() {
        return ExtractionClassification::KeepSeparate;
    }
    if any_region_path_matches(candidate, is_doc_path) {
        return ExtractionClassification::PatternDocumentation;
    }
    if candidate.similarity_ppm >= 900_000 && candidate.regions.len() >= 2 {
        return ExtractionClassification::SharedLibraryCandidate;
    }
    ExtractionClassification::HumanReview
}

fn rank_score(candidate: &ExtractionCandidate) -> u32 {
    let repo_spread = unique_repository_count(&candidate.regions).saturating_mul(100);
    let line_score = candidate.duplicated_lines.saturating_mul(4);
    let token_score = candidate.duplicated_tokens / 10;
    let similarity_score = candidate.similarity_ppm / 10_000;
    repo_spread
        .saturating_add(line_score)
        .saturating_add(token_score)
        .saturating_add(similarity_score)
}

fn unique_repository_count(regions: &[ExtractionRegion]) -> u32 {
    let mut repositories = BTreeSet::new();
    for region in regions {
        repositories.insert(region.repository_id.clone());
    }
    bounded_u32(repositories.len())
}

fn sort_candidates(candidates: &mut [ExtractionCandidate]) {
    candidates.sort_by(|left, right| {
        right
            .rank_score
            .cmp(&left.rank_score)
            .then_with(|| left.cluster_id.cmp(&right.cluster_id))
    });
}

fn any_region_path_matches(candidate: &ExtractionCandidate, predicate: fn(&str) -> bool) -> bool {
    candidate
        .regions
        .iter()
        .any(|region| predicate(region.file_path.as_str()))
}

fn all_region_path_matches(candidate: &ExtractionCandidate, predicate: fn(&str) -> bool) -> bool {
    candidate
        .regions
        .iter()
        .all(|region| predicate(region.file_path.as_str()))
}

fn is_generated_path(path: &str) -> bool {
    path.contains("/generated/")
        || path.contains("/gen/")
        || path.ends_with(".generated.rs")
        || path.ends_with(".pb.rs")
}

fn is_vendor_path(path: &str) -> bool {
    path.starts_with("vendor/") || path.contains("/vendor/") || path.contains("/third_party/")
}

fn is_test_path(path: &str) -> bool {
    path.starts_with("tests/")
        || path.contains("/tests/")
        || path.contains("/fixtures/")
        || path.ends_with("_test.rs")
}

fn is_doc_path(path: &str) -> bool {
    path.starts_with("docs/") || path.contains("/docs/") || path.ends_with(".md")
}

fn validate_positive(field: &'static str, value: u32) -> Result<()> {
    if value == 0 {
        return Err(Error::InvalidBound { field });
    }
    Ok(())
}

fn validate_count(field: &'static str, actual_len: usize, max: u32) -> Result<()> {
    if actual_len > max as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(actual_len),
            max,
        });
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str, max_bytes: u32) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("must be non-empty without surrounding whitespace"),
        });
    }
    if value.len() > max_bytes as usize {
        return Err(Error::BoundExceeded {
            field,
            actual: bounded_u32(value.len()),
            max: max_bytes,
        });
    }
    Ok(())
}

fn bounded_u32(value: usize) -> u32 {
    if value > u32::MAX as usize {
        return u32::MAX;
    }
    value as u32
}

#[cfg(test)]
mod tests {
    use alloc::string::String;
    use alloc::vec;

    use super::*;

    #[test]
    fn ranks_shared_library_candidates_before_lower_value_clusters() {
        let report = build_extraction_radar_report(
            vec![
                candidate("low", 12, 120, 910_000),
                candidate("high", 40, 500, 950_000),
            ],
            ExtractionRadarBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        let first = report.candidates.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert_eq!(first.cluster_id, "high");
            assert_eq!(
                first.classification,
                ExtractionClassification::SharedLibraryCandidate
            );
            assert!(first.rank_score > 0);
        }
        assert_eq!(report.summary.candidate_count, 2);
        assert_eq!(report.summary.excluded_count, 0);
        assert_eq!(report.summary.high_confidence_count, 2);
        assert_eq!(report.summary.repository_count, 2);
    }

    #[test]
    fn excludes_generated_vendor_and_test_fixture_clusters() {
        let generated = candidate_with_path("generated", "src/generated/schema.rs");
        let vendor = candidate_with_path("vendor", "vendor/lib/src/lib.rs");
        let tests = ExtractionCandidate {
            cluster_id: String::from("tests"),
            regions: vec![
                region("repo-a", "tests/fixtures/a.rs"),
                region("repo-b", "tests/fixtures/b.rs"),
            ],
            ..candidate("base", 20, 200, 950_000)
        };

        let report = build_extraction_radar_report(
            vec![generated, vendor, tests],
            ExtractionRadarBounds::conservative_default(),
        );
        assert!(report.is_ok());
        let Ok(report) = report else {
            return;
        };

        assert_eq!(report.summary.candidate_count, 0);
        assert_eq!(report.summary.excluded_count, 3);
        assert!(report.excluded_candidates.iter().any(|candidate| {
            candidate.exclusion_reason == Some(ExtractionExclusionReason::Generated)
        }));
        assert!(report.excluded_candidates.iter().any(|candidate| {
            candidate.exclusion_reason == Some(ExtractionExclusionReason::Vendor)
        }));
        assert!(report.excluded_candidates.iter().any(|candidate| {
            candidate.exclusion_reason == Some(ExtractionExclusionReason::TestFixture)
        }));
    }

    #[test]
    fn duplicate_cluster_ids_fail_closed() {
        let result = build_extraction_radar_report(
            vec![
                candidate("same", 20, 200, 950_000),
                candidate("same", 24, 240, 960_000),
            ],
            ExtractionRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "extraction.cluster_id",
                ..
            })
        ));
    }

    #[test]
    fn malformed_region_line_range_fails_closed() {
        let invalid = ExtractionCandidate {
            regions: vec![ExtractionRegion {
                start_line: 20,
                end_line: 10,
                ..region("repo-a", "src/lib.rs")
            }],
            ..candidate("invalid", 20, 200, 950_000)
        };

        let result = build_extraction_radar_report(
            vec![invalid],
            ExtractionRadarBounds::conservative_default(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "extraction.region.end_line",
                ..
            })
        ));
    }

    #[test]
    fn candidate_count_bound_is_enforced() {
        let bounds = ExtractionRadarBounds {
            max_candidates: 1,
            ..ExtractionRadarBounds::conservative_default()
        };

        let result = build_extraction_radar_report(
            vec![
                candidate("one", 20, 200, 950_000),
                candidate("two", 20, 200, 950_000),
            ],
            bounds,
        );

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "extraction.candidates",
                actual: 2,
                max: 1,
            })
        ));
    }

    fn candidate(
        cluster_id: &str,
        duplicated_lines: u32,
        duplicated_tokens: u32,
        similarity_ppm: u32,
    ) -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: String::from(cluster_id),
            regions: vec![
                region("repo-a", "src/lib.rs"),
                region("repo-b", "src/lib.rs"),
            ],
            duplicated_lines,
            duplicated_tokens,
            similarity_ppm,
            classification: ExtractionClassification::Unknown,
            exclusion_reason: None,
            rank_score: 0,
        }
    }

    fn candidate_with_path(cluster_id: &str, path: &str) -> ExtractionCandidate {
        ExtractionCandidate {
            cluster_id: String::from(cluster_id),
            regions: vec![region("repo-a", path), region("repo-b", path)],
            ..candidate("base", 20, 200, 950_000)
        }
    }

    fn region(repository_id: &str, file_path: &str) -> ExtractionRegion {
        ExtractionRegion {
            repository_id: String::from(repository_id),
            file_path: String::from(file_path),
            language: String::from("rust"),
            start_line: 10,
            end_line: 20,
            line_count: 11,
            token_count: 100,
            selected_text_digest: String::from("sha256:abc123"),
        }
    }
}

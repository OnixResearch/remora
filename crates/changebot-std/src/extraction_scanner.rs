use std::fs;
use std::path::Path;

use changebot_core::{
    Error, ExtractionCandidate, ExtractionClassification, ExtractionRadarBounds,
    ExtractionRadarReport, ExtractionRegion, Result, build_extraction_radar_report,
};
use serde::Deserialize;

pub const NORMALIZED_EXTRACTION_SCANNER_SCHEMA: &str = "changebot.extraction-scanner.v1";
const MAX_SCANNER_OUTPUT_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractionScannerReport {
    pub backend: String,
    pub report: ExtractionRadarReport,
}

pub fn read_extraction_scanner_report(
    path: &Path,
    bounds: ExtractionRadarBounds,
) -> Result<ExtractionScannerReport> {
    validate_existing_scanner_output(path)?;
    let json = fs::read_to_string(path).map_err(|error| Error::InvalidPolicy {
        field: "extraction.scanner.output",
        reason: format!("unable to read scanner output: {error}"),
    })?;
    parse_extraction_scanner_report(&json, bounds)
}

pub fn parse_extraction_scanner_report(
    json: &str,
    bounds: ExtractionRadarBounds,
) -> Result<ExtractionScannerReport> {
    validate_scanner_json_size(json)?;
    let envelope: ScannerEnvelope =
        serde_json::from_str(json).map_err(|error| Error::InvalidPolicy {
            field: "extraction.scanner.output",
            reason: format!("malformed scanner JSON: {error}"),
        })?;

    match envelope.detect_format()? {
        ScannerFormat::Normalized => parse_normalized_report(json, bounds),
        ScannerFormat::Jscpd => parse_jscpd_report(json, bounds),
    }
}

fn parse_normalized_report(
    json: &str,
    bounds: ExtractionRadarBounds,
) -> Result<ExtractionScannerReport> {
    let input: NormalizedScannerOutput =
        serde_json::from_str(json).map_err(|error| Error::InvalidPolicy {
            field: "extraction.scanner.normalized",
            reason: format!("malformed normalized scanner output: {error}"),
        })?;
    input.validate_schema()?;
    let backend = input.backend.clone();
    let mut candidates = Vec::with_capacity(input.clusters.len());
    for cluster in input.clusters {
        candidates.push(cluster.into_candidate()?);
    }
    let report = build_extraction_radar_report(candidates, bounds)?;
    Ok(ExtractionScannerReport { backend, report })
}

fn parse_jscpd_report(
    json: &str,
    bounds: ExtractionRadarBounds,
) -> Result<ExtractionScannerReport> {
    let input: JscpdOutput = serde_json::from_str(json).map_err(|error| Error::InvalidPolicy {
        field: "extraction.scanner.jscpd",
        reason: format!("malformed jscpd scanner output: {error}"),
    })?;
    let mut candidates = Vec::with_capacity(input.duplicates.len());
    for duplicate in input.duplicates {
        candidates.push(duplicate.into_candidate()?);
    }
    let report = build_extraction_radar_report(candidates, bounds)?;
    Ok(ExtractionScannerReport {
        backend: String::from("jscpd"),
        report,
    })
}

fn validate_existing_scanner_output(path: &Path) -> Result<()> {
    if path.as_os_str().is_empty() {
        return Err(scanner_backend_unavailable("scanner output path is empty"));
    }
    let metadata = fs::metadata(path).map_err(|error| Error::InvalidPolicy {
        field: "extraction.scanner.backend",
        reason: format!("scanner output unavailable: {error}"),
    })?;
    if !metadata.is_file() {
        return Err(scanner_backend_unavailable("scanner output is not a file"));
    }
    if metadata.len() > MAX_SCANNER_OUTPUT_BYTES as u64 {
        return Err(Error::BoundExceeded {
            field: "extraction.scanner.output_bytes",
            actual: u32::MAX,
            max: MAX_SCANNER_OUTPUT_BYTES as u32,
        });
    }
    Ok(())
}

fn validate_scanner_json_size(json: &str) -> Result<()> {
    if json.trim().is_empty() {
        return Err(scanner_malformed_output("scanner output is empty"));
    }
    if json.len() > MAX_SCANNER_OUTPUT_BYTES {
        return Err(Error::BoundExceeded {
            field: "extraction.scanner.output_bytes",
            actual: u32::MAX,
            max: MAX_SCANNER_OUTPUT_BYTES as u32,
        });
    }
    Ok(())
}

fn scanner_backend_unavailable(reason: &str) -> Error {
    Error::InvalidPolicy {
        field: "extraction.scanner.backend",
        reason: String::from(reason),
    }
}

fn scanner_malformed_output(reason: &str) -> Error {
    Error::InvalidPolicy {
        field: "extraction.scanner.output",
        reason: String::from(reason),
    }
}

#[derive(Debug, Deserialize)]
struct ScannerEnvelope {
    schema_version: Option<String>,
    duplicates: Option<Vec<serde_json::Value>>,
}

impl ScannerEnvelope {
    fn detect_format(&self) -> Result<ScannerFormat> {
        if self.schema_version.as_deref() == Some(NORMALIZED_EXTRACTION_SCANNER_SCHEMA) {
            return Ok(ScannerFormat::Normalized);
        }
        if self.duplicates.is_some() {
            return Ok(ScannerFormat::Jscpd);
        }
        Err(scanner_malformed_output(
            "unsupported scanner output format; expected normalized or jscpd JSON",
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ScannerFormat {
    Normalized,
    Jscpd,
}

#[derive(Debug, Deserialize)]
struct NormalizedScannerOutput {
    schema_version: String,
    backend: String,
    clusters: Vec<NormalizedCluster>,
}

impl NormalizedScannerOutput {
    fn validate_schema(&self) -> Result<()> {
        if self.schema_version != NORMALIZED_EXTRACTION_SCANNER_SCHEMA {
            return Err(scanner_malformed_output(
                "unsupported normalized schema version",
            ));
        }
        validate_non_empty_text("extraction.scanner.backend", &self.backend)?;
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct NormalizedCluster {
    cluster_id: String,
    duplicated_lines: u32,
    duplicated_tokens: u32,
    similarity_ppm: u32,
    regions: Vec<NormalizedRegion>,
}

impl NormalizedCluster {
    fn into_candidate(self) -> Result<ExtractionCandidate> {
        validate_non_empty_text("extraction.cluster_id", &self.cluster_id)?;
        let mut regions = Vec::with_capacity(self.regions.len());
        for region in self.regions {
            regions.push(region.into_region()?);
        }
        Ok(ExtractionCandidate {
            cluster_id: self.cluster_id,
            regions,
            duplicated_lines: self.duplicated_lines,
            duplicated_tokens: self.duplicated_tokens,
            similarity_ppm: self.similarity_ppm,
            classification: ExtractionClassification::Unknown,
            exclusion_reason: None,
            rank_score: 0,
        })
    }
}

#[derive(Debug, Deserialize)]
struct NormalizedRegion {
    repository_id: String,
    file_path: String,
    language: String,
    start_line: u32,
    end_line: u32,
    line_count: u32,
    token_count: u32,
    selected_text_digest: String,
}

impl NormalizedRegion {
    fn into_region(self) -> Result<ExtractionRegion> {
        validate_non_empty_text("extraction.region.repository_id", &self.repository_id)?;
        validate_non_empty_text("extraction.region.file_path", &self.file_path)?;
        validate_non_empty_text("extraction.region.language", &self.language)?;
        validate_non_empty_text(
            "extraction.region.selected_text_digest",
            &self.selected_text_digest,
        )?;
        Ok(ExtractionRegion {
            repository_id: self.repository_id,
            file_path: self.file_path,
            language: self.language,
            start_line: self.start_line,
            end_line: self.end_line,
            line_count: self.line_count,
            token_count: self.token_count,
            selected_text_digest: self.selected_text_digest,
        })
    }
}

#[derive(Debug, Deserialize)]
struct JscpdOutput {
    duplicates: Vec<JscpdDuplicate>,
}

#[derive(Debug, Deserialize)]
struct JscpdDuplicate {
    format: Option<String>,
    lines: u32,
    tokens: u32,
    #[serde(default)]
    similarity_ppm: Option<u32>,
    first_file: JscpdFileSpan,
    second_file: JscpdFileSpan,
}

impl JscpdDuplicate {
    fn into_candidate(self) -> Result<ExtractionCandidate> {
        let language = self.format.unwrap_or_else(|| String::from("unknown"));
        let cluster_id = format!(
            "jscpd:{}:{}:{}:{}",
            self.first_file.name,
            self.first_file.start,
            self.second_file.name,
            self.second_file.start
        );
        let similarity_ppm = self.similarity_ppm.unwrap_or(900_000);
        let first_region = self.first_file.into_region(
            "repo-a",
            &language,
            self.lines,
            self.tokens,
            "first",
            &cluster_id,
        )?;
        let second_region = self.second_file.into_region(
            "repo-b",
            &language,
            self.lines,
            self.tokens,
            "second",
            &cluster_id,
        )?;
        Ok(ExtractionCandidate {
            cluster_id,
            regions: vec![first_region, second_region],
            duplicated_lines: self.lines,
            duplicated_tokens: self.tokens,
            similarity_ppm,
            classification: ExtractionClassification::Unknown,
            exclusion_reason: None,
            rank_score: 0,
        })
    }
}

#[derive(Debug, Deserialize)]
struct JscpdFileSpan {
    name: String,
    start: u32,
    end: u32,
}

impl JscpdFileSpan {
    fn into_region(
        self,
        repository_id: &str,
        language: &str,
        line_count: u32,
        token_count: u32,
        ordinal: &str,
        cluster_id: &str,
    ) -> Result<ExtractionRegion> {
        validate_non_empty_text("extraction.jscpd.file", &self.name)?;
        Ok(ExtractionRegion {
            repository_id: String::from(repository_id),
            file_path: self.name,
            language: String::from(language),
            start_line: self.start,
            end_line: self.end,
            line_count,
            token_count,
            selected_text_digest: format!("scanner:{cluster_id}:{ordinal}"),
        })
    }
}

fn validate_non_empty_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return Err(Error::InvalidPolicy {
            field,
            reason: String::from("must be non-empty without surrounding whitespace"),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use changebot_core::ExtractionExclusionReason;

    use super::*;

    #[test]
    fn parses_normalized_fixture_output_into_ranked_report() {
        let result = parse_extraction_scanner_report(normalized_fixture_json(), bounds());
        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };

        assert_eq!(result.backend, "fixture-clone-scanner");
        assert_eq!(result.report.summary.candidate_count, 1);
        assert_eq!(result.report.summary.excluded_count, 1);
        let first = result.report.candidates.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert_eq!(first.cluster_id, "shared-helper");
            assert!(first.rank_score > 0);
            assert_eq!(
                first.classification,
                ExtractionClassification::SharedLibraryCandidate
            );
        }
    }

    #[test]
    fn parses_jscpd_output_with_default_similarity() {
        let result = parse_extraction_scanner_report(jscpd_fixture_json(), bounds());
        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };

        assert_eq!(result.backend, "jscpd");
        assert_eq!(result.report.summary.candidate_count, 1);
        let first = result.report.candidates.first();
        assert!(first.is_some());
        if let Some(first) = first {
            assert_eq!(first.similarity_ppm, 900_000);
            assert_eq!(first.regions.len(), 2);
        }
    }

    #[test]
    fn unsupported_scanner_output_fails_closed() {
        let result = parse_extraction_scanner_report(r#"{"items":[]}"#, bounds());

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "extraction.scanner.output",
                ..
            })
        ));
    }

    #[test]
    fn malformed_normalized_region_fails_closed() {
        let result = parse_extraction_scanner_report(
            r#"{
              "schema_version":"changebot.extraction-scanner.v1",
              "backend":"fixture",
              "clusters":[{
                "cluster_id":"bad",
                "duplicated_lines":20,
                "duplicated_tokens":200,
                "similarity_ppm":950000,
                "regions":[{
                  "repository_id":"repo-a",
                  "file_path":" src/lib.rs",
                  "language":"rust",
                  "start_line":1,
                  "end_line":20,
                  "line_count":20,
                  "token_count":200,
                  "selected_text_digest":"sha256:bad"
                }]
              }]
            }"#,
            bounds(),
        );

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "extraction.region.file_path",
                ..
            })
        ));
    }

    #[test]
    fn generated_clusters_are_preserved_as_excluded_evidence() {
        let result = parse_extraction_scanner_report(normalized_fixture_json(), bounds());
        assert!(result.is_ok());
        let Ok(result) = result else {
            return;
        };

        assert!(result.report.excluded_candidates.iter().any(|candidate| {
            candidate.exclusion_reason == Some(ExtractionExclusionReason::Generated)
        }));
    }

    #[test]
    fn over_limit_scanner_output_fails_closed() {
        let oversized_json = format!(
            "{{\"schema_version\":\"{}\",\"backend\":\"{}\",\"clusters\":[]}}",
            NORMALIZED_EXTRACTION_SCANNER_SCHEMA,
            "a".repeat(MAX_SCANNER_OUTPUT_BYTES)
        );

        let result = parse_extraction_scanner_report(&oversized_json, bounds());

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "extraction.scanner.output_bytes",
                ..
            })
        ));
    }

    #[test]
    fn read_adapter_does_not_mutate_source_fixture()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!(
            "changebot-extraction-scanner-{}",
            std::process::id()
        ));
        let source_path = root.join("repo-a/src/lib.rs");
        let scanner_path = root.join("scanner.json");
        fs::create_dir_all(root.join("repo-a/src"))?;
        fs::write(&source_path, "pub fn shared() -> u32 { 42 }\n")?;
        fs::write(&scanner_path, normalized_fixture_json())?;
        let before = fs::read_to_string(&source_path)?;

        let result = read_extraction_scanner_report(&scanner_path, bounds());
        let after = fs::read_to_string(&source_path)?;
        fs::remove_dir_all(&root)?;

        assert!(result.is_ok());
        assert_eq!(before, after);
        Ok(())
    }

    fn bounds() -> ExtractionRadarBounds {
        ExtractionRadarBounds::conservative_default()
    }

    fn normalized_fixture_json() -> &'static str {
        r#"{
          "schema_version":"changebot.extraction-scanner.v1",
          "backend":"fixture-clone-scanner",
          "clusters":[
            {
              "cluster_id":"shared-helper",
              "duplicated_lines":30,
              "duplicated_tokens":300,
              "similarity_ppm":960000,
              "regions":[
                {
                  "repository_id":"repo-a",
                  "file_path":"crates/a/src/lib.rs",
                  "language":"rust",
                  "start_line":10,
                  "end_line":39,
                  "line_count":30,
                  "token_count":300,
                  "selected_text_digest":"sha256:aaa"
                },
                {
                  "repository_id":"repo-b",
                  "file_path":"crates/b/src/lib.rs",
                  "language":"rust",
                  "start_line":20,
                  "end_line":49,
                  "line_count":30,
                  "token_count":300,
                  "selected_text_digest":"sha256:bbb"
                }
              ]
            },
            {
              "cluster_id":"generated-helper",
              "duplicated_lines":20,
              "duplicated_tokens":200,
              "similarity_ppm":950000,
              "regions":[
                {
                  "repository_id":"repo-a",
                  "file_path":"crates/a/src/generated/schema.rs",
                  "language":"rust",
                  "start_line":1,
                  "end_line":20,
                  "line_count":20,
                  "token_count":200,
                  "selected_text_digest":"sha256:ccc"
                },
                {
                  "repository_id":"repo-b",
                  "file_path":"crates/b/src/generated/schema.rs",
                  "language":"rust",
                  "start_line":1,
                  "end_line":20,
                  "line_count":20,
                  "token_count":200,
                  "selected_text_digest":"sha256:ddd"
                }
              ]
            }
          ]
        }"#
    }

    fn jscpd_fixture_json() -> &'static str {
        r#"{
          "duplicates":[
            {
              "format":"rust",
              "lines":24,
              "tokens":240,
              "first_file":{"name":"repo-a/src/lib.rs","start":10,"end":33},
              "second_file":{"name":"repo-b/src/lib.rs","start":40,"end":63}
            }
          ]
        }"#
    }
}

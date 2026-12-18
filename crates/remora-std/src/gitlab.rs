use std::env;
use std::time::Duration;

use remora_core::{
    ChangeRequestDraft, ChangeRequestRef, CheckFailureObservation, CodeReviewInput,
    DiffObservation, Error, ForgeCapabilities, ForgeKind, PublicationMode, RepositoryRef, Result,
    ReviewCommentDraft, ReviewPatchDraft, ReviewPolicy, ReviewSummaryDraft, RunBounds,
    UpdateCandidate,
};
use serde::{Deserialize, Serialize};

use crate::provider_http;
use crate::shell::{
    ChangeRequestResult, ForgeClient, PatchSeriesResult, ReviewCommentPublicationChannel,
    ReviewCommentResult, ReviewSubmissionResult,
};

pub const DEFAULT_MAX_RESPONSE_BYTES: u32 = 16 * 1024;
const AUTHORIZATION_HEADER: &str = "authorization";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitlabAdapterConfig {
    pub api_base_url: String,
    pub owner: String,
    pub repository: String,
    pub base_branch: String,
    pub head_branch: String,
    pub token: GitlabTokenSource,
    pub capabilities: ForgeCapabilities,
    pub max_response_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitlabTokenSource {
    Env { name: String },
    Literal { value: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretToken {
    value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<HttpHeader>,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

pub trait HttpTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse>;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GitlabMergeRequestBody {
    title: String,
    description: String,
    source_branch: String,
    target_branch: String,
    remove_source_branch: bool,
    draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct GitlabNoteBody {
    body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct GitlabMergeRequestResponse {
    iid: serde_json::Value,
    web_url: String,
    #[serde(default)]
    draft: bool,
    title: String,
    source_branch: String,
    target_branch: String,
    #[serde(default)]
    sha: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct GitlabListMergeRequestItem {
    iid: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct GitlabNoteResponse {
    id: serde_json::Value,
    #[serde(default)]
    web_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct GitlabPipelineResponseItem {
    #[serde(default)]
    status: String,
    #[serde(default)]
    web_url: Option<String>,
    #[serde(default)]
    ref_: Option<String>,
}

pub struct GitlabForgeClient<T> {
    pub config: GitlabAdapterConfig,
    pub transport: T,
}

#[derive(Debug, Clone)]
pub struct UreqHttpTransport {
    timeout: Duration,
    max_response_bytes: u32,
}

impl Default for UreqHttpTransport {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
        }
    }
}

impl UreqHttpTransport {
    pub const fn new(timeout: Duration, max_response_bytes: u32) -> Self {
        Self {
            timeout,
            max_response_bytes,
        }
    }
}

impl<T> GitlabForgeClient<T> {
    pub const fn new(config: GitlabAdapterConfig, transport: T) -> Self {
        Self { config, transport }
    }
}

impl GitlabAdapterConfig {
    pub fn validate(&self) -> Result<()> {
        provider_http::validate_api_base_url("gitlab.api_base_url", &self.api_base_url)?;
        validate_namespace_segment("gitlab.owner", &self.owner)?;
        provider_http::validate_path_segment("gitlab.repository", &self.repository)?;
        provider_http::validate_text("gitlab.base_branch", &self.base_branch)?;
        provider_http::validate_text("gitlab.head_branch", &self.head_branch)?;
        self.token.validate()?;
        if self.max_response_bytes == 0 {
            return Err(Error::InvalidBound {
                field: "gitlab.max_response_bytes",
            });
        }
        validate_capabilities(self.capabilities)?;
        Ok(())
    }

    pub fn normalized_api_base_url(&self) -> String {
        self.api_base_url.trim_end_matches('/').to_owned()
    }

    pub fn encoded_project_path(&self) -> Result<String> {
        percent_encode_path_value(&format!("{}/{}", self.owner, self.repository))
    }
}

impl GitlabTokenSource {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Env { name } => provider_http::validate_text("gitlab.token.env", name),
            Self::Literal { value } => provider_http::validate_text("gitlab.token.literal", value),
        }
    }

    pub fn resolve(&self) -> Result<SecretToken> {
        match self {
            Self::Literal { value } => SecretToken::new(value.clone()),
            Self::Env { name } => {
                let value = env::var(name).map_err(|_| Error::InvalidPolicy {
                    field: "gitlab.token.env",
                    reason: "environment variable is not set".to_owned(),
                })?;
                SecretToken::new(value)
            }
        }
    }
}

impl SecretToken {
    fn new(value: String) -> Result<Self> {
        provider_http::validate_text("gitlab.token", &value)?;
        Ok(Self { value })
    }

    fn authorization_value(&self) -> String {
        format!("Bearer {}", self.value)
    }

    pub const fn redacted() -> &'static str {
        "<redacted>"
    }
}

pub fn build_create_change_request(
    config: &GitlabAdapterConfig,
    draft: &ChangeRequestDraft,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_publication_mode(config.capabilities, draft.mode)?;
    provider_http::validate_text("change_request.title", &draft.title)?;
    provider_http::validate_text("change_request.body", &draft.body)?;
    provider_http::validate_text("change_request.branch_name", &draft.branch_name)?;
    let body = GitlabMergeRequestBody {
        title: draft.title.clone(),
        description: draft.body.clone(),
        source_branch: draft.branch_name.clone(),
        target_branch: config.base_branch.clone(),
        remove_source_branch: false,
        draft: draft.mode == PublicationMode::DraftChangeRequest,
    };
    let url = provider_http::join_path(
        &config.normalized_api_base_url(),
        &[
            "projects",
            &config.encoded_project_path()?,
            "merge_requests",
        ],
    );
    json_request("POST", url, token, &body)
}

pub fn build_list_open_change_requests_request(
    config: &GitlabAdapterConfig,
    base_branch: &str,
    limit: u32,
    bounds: RunBounds,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    bounds.validate()?;
    provider_http::validate_text("gitlab.discovery_base_branch", base_branch)?;
    if limit == 0 || limit > bounds.max_queued_change_requests {
        return Err(Error::BoundExceeded {
            field: "gitlab.discovery_limit",
            actual: limit,
            max: bounds.max_queued_change_requests,
        });
    }
    let url = provider_http::url_with_query(
        &config.normalized_api_base_url(),
        &[
            "projects",
            &config.encoded_project_path()?,
            "merge_requests",
        ],
        &[
            ("state", "opened".to_owned()),
            ("target_branch", base_branch.to_owned()),
            ("per_page", limit.to_string()),
        ],
    )?;
    Ok(empty_request("GET", url, token))
}

pub fn build_get_change_request_request(
    config: &GitlabAdapterConfig,
    change_request_id: &str,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    provider_http::validate_path_segment("gitlab.change_request_id", change_request_id)?;
    let url = provider_http::join_path(
        &config.normalized_api_base_url(),
        &[
            "projects",
            &config.encoded_project_path()?,
            "merge_requests",
            change_request_id,
        ],
    );
    Ok(empty_request("GET", url, token))
}

pub fn build_review_comment_request(
    config: &GitlabAdapterConfig,
    comment: &ReviewCommentDraft,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_comment_capability(config.capabilities)?;
    provider_http::validate_path_segment(
        "review_comment.change_request_id",
        &comment.change_request_id,
    )?;
    provider_http::validate_text("review_comment.body", &comment.body)?;
    let body = GitlabNoteBody {
        body: comment.body.clone(),
    };
    let url = provider_http::join_path(
        &config.normalized_api_base_url(),
        &[
            "projects",
            &config.encoded_project_path()?,
            "merge_requests",
            &comment.change_request_id,
            "notes",
        ],
    );
    json_request("POST", url, token, &body)
}

pub fn build_get_pipelines_request(
    config: &GitlabAdapterConfig,
    sha: &str,
    token: &SecretToken,
    bounds: RunBounds,
) -> Result<HttpRequest> {
    config.validate()?;
    bounds.validate()?;
    provider_http::validate_text("gitlab.pipeline_sha", sha)?;
    let url = provider_http::url_with_query(
        &config.normalized_api_base_url(),
        &["projects", &config.encoded_project_path()?, "pipelines"],
        &[
            ("sha", sha.to_owned()),
            ("per_page", bounds.max_review_comments.to_string()),
        ],
    )?;
    Ok(empty_request("GET", url, token))
}

impl<T> GitlabForgeClient<T>
where
    T: HttpTransport,
{
    pub fn list_open_change_request_ids(
        &self,
        base_branch: &str,
        limit: u32,
        bounds: RunBounds,
    ) -> Result<Vec<String>> {
        let token = self.config.token.resolve()?;
        let request = build_list_open_change_requests_request(
            &self.config,
            base_branch,
            limit,
            bounds,
            &token,
        )?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        parse_open_change_request_ids_response(&response, limit)
    }

    pub fn fetch_code_review_input(
        &self,
        change_request_id: &str,
        bounds: RunBounds,
        policy: ReviewPolicy,
        observed_at_unix_ms: u64,
    ) -> Result<CodeReviewInput> {
        self.config.validate()?;
        bounds.validate()?;
        policy.validate_against_capabilities(self.config.capabilities)?;
        let token = self.config.token.resolve()?;
        let metadata_request =
            build_get_change_request_request(&self.config, change_request_id, &token)?;
        let metadata_response = send_bounded(&self.config, &self.transport, &metadata_request)?;
        let change_request = parse_change_request_response(&metadata_response)?;
        let head_sha = parse_optional_sha(&metadata_response)?;
        let ci_failures = if let Some(sha) = head_sha {
            let pipeline_request = build_get_pipelines_request(&self.config, &sha, &token, bounds)?;
            let pipeline_response = send_bounded(&self.config, &self.transport, &pipeline_request)?;
            parse_pipeline_failures_response(&pipeline_response, bounds)?
        } else {
            Vec::new()
        };
        Ok(CodeReviewInput {
            repository: RepositoryRef {
                forge: ForgeKind::GitLab,
                owner: self.config.owner.clone(),
                name: self.config.repository.clone(),
                default_branch: remora_core::BranchName {
                    value: self.config.base_branch.clone(),
                },
            },
            change_request,
            diff: DiffObservation {
                files: Vec::new(),
                total_hunks: 0,
                total_added_lines: 0,
                total_deleted_lines: 0,
                total_bytes: 0,
            },
            deterministic_findings: Vec::new(),
            ci_failures,
            policy,
            bounds,
            forge_capabilities: self.config.capabilities,
            observed_at_unix_ms,
        })
    }
}

impl<T> ForgeClient for GitlabForgeClient<T>
where
    T: HttpTransport,
{
    fn capabilities(&self, repository: &RepositoryRef) -> Result<ForgeCapabilities> {
        self.config.validate()?;
        validate_repository(&self.config, repository)?;
        Ok(self.config.capabilities)
    }

    fn open_change_request(
        &self,
        repository: &RepositoryRef,
        draft: &ChangeRequestDraft,
    ) -> Result<ChangeRequestResult> {
        validate_repository(&self.config, repository)?;
        let token = self.config.token.resolve()?;
        let request = build_create_change_request(&self.config, draft, &token)?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        parse_create_change_request_response(&response)
    }

    fn publish_patch_series(
        &self,
        _repository: &RepositoryRef,
        _branch_name: &str,
        _updates: &[UpdateCandidate],
    ) -> Result<PatchSeriesResult> {
        Err(Error::CapabilityMismatch {
            capability: "patch_series",
        })
    }

    fn post_review_comment(
        &self,
        repository: &RepositoryRef,
        comment: &ReviewCommentDraft,
    ) -> Result<ReviewCommentResult> {
        validate_repository(&self.config, repository)?;
        let token = self.config.token.resolve()?;
        let request = build_review_comment_request(&self.config, comment, &token)?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        parse_review_comment_response(&response)
    }

    fn submit_review(
        &self,
        repository: &RepositoryRef,
        summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        let comment = ReviewCommentDraft {
            change_request_id: summary.change_request_id.clone(),
            file_path: "merge-request".to_owned(),
            line_range: None,
            inline_anchor: None,
            body: summary.body.clone(),
            severity: remora_core::ReviewSeverity::Info,
        };
        let result = self.post_review_comment(repository, &comment)?;
        Ok(ReviewSubmissionResult {
            id: result.id,
            url: result.url,
            finding_count: summary.finding_count,
        })
    }

    fn publish_review_patch(
        &self,
        _repository: &RepositoryRef,
        _patch: &ReviewPatchDraft,
    ) -> Result<PatchSeriesResult> {
        Err(Error::CapabilityMismatch {
            capability: "review_patch",
        })
    }
}

impl HttpTransport for UreqHttpTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
        provider_http::validate_text("gitlab.http_method", &request.method)?;
        provider_http::validate_text("gitlab.http_url", &request.url)?;
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .http_status_as_error(false)
            .build()
            .new_agent();
        let method =
            ureq::http::Method::from_bytes(request.method.as_bytes()).map_err(|error| {
                Error::InvalidPolicy {
                    field: "gitlab.http_method",
                    reason: error.to_string(),
                }
            })?;
        let mut outbound = ureq::http::Request::builder()
            .method(method)
            .uri(request.url.as_str());
        for header in &request.headers {
            provider_http::validate_text("gitlab.http_header_name", &header.name)?;
            outbound = outbound.header(&header.name, &header.value);
        }
        let outbound =
            outbound
                .body(request.body.clone())
                .map_err(|error| Error::InvalidPolicy {
                    field: "gitlab.http_request",
                    reason: error.to_string(),
                })?;
        match ureq::RequestExt::with_agent(outbound, &agent).run() {
            Ok(mut response) => {
                let status = response.status().as_u16();
                let body = response
                    .body_mut()
                    .with_config()
                    .limit(u64::from(self.max_response_bytes).saturating_add(1))
                    .read_to_string()
                    .map_err(|error| Error::InvalidPolicy {
                        field: "gitlab.response.body",
                        reason: error.to_string(),
                    })?;
                if body.len() > self.max_response_bytes as usize {
                    return Err(Error::BoundExceeded {
                        field: "gitlab.response_bytes",
                        actual: bounded_u32(body.len()),
                        max: self.max_response_bytes,
                    });
                }
                Ok(HttpResponse { status, body })
            }
            Err(error) => Err(Error::InvalidPolicy {
                field: "gitlab.http",
                reason: error.to_string(),
            }),
        }
    }
}

fn json_request<T: Serialize>(
    method: &str,
    url: String,
    token: &SecretToken,
    body: &T,
) -> Result<HttpRequest> {
    Ok(HttpRequest {
        method: method.to_owned(),
        url,
        headers: auth_headers(token),
        body: serde_json::to_string(body).map_err(|error| Error::InvalidPolicy {
            field: "gitlab.request.body",
            reason: error.to_string(),
        })?,
    })
}

fn empty_request(method: &str, url: String, token: &SecretToken) -> HttpRequest {
    HttpRequest {
        method: method.to_owned(),
        url,
        headers: auth_headers(token),
        body: String::new(),
    }
}

fn auth_headers(token: &SecretToken) -> Vec<HttpHeader> {
    vec![
        HttpHeader {
            name: AUTHORIZATION_HEADER.to_owned(),
            value: token.authorization_value(),
        },
        HttpHeader {
            name: "content-type".to_owned(),
            value: "application/json".to_owned(),
        },
    ]
}

fn send_bounded<T: HttpTransport>(
    config: &GitlabAdapterConfig,
    transport: &T,
    request: &HttpRequest,
) -> Result<HttpResponse> {
    let response = transport.send(request)?;
    if response.body.len() > config.max_response_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "gitlab.response_bytes",
            actual: bounded_u32(response.body.len()),
            max: config.max_response_bytes,
        });
    }
    Ok(response)
}

fn parse_create_change_request_response(response: &HttpResponse) -> Result<ChangeRequestResult> {
    ensure_success(response, "gitlab.create_change_request.status")?;
    let parsed: GitlabMergeRequestResponse =
        parse_json(response, "gitlab.create_change_request.response")?;
    let id = value_to_id(&parsed.iid, "gitlab.create_change_request.iid")?;
    provider_http::validate_text("gitlab.create_change_request.web_url", &parsed.web_url)?;
    Ok(ChangeRequestResult {
        id,
        url: parsed.web_url,
        is_draft: parsed.draft,
    })
}

fn parse_change_request_response(response: &HttpResponse) -> Result<ChangeRequestRef> {
    ensure_success(response, "gitlab.change_request.status")?;
    let parsed: GitlabMergeRequestResponse =
        parse_json(response, "gitlab.change_request.response")?;
    Ok(ChangeRequestRef {
        id: value_to_id(&parsed.iid, "gitlab.change_request.iid")?,
        title: parsed.title,
        source_branch: parsed.source_branch,
        target_branch: parsed.target_branch,
    })
}

fn parse_optional_sha(response: &HttpResponse) -> Result<Option<String>> {
    ensure_success(response, "gitlab.change_request.status")?;
    let parsed: GitlabMergeRequestResponse =
        parse_json(response, "gitlab.change_request.response")?;
    Ok(parsed.sha)
}

fn parse_review_comment_response(response: &HttpResponse) -> Result<ReviewCommentResult> {
    ensure_success(response, "gitlab.review_comment.status")?;
    let parsed: GitlabNoteResponse = parse_json(response, "gitlab.review_comment.response")?;
    let id = value_to_id(&parsed.id, "gitlab.review_comment.id")?;
    let url = parsed.web_url.unwrap_or_default();
    Ok(ReviewCommentResult {
        id,
        url,
        channel: ReviewCommentPublicationChannel::IssueThread,
    })
}

fn parse_open_change_request_ids_response(
    response: &HttpResponse,
    limit: u32,
) -> Result<Vec<String>> {
    ensure_success(response, "gitlab.open_merge_requests.status")?;
    let parsed: Vec<GitlabListMergeRequestItem> =
        parse_json(response, "gitlab.open_merge_requests.response")?;
    if parsed.len() > limit as usize {
        return Err(Error::BoundExceeded {
            field: "gitlab.open_merge_requests",
            actual: bounded_u32(parsed.len()),
            max: limit,
        });
    }
    let mut ids = Vec::with_capacity(parsed.len());
    for item in parsed {
        ids.push(value_to_id(&item.iid, "gitlab.open_merge_request.iid")?);
    }
    Ok(ids)
}

fn parse_pipeline_failures_response(
    response: &HttpResponse,
    bounds: RunBounds,
) -> Result<Vec<CheckFailureObservation>> {
    ensure_success(response, "gitlab.pipelines.status")?;
    let parsed: Vec<GitlabPipelineResponseItem> =
        parse_json(response, "gitlab.pipelines.response")?;
    if parsed.len() > bounds.max_review_comments as usize {
        return Err(Error::BoundExceeded {
            field: "gitlab.pipelines",
            actual: bounded_u32(parsed.len()),
            max: bounds.max_review_comments,
        });
    }
    let mut failures = Vec::new();
    for item in parsed {
        if item.status == "failed" || item.status == "canceled" {
            let log_excerpt = item.web_url.unwrap_or_default();
            failures.push(CheckFailureObservation {
                check_name: item.ref_.unwrap_or_else(|| "gitlab-pipeline".to_owned()),
                exit_code: 1,
                log_bytes: bounded_u32(log_excerpt.len()),
                log_excerpt,
                repair_attempts: 0,
            });
        }
    }
    Ok(failures)
}

fn parse_json<T: for<'de> Deserialize<'de>>(
    response: &HttpResponse,
    field: &'static str,
) -> Result<T> {
    serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
        field,
        reason: error.to_string(),
    })
}

fn ensure_success(response: &HttpResponse, field: &'static str) -> Result<()> {
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field,
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    Ok(())
}

fn validate_repository(config: &GitlabAdapterConfig, repository: &RepositoryRef) -> Result<()> {
    if repository.forge != ForgeKind::GitLab {
        return Err(Error::InvalidPolicy {
            field: "repository.forge",
            reason: "GitLab adapter requires repository.forge=GitLab".to_owned(),
        });
    }
    if repository.owner != config.owner || repository.name != config.repository {
        return Err(Error::InvalidPolicy {
            field: "repository",
            reason: "repository must match GitLab adapter config".to_owned(),
        });
    }
    Ok(())
}

fn validate_capabilities(capabilities: ForgeCapabilities) -> Result<()> {
    if !capabilities.draft_change_requests || !capabilities.comments {
        return Err(Error::CapabilityMismatch {
            capability: "gitlab_merge_request_publication",
        });
    }
    if capabilities.patch_series {
        return Err(Error::InvalidPolicy {
            field: "gitlab.capabilities.patch_series",
            reason: "GitLab adapter is an HTTP API provider, not a patch-series provider"
                .to_owned(),
        });
    }
    Ok(())
}

fn validate_publication_mode(capabilities: ForgeCapabilities, mode: PublicationMode) -> Result<()> {
    match mode {
        PublicationMode::DraftChangeRequest if !capabilities.draft_change_requests => {
            Err(Error::CapabilityMismatch {
                capability: "draft_change_requests",
            })
        }
        PublicationMode::PatchSeries => Err(Error::CapabilityMismatch {
            capability: "patch_series",
        }),
        _ => Ok(()),
    }
}

fn validate_comment_capability(capabilities: ForgeCapabilities) -> Result<()> {
    if !capabilities.comments {
        return Err(Error::CapabilityMismatch {
            capability: "comments",
        });
    }
    Ok(())
}

fn validate_namespace_segment(field: &'static str, value: &str) -> Result<()> {
    provider_http::validate_text(field, value)?;
    if value.contains('?') || value.contains('#') {
        return Err(Error::InvalidPolicy {
            field,
            reason: "must not include query or fragment".to_owned(),
        });
    }
    Ok(())
}

fn percent_encode_path_value(value: &str) -> Result<String> {
    if value.is_empty() {
        return Err(Error::InvalidPolicy {
            field: "gitlab.project_path",
            reason: "value must not be empty".to_owned(),
        });
    }
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(hex_digit(byte >> 4));
            encoded.push(hex_digit(byte & 0x0f));
        }
    }
    Ok(encoded)
}

const fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        _ => (b'A' + (nibble - 10)) as char,
    }
}

fn value_to_id(value: &serde_json::Value, field: &'static str) -> Result<String> {
    match value {
        serde_json::Value::String(value) if !value.is_empty() => Ok(value.clone()),
        serde_json::Value::Number(value) => Ok(value.to_string()),
        _ => Err(Error::InvalidPolicy {
            field,
            reason: "id must be string or number".to_owned(),
        }),
    }
}

fn bounded_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use remora_core::{BranchName, ReviewSeverity};

    use super::*;

    #[derive(Default)]
    struct RecordingTransport {
        requests: RefCell<Vec<HttpRequest>>,
        responses: RefCell<Vec<HttpResponse>>,
    }

    impl RecordingTransport {
        fn with_response(response: HttpResponse) -> Self {
            Self {
                requests: RefCell::new(Vec::new()),
                responses: RefCell::new(vec![response]),
            }
        }
    }

    impl HttpTransport for RecordingTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
            self.requests.borrow_mut().push(request.clone());
            if self.responses.borrow().is_empty() {
                return Err(Error::InvalidPolicy {
                    field: "test.responses",
                    reason: "missing response".to_owned(),
                });
            }
            Ok(self.responses.borrow_mut().remove(0))
        }
    }

    #[test]
    fn merge_request_create_uses_gitlab_project_path() -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_create_change_request(&config, &draft(), &token)
            .map_err(|error| error.to_string())?;

        assert_eq!(request.method, "POST");
        assert!(
            request
                .url
                .contains("/projects/group%2Fproject/merge_requests")
        );
        assert!(request.body.contains("source_branch"));
        assert!(request.body.contains("target_branch"));
        Ok(())
    }

    #[test]
    fn discovery_is_token_free_until_execute_and_encodes_target_branch()
    -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_list_open_change_requests_request(
            &config,
            "release/1 & x=y",
            2,
            RunBounds::conservative_default(),
            &token,
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(request.method, "GET");
        assert!(request.url.contains("state=opened"));
        assert!(
            request
                .url
                .contains("target_branch=release%2F1%20%26%20x%3Dy")
        );
        Ok(())
    }

    #[test]
    fn client_lists_open_merge_requests() -> core::result::Result<(), String> {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 200,
            body: "[{\"iid\":7},{\"iid\":8}]".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);

        let ids = client
            .list_open_change_request_ids("main", 2, RunBounds::conservative_default())
            .map_err(|error| error.to_string())?;

        assert_eq!(ids, vec!["7".to_owned(), "8".to_owned()]);
        Ok(())
    }

    #[test]
    fn open_change_request_posts_merge_request_contract() -> core::result::Result<(), String> {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 201,
            body: "{\"iid\":9,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/9\",\"draft\":true,\"title\":\"Update serde\",\"source_branch\":\"remora/update\",\"target_branch\":\"main\"}".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);

        let result = client
            .open_change_request(&repository(), &draft())
            .map_err(|error| error.to_string())?;

        assert_eq!(result.id, "9");
        assert_eq!(result.url, "https://gitlab.example/g/p/-/merge_requests/9");
        assert!(result.is_draft);
        let requests = client.transport.requests.borrow();
        let request = requests
            .first()
            .ok_or_else(|| "expected recorded GitLab request".to_owned())?;
        assert_eq!(request.method, "POST");
        assert_eq!(
            request.url,
            "https://gitlab.example/api/v4/projects/group%2Fproject/merge_requests"
        );
        assert!(request.headers.iter().any(|header| {
            header.name == AUTHORIZATION_HEADER && header.value == "Bearer secret-token"
        }));
        let body: serde_json::Value =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert_eq!(body.get("title"), Some(&serde_json::json!("Update serde")));
        assert_eq!(
            body.get("source_branch"),
            Some(&serde_json::json!("remora/update"))
        );
        assert_eq!(body.get("target_branch"), Some(&serde_json::json!("main")));
        assert_eq!(body.get("draft"), Some(&serde_json::json!(true)));
        Ok(())
    }

    #[test]
    fn post_review_comment_uses_merge_request_notes_contract() -> core::result::Result<(), String> {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 201,
            body: "{\"id\":123,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/7#note_123\"}".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);

        let result = client
            .post_review_comment(&repository(), &review_comment())
            .map_err(|error| error.to_string())?;

        assert_eq!(result.id, "123");
        assert_eq!(
            result.url,
            "https://gitlab.example/g/p/-/merge_requests/7#note_123"
        );
        assert_eq!(result.channel, ReviewCommentPublicationChannel::IssueThread);
        let requests = client.transport.requests.borrow();
        let request = requests
            .first()
            .ok_or_else(|| "expected recorded GitLab request".to_owned())?;
        assert_eq!(request.method, "POST");
        assert_eq!(
            request.url,
            "https://gitlab.example/api/v4/projects/group%2Fproject/merge_requests/7/notes"
        );
        let body: serde_json::Value =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert_eq!(body.get("body"), Some(&serde_json::json!("Looks good.")));
        Ok(())
    }

    #[test]
    fn submit_review_maps_summary_to_merge_request_note() -> core::result::Result<(), String> {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 201,
            body: "{\"id\":124,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/7#note_124\"}".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);
        let summary = ReviewSummaryDraft {
            change_request_id: "7".to_owned(),
            body: "Summary body".to_owned(),
            finding_count: 3,
        };

        let result = client
            .submit_review(&repository(), &summary)
            .map_err(|error| error.to_string())?;

        assert_eq!(result.id, "124");
        assert_eq!(result.finding_count, 3);
        let requests = client.transport.requests.borrow();
        let request = requests
            .first()
            .ok_or_else(|| "expected recorded GitLab request".to_owned())?;
        let body: serde_json::Value =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert_eq!(body.get("body"), Some(&serde_json::json!("Summary body")));
        Ok(())
    }

    #[test]
    fn fetch_review_input_skips_pipeline_request_when_sha_is_absent()
    -> core::result::Result<(), String> {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 200,
            body: "{\"iid\":7,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/7\",\"title\":\"MR\",\"source_branch\":\"feature\",\"target_branch\":\"main\"}".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);

        let input = client
            .fetch_code_review_input("7", RunBounds::conservative_default(), review_policy(), 1)
            .map_err(|error| error.to_string())?;

        assert!(input.ci_failures.is_empty());
        assert_eq!(client.transport.requests.borrow().len(), 1);
        Ok(())
    }

    #[test]
    fn pipeline_status_mapping_keeps_failed_and_canceled_only() -> core::result::Result<(), String>
    {
        let transport = RecordingTransport {
            requests: RefCell::new(Vec::new()),
            responses: RefCell::new(vec![
                HttpResponse {
                    status: 200,
                    body: "{\"iid\":7,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/7\",\"title\":\"MR\",\"source_branch\":\"feature\",\"target_branch\":\"main\",\"sha\":\"abc123\"}".to_owned(),
                },
                HttpResponse {
                    status: 200,
                    body: "[{\"status\":\"success\",\"web_url\":\"https://gitlab.example/pipelines/0\",\"ref_\":\"build\"},{\"status\":\"failed\",\"web_url\":\"https://gitlab.example/pipelines/1\",\"ref_\":\"test\"},{\"status\":\"canceled\",\"web_url\":\"https://gitlab.example/pipelines/2\"}]".to_owned(),
                },
            ]),
        };
        let client = GitlabForgeClient::new(config(), transport);

        let input = client
            .fetch_code_review_input("7", RunBounds::conservative_default(), review_policy(), 1)
            .map_err(|error| error.to_string())?;

        assert_eq!(input.ci_failures.len(), 2);
        assert!(input.ci_failures.iter().any(|failure| {
            failure.check_name == "test"
                && failure.log_excerpt == "https://gitlab.example/pipelines/1"
        }));
        assert!(input.ci_failures.iter().any(|failure| {
            failure.check_name == "gitlab-pipeline"
                && failure.log_excerpt == "https://gitlab.example/pipelines/2"
        }));
        Ok(())
    }

    #[test]
    fn reviewer_capability_is_reported_but_not_used_for_patch_series()
    -> core::result::Result<(), String> {
        let transport = RecordingTransport::default();
        let client = GitlabForgeClient::new(config(), transport);

        let capabilities = client
            .capabilities(&repository())
            .map_err(|error| error.to_string())?;

        assert!(capabilities.reviewers);
        assert!(!capabilities.patch_series);
        Ok(())
    }

    #[test]
    fn list_open_merge_requests_rejects_provider_over_limit_response() {
        let transport = RecordingTransport::with_response(HttpResponse {
            status: 200,
            body: "[{\"iid\":7},{\"iid\":8},{\"iid\":9}]".to_owned(),
        });
        let client = GitlabForgeClient::new(config(), transport);

        let result =
            client.list_open_change_request_ids("main", 2, RunBounds::conservative_default());

        assert!(matches!(
            result,
            Err(Error::BoundExceeded {
                field: "gitlab.open_merge_requests",
                actual: 3,
                max: 2,
            })
        ));
    }

    #[test]
    fn fetch_review_input_maps_merge_request_and_failed_pipeline()
    -> core::result::Result<(), String> {
        let transport = RecordingTransport {
            requests: RefCell::new(Vec::new()),
            responses: RefCell::new(vec![
                HttpResponse {
                    status: 200,
                    body: "{\"iid\":7,\"web_url\":\"https://gitlab.example/g/p/-/merge_requests/7\",\"title\":\"MR\",\"source_branch\":\"feature\",\"target_branch\":\"main\",\"sha\":\"abc123\"}".to_owned(),
                },
                HttpResponse {
                    status: 200,
                    body: "[{\"status\":\"failed\",\"web_url\":\"https://gitlab.example/pipelines/1\",\"ref_\":\"test\"}]".to_owned(),
                },
            ]),
        };
        let client = GitlabForgeClient::new(config(), transport);
        let input = client
            .fetch_code_review_input("7", RunBounds::conservative_default(), review_policy(), 1)
            .map_err(|error| error.to_string())?;

        assert_eq!(input.repository.forge, ForgeKind::GitLab);
        assert_eq!(input.change_request.id, "7");
        assert_eq!(input.ci_failures.len(), 1);
        let requests = client.transport.requests.borrow();
        assert_eq!(requests.len(), 2);
        assert!(requests.iter().any(|request| {
            request.method == "GET"
                && request.url
                    == "https://gitlab.example/api/v4/projects/group%2Fproject/merge_requests/7"
        }));
        assert!(requests.iter().any(|request| {
            request.method == "GET"
                && request.url.contains("/projects/group%2Fproject/pipelines")
                && request.url.contains("sha=abc123")
        }));
        Ok(())
    }

    #[test]
    fn mismatched_repository_fails_closed() {
        let transport = RecordingTransport::default();
        let client = GitlabForgeClient::new(config(), transport);
        let repository = RepositoryRef {
            forge: ForgeKind::GitHub,
            owner: "group".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        };

        let result = client.capabilities(&repository);

        assert!(matches!(
            result,
            Err(Error::InvalidPolicy {
                field: "repository.forge",
                ..
            })
        ));
    }

    fn config() -> GitlabAdapterConfig {
        GitlabAdapterConfig {
            api_base_url: "https://gitlab.example/api/v4".to_owned(),
            owner: "group".to_owned(),
            repository: "project".to_owned(),
            base_branch: "main".to_owned(),
            head_branch: "remora/update".to_owned(),
            token: GitlabTokenSource::Literal {
                value: "secret-token".to_owned(),
            },
            capabilities: ForgeCapabilities {
                draft_change_requests: true,
                labels: true,
                reviewers: true,
                status_checks: true,
                comments: true,
                inline_review_comments: false,
                review_submission: true,
                auto_merge: false,
                patch_series: false,
            },
            max_response_bytes: DEFAULT_MAX_RESPONSE_BYTES,
        }
    }

    fn draft() -> ChangeRequestDraft {
        ChangeRequestDraft {
            title: "Update serde".to_owned(),
            body: "Prepared by guarded isolated execution.".to_owned(),
            branch_name: "remora/update".to_owned(),
            mode: PublicationMode::DraftChangeRequest,
        }
    }

    fn review_policy() -> ReviewPolicy {
        ReviewPolicy {
            publish_inline_comments: false,
            allow_summary_fallback: true,
            request_hermes_for_complex_diff: false,
            min_comment_confidence: 80,
            max_repair_attempts: 1,
        }
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::GitLab,
            owner: "group".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        }
    }

    fn review_comment() -> ReviewCommentDraft {
        ReviewCommentDraft {
            change_request_id: "7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: None,
            inline_anchor: None,
            body: "Looks good.".to_owned(),
            severity: ReviewSeverity::Info,
        }
    }
}

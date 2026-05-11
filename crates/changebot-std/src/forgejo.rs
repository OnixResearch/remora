use std::env;
use std::time::Duration;

use changebot_core::{
    BranchName, ChangeRequestDraft, ChangeRequestRef, CheckFailureObservation, CodeReviewInput,
    DiffFileObservation, DiffObservation, Error, ForgeCapabilities, ForgeKind, PublicationMode,
    RepositoryRef, Result, ReviewCommentDraft, ReviewInlineAnchor, ReviewInlineSide,
    ReviewPatchDraft, ReviewPolicy, ReviewSummaryDraft, RunBounds, UpdateCandidate,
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
pub struct ForgejoAdapterConfig {
    pub api_base_url: String,
    pub owner: String,
    pub repository: String,
    pub base_branch: String,
    pub head_branch: String,
    pub token: ForgejoTokenSource,
    pub capabilities: ForgeCapabilities,
    pub max_response_bytes: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ForgejoTokenSource {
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
struct ForgejoCreateChangeRequestBody {
    title: String,
    body: String,
    base: String,
    head: String,
    draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ForgejoCommentBody {
    body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ForgejoPullReviewBody {
    event: String,
    body: String,
    commit_id: String,
    comments: Vec<ForgejoPullReviewCommentBody>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ForgejoPullReviewCommentBody {
    path: String,
    body: String,
    old_position: u32,
    new_position: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoCreateChangeRequestResponse {
    id: serde_json::Value,
    html_url: String,
    #[serde(default)]
    draft: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoCommentResponse {
    id: serde_json::Value,
    html_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoPullReviewResponse {
    id: serde_json::Value,
    html_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoPullResponse {
    id: serde_json::Value,
    number: serde_json::Value,
    title: String,
    #[serde(default)]
    head: Option<ForgejoPullBranch>,
    #[serde(default)]
    base: Option<ForgejoPullBranch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoListPullResponseItem {
    id: serde_json::Value,
    number: serde_json::Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoStatusResponseItem {
    context: Option<String>,
    state: String,
    description: Option<String>,
    target_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ForgejoPullBranch {
    #[serde(rename = "ref")]
    reference: String,
    sha: Option<String>,
}

pub struct ForgejoForgeClient<T> {
    pub config: ForgejoAdapterConfig,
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

impl<T> ForgejoForgeClient<T> {
    pub const fn new(config: ForgejoAdapterConfig, transport: T) -> Self {
        Self { config, transport }
    }
}

impl ForgejoAdapterConfig {
    pub fn validate(&self) -> Result<()> {
        validate_api_base_url(&self.api_base_url)?;
        validate_path_segment("forgejo.owner", &self.owner)?;
        validate_path_segment("forgejo.repository", &self.repository)?;
        validate_text("forgejo.base_branch", &self.base_branch)?;
        validate_text("forgejo.head_branch", &self.head_branch)?;
        self.token.validate()?;
        if self.max_response_bytes == 0 {
            return Err(Error::InvalidBound {
                field: "forgejo.max_response_bytes",
            });
        }
        validate_capabilities(self.capabilities)?;
        Ok(())
    }

    pub fn normalized_api_base_url(&self) -> String {
        self.api_base_url.trim_end_matches('/').to_owned()
    }
}

impl ForgejoTokenSource {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Env { name } => validate_text("forgejo.token.env", name),
            Self::Literal { value } => validate_text("forgejo.token.literal", value),
        }
    }

    pub fn resolve(&self) -> Result<SecretToken> {
        match self {
            Self::Literal { value } => SecretToken::new(value.clone()),
            Self::Env { name } => {
                let value = env::var(name).map_err(|_| Error::InvalidPolicy {
                    field: "forgejo.token.env",
                    reason: "environment variable is not set".to_owned(),
                })?;
                SecretToken::new(value)
            }
        }
    }
}

impl SecretToken {
    fn new(value: String) -> Result<Self> {
        validate_text("forgejo.token", &value)?;
        Ok(Self { value })
    }

    fn authorization_value(&self) -> String {
        format!("token {}", self.value)
    }

    pub const fn redacted() -> &'static str {
        "<redacted>"
    }
}

pub fn build_create_change_request(
    config: &ForgejoAdapterConfig,
    draft: &ChangeRequestDraft,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_publication_mode(config.capabilities, draft.mode)?;
    validate_text("change_request.title", &draft.title)?;
    validate_text("change_request.body", &draft.body)?;
    validate_text("change_request.branch_name", &draft.branch_name)?;

    let body = ForgejoCreateChangeRequestBody {
        title: draft.title.clone(),
        body: draft.body.clone(),
        base: config.base_branch.clone(),
        head: draft.branch_name.clone(),
        draft: draft.mode == PublicationMode::DraftChangeRequest,
    };
    let body = serde_json::to_string(&body).map_err(|error| Error::InvalidPolicy {
        field: "forgejo.request.body",
        reason: error.to_string(),
    })?;

    Ok(HttpRequest {
        method: "POST".to_owned(),
        url: forgejo_repo_url(config, &["pulls"]),
        headers: vec![
            HttpHeader {
                name: AUTHORIZATION_HEADER.to_owned(),
                value: token.authorization_value(),
            },
            HttpHeader {
                name: "content-type".to_owned(),
                value: "application/json".to_owned(),
            },
        ],
        body,
    })
}

pub fn build_review_comment_request(
    config: &ForgejoAdapterConfig,
    comment: &ReviewCommentDraft,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_comment_capability(config.capabilities)?;
    validate_path_segment(
        "review_comment.change_request_id",
        &comment.change_request_id,
    )?;
    validate_text("review_comment.file_path", &comment.file_path)?;
    validate_text("review_comment.body", &comment.body)?;
    if let Some(anchor) = &comment.inline_anchor
        && config.capabilities.inline_review_comments
        && is_single_line_inline_anchor(anchor)
    {
        validate_inline_anchor(comment, anchor)?;
        return build_inline_review_comment_request(config, comment, anchor, token);
    }
    let body = ForgejoCommentBody {
        body: format_review_comment_body(comment)?,
    };
    build_issue_comment_request(config, &comment.change_request_id, &body, token)
}

fn forgejo_review_comment_channel(
    config: &ForgejoAdapterConfig,
    comment: &ReviewCommentDraft,
) -> Result<ReviewCommentPublicationChannel> {
    if let Some(anchor) = &comment.inline_anchor
        && config.capabilities.inline_review_comments
        && is_single_line_inline_anchor(anchor)
    {
        validate_inline_anchor(comment, anchor)?;
        return Ok(ReviewCommentPublicationChannel::Inline);
    }
    Ok(ReviewCommentPublicationChannel::IssueThread)
}

fn build_inline_review_comment_request(
    config: &ForgejoAdapterConfig,
    comment: &ReviewCommentDraft,
    anchor: &ReviewInlineAnchor,
    token: &SecretToken,
) -> Result<HttpRequest> {
    let review_body = ForgejoPullReviewBody {
        event: "COMMENT".to_owned(),
        body: String::new(),
        commit_id: anchor.commit_id.clone(),
        comments: vec![ForgejoPullReviewCommentBody {
            path: anchor.file_path.clone(),
            body: comment.body.clone(),
            old_position: forgejo_old_position(anchor.side, anchor.line),
            new_position: forgejo_new_position(anchor.side, anchor.line),
        }],
    };
    let body = serde_json::to_string(&review_body).map_err(|error| Error::InvalidPolicy {
        field: "forgejo.request.body",
        reason: error.to_string(),
    })?;
    Ok(HttpRequest {
        method: "POST".to_owned(),
        url: forgejo_repo_url(config, &["pulls", &comment.change_request_id, "reviews"]),
        headers: vec![
            HttpHeader {
                name: AUTHORIZATION_HEADER.to_owned(),
                value: token.authorization_value(),
            },
            HttpHeader {
                name: "content-type".to_owned(),
                value: "application/json".to_owned(),
            },
        ],
        body,
    })
}

const fn forgejo_old_position(side: ReviewInlineSide, line: u32) -> u32 {
    match side {
        ReviewInlineSide::Left => line,
        ReviewInlineSide::Right => 0,
    }
}

const fn forgejo_new_position(side: ReviewInlineSide, line: u32) -> u32 {
    match side {
        ReviewInlineSide::Left => 0,
        ReviewInlineSide::Right => line,
    }
}

const fn is_single_line_inline_anchor(anchor: &ReviewInlineAnchor) -> bool {
    anchor.start_line.is_none() && anchor.start_side.is_none()
}

fn validate_inline_anchor(comment: &ReviewCommentDraft, anchor: &ReviewInlineAnchor) -> Result<()> {
    validate_text("review_comment.inline_anchor.commit_id", &anchor.commit_id)?;
    validate_text("review_comment.inline_anchor.file_path", &anchor.file_path)?;
    if anchor.file_path != comment.file_path {
        return invalid_policy(
            "review_comment.inline_anchor.file_path",
            "inline anchor path must match review comment path",
        );
    }
    if anchor.line == 0 {
        return invalid_policy(
            "review_comment.inline_anchor.line",
            "inline anchor lines are one-based",
        );
    }
    Ok(())
}

pub fn build_review_summary_request(
    config: &ForgejoAdapterConfig,
    summary: &ReviewSummaryDraft,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_comment_capability(config.capabilities)?;
    validate_path_segment(
        "review_summary.change_request_id",
        &summary.change_request_id,
    )?;
    validate_text("review_summary.body", &summary.body)?;
    let body = ForgejoCommentBody {
        body: format!(
            "Changebot review summary ({} findings)\n\n{}",
            summary.finding_count, summary.body
        ),
    };
    build_issue_comment_request(config, &summary.change_request_id, &body, token)
}

pub fn build_get_change_request_request(
    config: &ForgejoAdapterConfig,
    change_request_id: &str,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_path_segment("review.change_request_id", change_request_id)?;
    Ok(HttpRequest {
        method: "GET".to_owned(),
        url: forgejo_repo_url(config, &["pulls", change_request_id]),
        headers: authorization_headers(token),
        body: String::new(),
    })
}

pub fn build_get_change_request_diff_request(
    config: &ForgejoAdapterConfig,
    change_request_id: &str,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    validate_path_segment("review.change_request_id", change_request_id)?;
    Ok(HttpRequest {
        method: "GET".to_owned(),
        url: forgejo_repo_url(config, &["pulls", &format!("{change_request_id}.diff")]),
        headers: authorization_headers(token),
        body: String::new(),
    })
}

pub fn build_get_commit_statuses_request(
    config: &ForgejoAdapterConfig,
    head_sha: &str,
    token: &SecretToken,
    bounds: RunBounds,
) -> Result<HttpRequest> {
    config.validate()?;
    bounds.validate()?;
    validate_path_segment("forgejo.review.head_sha", head_sha)?;
    Ok(HttpRequest {
        method: "GET".to_owned(),
        url: forgejo_repo_url_with_query(
            config,
            &["statuses", head_sha],
            &[("limit", bounds.max_review_comments.to_string())],
        )?,
        headers: authorization_headers(token),
        body: String::new(),
    })
}

pub fn build_list_open_change_requests_request(
    config: &ForgejoAdapterConfig,
    base_branch: &str,
    limit: u32,
    bounds: RunBounds,
    token: &SecretToken,
) -> Result<HttpRequest> {
    config.validate()?;
    bounds.validate()?;
    validate_text("forgejo.discovery.base_branch", base_branch)?;
    if limit == 0 || limit > bounds.max_queued_change_requests {
        return Err(Error::BoundExceeded {
            field: "forgejo.discovery.limit",
            actual: limit,
            max: bounds.max_queued_change_requests,
        });
    }
    Ok(HttpRequest {
        method: "GET".to_owned(),
        url: forgejo_repo_url_with_query(
            config,
            &["pulls"],
            &[
                ("state", "open".to_owned()),
                ("base", base_branch.to_owned()),
                ("limit", limit.to_string()),
            ],
        )?,
        headers: authorization_headers(token),
        body: String::new(),
    })
}

fn forgejo_repo_url(config: &ForgejoAdapterConfig, segments: &[&str]) -> String {
    provider_http::join_path(
        &config.normalized_api_base_url(),
        &[
            &["api", "v1", "repos", &config.owner, &config.repository],
            segments,
        ]
        .concat(),
    )
}

fn forgejo_repo_url_with_query(
    config: &ForgejoAdapterConfig,
    segments: &[&str],
    params: &[(&str, String)],
) -> Result<String> {
    provider_http::url_with_query(
        &config.normalized_api_base_url(),
        &[
            &["api", "v1", "repos", &config.owner, &config.repository],
            segments,
        ]
        .concat(),
        params,
    )
}

fn authorization_headers(token: &SecretToken) -> Vec<HttpHeader> {
    vec![HttpHeader {
        name: AUTHORIZATION_HEADER.to_owned(),
        value: token.authorization_value(),
    }]
}

fn build_issue_comment_request(
    config: &ForgejoAdapterConfig,
    change_request_id: &str,
    body: &ForgejoCommentBody,
    token: &SecretToken,
) -> Result<HttpRequest> {
    let body = serde_json::to_string(body).map_err(|error| Error::InvalidPolicy {
        field: "forgejo.request.body",
        reason: error.to_string(),
    })?;
    Ok(HttpRequest {
        method: "POST".to_owned(),
        url: forgejo_repo_url(config, &["issues", change_request_id, "comments"]),
        headers: vec![
            HttpHeader {
                name: AUTHORIZATION_HEADER.to_owned(),
                value: token.authorization_value(),
            },
            HttpHeader {
                name: "content-type".to_owned(),
                value: "application/json".to_owned(),
            },
        ],
        body,
    })
}

fn format_review_comment_body(comment: &ReviewCommentDraft) -> Result<String> {
    let location = match comment.line_range {
        Some(range) => format!("{}:{}-{}", comment.file_path, range.start, range.end),
        None => comment.file_path.clone(),
    };
    validate_text("review_comment.location", &location)?;
    Ok(format!(
        "Changebot review comment on `{location}` ({:?})\n\n{}",
        comment.severity, comment.body
    ))
}

pub fn send_bounded(
    config: &ForgejoAdapterConfig,
    transport: &dyn HttpTransport,
    request: &HttpRequest,
) -> Result<HttpResponse> {
    config.validate()?;
    let response = transport.send(request)?;
    validate_response_size(config, response)
}

fn validate_response_size(
    config: &ForgejoAdapterConfig,
    response: HttpResponse,
) -> Result<HttpResponse> {
    if response.body.len() > config.max_response_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.response_body_bytes",
            actual: capped_len_for_error(response.body.len()),
            max: config.max_response_bytes,
        });
    }
    Ok(response)
}

pub fn redact_request(request: &HttpRequest) -> HttpRequest {
    let headers = request
        .headers
        .iter()
        .map(|header| HttpHeader {
            name: header.name.clone(),
            value: if header.name.eq_ignore_ascii_case(AUTHORIZATION_HEADER) {
                SecretToken::redacted().to_owned()
            } else {
                header.value.clone()
            },
        })
        .collect();

    HttpRequest {
        method: request.method.clone(),
        url: request.url.clone(),
        headers,
        body: request.body.clone(),
    }
}

fn capped_len_for_error(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

fn validate_api_base_url(value: &str) -> Result<()> {
    provider_http::validate_api_base_url("forgejo.api_base_url", value)
}

fn validate_path_segment(field: &'static str, value: &str) -> Result<()> {
    provider_http::validate_path_segment(field, value)
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    provider_http::validate_text(field, value)
}

fn validate_capabilities(capabilities: ForgeCapabilities) -> Result<()> {
    if capabilities.patch_series {
        return Err(Error::CapabilityMismatch {
            capability: "forgejo.patch_series",
        });
    }
    Ok(())
}

fn validate_comment_capability(capabilities: ForgeCapabilities) -> Result<()> {
    if !capabilities.comments {
        return Err(Error::CapabilityMismatch {
            capability: "comments",
        });
    }
    Ok(())
}

fn validate_publication_mode(capabilities: ForgeCapabilities, mode: PublicationMode) -> Result<()> {
    match mode {
        PublicationMode::DraftChangeRequest => {
            if !capabilities.draft_change_requests {
                return Err(Error::CapabilityMismatch {
                    capability: "draft_change_requests",
                });
            }
        }
        PublicationMode::ReadyChangeRequest => {}
        PublicationMode::PatchSeries => {
            return Err(Error::CapabilityMismatch {
                capability: "patch_series",
            });
        }
    }
    Ok(())
}

fn invalid_policy<T>(field: &'static str, reason: &str) -> Result<T> {
    Err(Error::InvalidPolicy {
        field,
        reason: reason.to_owned(),
    })
}

pub fn parse_create_change_request_response(
    response: &HttpResponse,
) -> Result<ChangeRequestResult> {
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }

    let parsed: ForgejoCreateChangeRequestResponse =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;

    validate_text("forgejo.response.html_url", &parsed.html_url)?;
    Ok(ChangeRequestResult {
        id: forgejo_id_to_string(&parsed.id)?,
        url: parsed.html_url,
        is_draft: parsed.draft,
    })
}

pub fn parse_review_comment_response(response: &HttpResponse) -> Result<ReviewCommentResult> {
    parse_review_comment_response_with_channel(
        response,
        ReviewCommentPublicationChannel::IssueThread,
    )
}

fn parse_review_comment_response_with_channel(
    response: &HttpResponse,
    channel: ReviewCommentPublicationChannel,
) -> Result<ReviewCommentResult> {
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    if let Ok(parsed) = serde_json::from_str::<ForgejoCommentResponse>(&response.body) {
        validate_text("forgejo.response.html_url", &parsed.html_url)?;
        return Ok(ReviewCommentResult {
            id: forgejo_id_to_string(&parsed.id)?,
            url: parsed.html_url,
            channel,
        });
    }
    let parsed: ForgejoPullReviewResponse =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;
    validate_text("forgejo.response.html_url", &parsed.html_url)?;
    Ok(ReviewCommentResult {
        id: forgejo_id_to_string(&parsed.id)?,
        url: parsed.html_url,
        channel,
    })
}

pub fn parse_change_request_response(response: &HttpResponse) -> Result<ChangeRequestRef> {
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    let parsed: ForgejoPullResponse =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;
    validate_text("forgejo.response.title", &parsed.title)?;
    let source_branch = parsed
        .head
        .ok_or_else(|| Error::InvalidPolicy {
            field: "forgejo.response.head",
            reason: "missing pull head branch".to_owned(),
        })?
        .reference;
    let target_branch = parsed
        .base
        .ok_or_else(|| Error::InvalidPolicy {
            field: "forgejo.response.base",
            reason: "missing pull base branch".to_owned(),
        })?
        .reference;
    validate_text("forgejo.response.head.ref", &source_branch)?;
    validate_text("forgejo.response.base.ref", &target_branch)?;
    Ok(ChangeRequestRef {
        id: forgejo_id_to_string(&parsed.number).or_else(|_| forgejo_id_to_string(&parsed.id))?,
        title: parsed.title,
        source_branch,
        target_branch,
    })
}

pub fn parse_change_request_head_sha(response: &HttpResponse) -> Result<String> {
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    let parsed: ForgejoPullResponse =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;
    let head = parsed.head.ok_or_else(|| Error::InvalidPolicy {
        field: "forgejo.response.head",
        reason: "missing pull head branch".to_owned(),
    })?;
    let sha = head.sha.ok_or_else(|| Error::InvalidPolicy {
        field: "forgejo.response.head.sha",
        reason: "missing pull head commit sha".to_owned(),
    })?;
    validate_path_segment("forgejo.response.head.sha", &sha)?;
    Ok(sha)
}

pub fn parse_status_failures_response(
    response: &HttpResponse,
    bounds: RunBounds,
) -> Result<Vec<CheckFailureObservation>> {
    bounds.validate()?;
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    let parsed: Vec<ForgejoStatusResponseItem> =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;
    if parsed.len() > bounds.max_review_comments as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.statuses",
            actual: capped_len_for_error(parsed.len()),
            max: bounds.max_review_comments,
        });
    }
    let mut failures = Vec::new();
    for status in parsed {
        validate_text("forgejo.status.state", &status.state)?;
        if !is_failed_status_state(&status.state) {
            continue;
        }
        if failures.len() >= bounds.max_review_comments as usize {
            return Err(Error::BoundExceeded {
                field: "forgejo.status_failures",
                actual: capped_len_for_error(failures.len().saturating_add(1)),
                max: bounds.max_review_comments,
            });
        }
        let check_name = status
            .context
            .clone()
            .unwrap_or_else(|| "forgejo/status".to_owned());
        validate_text("forgejo.status.context", &check_name)?;
        let excerpt = status_excerpt(&status, bounds)?;
        failures.push(CheckFailureObservation {
            check_name,
            exit_code: 1,
            log_bytes: u32::try_from(excerpt.len()).unwrap_or(u32::MAX),
            log_excerpt: excerpt,
            repair_attempts: 0,
        });
    }
    Ok(failures)
}

fn is_failed_status_state(state: &str) -> bool {
    matches!(state, "failure" | "error")
}

fn status_excerpt(status: &ForgejoStatusResponseItem, bounds: RunBounds) -> Result<String> {
    let mut excerpt = format!("state: {}", status.state);
    if let Some(description) = status.description.as_ref() {
        validate_text("forgejo.status.description", description)?;
        excerpt.push_str("\ndescription: ");
        excerpt.push_str(description);
    }
    if let Some(target_url) = status.target_url.as_ref() {
        validate_text("forgejo.status.target_url", target_url)?;
        excerpt.push_str("\ntarget_url: ");
        excerpt.push_str(target_url);
    }
    if excerpt.len() > bounds.max_ci_log_context_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.status.excerpt",
            actual: capped_len_for_error(excerpt.len()),
            max: bounds.max_ci_log_context_bytes,
        });
    }
    Ok(excerpt)
}

pub fn parse_open_change_request_ids_response(
    response: &HttpResponse,
    limit: u32,
    bounds: RunBounds,
) -> Result<Vec<String>> {
    bounds.validate()?;
    if limit == 0 || limit > bounds.max_queued_change_requests {
        return Err(Error::BoundExceeded {
            field: "forgejo.discovery.limit",
            actual: limit,
            max: bounds.max_queued_change_requests,
        });
    }
    if response.status < 200 || response.status > 299 {
        return Err(Error::InvalidPolicy {
            field: "forgejo.response.status",
            reason: format!("provider returned non-success status {}", response.status),
        });
    }
    let parsed: Vec<ForgejoListPullResponseItem> =
        serde_json::from_str(&response.body).map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response.body",
            reason: error.to_string(),
        })?;
    if parsed.len() > limit as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.discovery.change_requests",
            actual: capped_len_for_error(parsed.len()),
            max: limit,
        });
    }
    let mut ids = Vec::new();
    for item in parsed {
        let id = forgejo_id_to_string(&item.number).or_else(|_| forgejo_id_to_string(&item.id))?;
        validate_path_segment("forgejo.discovery.change_request_id", &id)?;
        ids.push(id);
    }
    Ok(ids)
}

pub fn parse_diff_observation(diff: &str, bounds: RunBounds) -> Result<DiffObservation> {
    parse_diff_observation_inner(diff, bounds, None)
}

pub fn parse_diff_observation_with_inline_anchors(
    diff: &str,
    bounds: RunBounds,
    commit_id: &str,
) -> Result<DiffObservation> {
    validate_text("forgejo.review.head_sha", commit_id)?;
    parse_diff_observation_inner(diff, bounds, Some(commit_id))
}

fn parse_diff_observation_inner(
    diff: &str,
    bounds: RunBounds,
    commit_id: Option<&str>,
) -> Result<DiffObservation> {
    bounds.validate()?;
    if diff.len() > bounds.max_generated_diff_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "review.diff_bytes",
            actual: capped_len_for_error(diff.len()),
            max: bounds.max_generated_diff_bytes,
        });
    }

    let mut files = Vec::new();
    let mut current: Option<DiffFileObservation> = None;
    let mut total_hunks = 0u32;
    let mut total_added_lines = 0u32;
    let mut total_deleted_lines = 0u32;
    let mut next_left_line: Option<u32> = None;
    let mut next_right_line: Option<u32> = None;

    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("diff --git a/") {
            if let Some(file) = current.take() {
                files.push(file);
            }
            if files.len() >= bounds.max_review_files as usize {
                return Err(Error::BoundExceeded {
                    field: "review.files",
                    actual: capped_len_for_error(files.len().saturating_add(1)),
                    max: bounds.max_review_files,
                });
            }
            current = Some(DiffFileObservation {
                path: parse_diff_git_path(path)?,
                hunks: 0,
                added_lines: 0,
                deleted_lines: 0,
                bytes: 0,
                inline_anchors: Vec::new(),
            });
            next_left_line = None;
            next_right_line = None;
            continue;
        }

        if let Some(file) = current.as_mut() {
            file.bytes = file
                .bytes
                .saturating_add(u32::try_from(line.len()).unwrap_or(u32::MAX));
            if line.starts_with("@@") {
                file.hunks = file.hunks.saturating_add(1);
                total_hunks = total_hunks.saturating_add(1);
                next_left_line = parse_hunk_left_start(line)?;
                next_right_line = parse_hunk_right_start(line)?;
            } else if line.starts_with('+') && !line.starts_with("+++") {
                file.added_lines = file.added_lines.saturating_add(1);
                total_added_lines = total_added_lines.saturating_add(1);
                if let (Some(commit_id), Some(line_number)) = (commit_id, next_right_line) {
                    push_inline_anchor(
                        file,
                        commit_id,
                        line_number,
                        ReviewInlineSide::Right,
                        bounds,
                    )?;
                    next_right_line = Some(line_number.saturating_add(1));
                }
            } else if line.starts_with('-') && !line.starts_with("---") {
                file.deleted_lines = file.deleted_lines.saturating_add(1);
                total_deleted_lines = total_deleted_lines.saturating_add(1);
                if let (Some(commit_id), Some(line_number)) = (commit_id, next_left_line) {
                    push_inline_anchor(
                        file,
                        commit_id,
                        line_number,
                        ReviewInlineSide::Left,
                        bounds,
                    )?;
                    next_left_line = Some(line_number.saturating_add(1));
                }
            } else if line.starts_with(' ')
                && let (Some(commit_id), Some(left_line_number), Some(right_line_number)) =
                    (commit_id, next_left_line, next_right_line)
            {
                push_inline_anchor(
                    file,
                    commit_id,
                    right_line_number,
                    ReviewInlineSide::Right,
                    bounds,
                )?;
                next_left_line = Some(left_line_number.saturating_add(1));
                next_right_line = Some(right_line_number.saturating_add(1));
            }
        }
    }
    if let Some(file) = current.take() {
        files.push(file);
    }

    let total_lines = total_added_lines.saturating_add(total_deleted_lines);
    if total_hunks > bounds.max_review_hunks {
        return Err(Error::BoundExceeded {
            field: "review.hunks",
            actual: total_hunks,
            max: bounds.max_review_hunks,
        });
    }
    if total_lines > bounds.max_review_lines {
        return Err(Error::BoundExceeded {
            field: "review.lines",
            actual: total_lines,
            max: bounds.max_review_lines,
        });
    }

    Ok(DiffObservation {
        files,
        total_hunks,
        total_added_lines,
        total_deleted_lines,
        total_bytes: u32::try_from(diff.len()).unwrap_or(u32::MAX),
    })
}

fn parse_hunk_left_start(line: &str) -> Result<Option<u32>> {
    parse_hunk_side_start(line, '-', "left-hand")
}

fn parse_hunk_right_start(line: &str) -> Result<Option<u32>> {
    parse_hunk_side_start(line, '+', "right-hand")
}

fn parse_hunk_side_start(
    line: &str,
    side_prefix: char,
    side_name: &'static str,
) -> Result<Option<u32>> {
    let range = line
        .split_whitespace()
        .find(|part| part.starts_with(side_prefix))
        .ok_or_else(|| Error::InvalidPolicy {
            field: "review.diff.hunk",
            reason: format!("missing {side_name} hunk range"),
        })?;
    let mut range_parts = range.trim_start_matches(side_prefix).split(',');
    let start = range_parts.next().ok_or_else(|| Error::InvalidPolicy {
        field: "review.diff.hunk",
        reason: format!("missing {side_name} hunk start"),
    })?;
    let value = start.parse::<u32>().map_err(|error| Error::InvalidPolicy {
        field: "review.diff.hunk",
        reason: error.to_string(),
    })?;
    let count = if let Some(text) = range_parts.next() {
        text.parse::<u32>().map_err(|error| Error::InvalidPolicy {
            field: "review.diff.hunk",
            reason: error.to_string(),
        })?
    } else {
        1
    };
    if value == 0 {
        if count == 0 {
            return Ok(None);
        }
        return invalid_policy(
            "review.diff.hunk",
            &format!("{side_name} hunk start must be one-based unless count is zero"),
        );
    }
    Ok(Some(value))
}

fn push_inline_anchor(
    file: &mut DiffFileObservation,
    commit_id: &str,
    line_number: u32,
    side: ReviewInlineSide,
    bounds: RunBounds,
) -> Result<()> {
    if file.inline_anchors.len() >= bounds.max_review_comments as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.review.inline_anchors",
            actual: capped_len_for_error(file.inline_anchors.len().saturating_add(1)),
            max: bounds.max_review_comments,
        });
    }
    file.inline_anchors.push(ReviewInlineAnchor {
        commit_id: commit_id.to_owned(),
        file_path: file.path.clone(),
        line: line_number,
        side,
        start_line: None,
        start_side: None,
    });
    Ok(())
}

fn parse_diff_git_path(value: &str) -> Result<String> {
    let Some((path, _right)) = value.split_once(" b/") else {
        return invalid_policy("review.diff.file", "missing right-hand diff path");
    };
    validate_text("review.diff.file", path)?;
    Ok(path.to_owned())
}

fn forgejo_id_to_string(value: &serde_json::Value) -> Result<String> {
    match value {
        serde_json::Value::Number(number) => Ok(number.to_string()),
        serde_json::Value::String(text) => {
            validate_text("forgejo.response.id", text)?;
            Ok(text.clone())
        }
        _ => invalid_policy("forgejo.response.id", "must be a string or number"),
    }
}

fn validate_repository(config: &ForgejoAdapterConfig, repository: &RepositoryRef) -> Result<()> {
    match repository.forge {
        ForgeKind::Forgejo | ForgeKind::Gitea => {}
        _ => {
            return Err(Error::CapabilityMismatch {
                capability: "forgejo.repository",
            });
        }
    }
    if repository.owner != config.owner {
        return invalid_policy("repository.owner", "does not match Forgejo adapter config");
    }
    if repository.name != config.repository {
        return invalid_policy("repository.name", "does not match Forgejo adapter config");
    }
    Ok(())
}

impl HttpTransport for UreqHttpTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
        validate_text("forgejo.http_method", &request.method)?;
        validate_text("forgejo.http_url", &request.url)?;
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .http_status_as_error(false)
            .build()
            .new_agent();
        let method =
            ureq::http::Method::from_bytes(request.method.as_bytes()).map_err(|error| {
                Error::InvalidPolicy {
                    field: "forgejo.http_method",
                    reason: error.to_string(),
                }
            })?;
        let mut outbound = ureq::http::Request::builder()
            .method(method)
            .uri(request.url.as_str());
        for header in &request.headers {
            validate_text("forgejo.http_header_name", &header.name)?;
            outbound = outbound.header(&header.name, &header.value);
        }
        let outbound =
            outbound
                .body(request.body.clone())
                .map_err(|error| Error::InvalidPolicy {
                    field: "forgejo.http_request",
                    reason: error.to_string(),
                })?;
        match ureq::RequestExt::with_agent(outbound, &agent).run() {
            Ok(response) => response_to_http_response(response, self.max_response_bytes),
            Err(error) => Err(Error::InvalidPolicy {
                field: "forgejo.http_transport",
                reason: format!("provider request failed: {error}"),
            }),
        }
    }
}

fn response_to_http_response(
    mut response: ureq::http::Response<ureq::Body>,
    max_response_bytes: u32,
) -> Result<HttpResponse> {
    if max_response_bytes == 0 {
        return Err(Error::InvalidBound {
            field: "forgejo.max_response_bytes",
        });
    }
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .with_config()
        .limit(u64::from(max_response_bytes).saturating_add(1))
        .read_to_string()
        .map_err(|error| Error::InvalidPolicy {
            field: "forgejo.response_body",
            reason: error.to_string(),
        })?;
    if body.len() > max_response_bytes as usize {
        return Err(Error::BoundExceeded {
            field: "forgejo.response_body_bytes",
            actual: capped_len_for_error(body.len()),
            max: max_response_bytes,
        });
    }
    Ok(HttpResponse { status, body })
}

impl<T> ForgejoForgeClient<T>
where
    T: HttpTransport,
{
    pub fn list_open_change_request_ids(
        &self,
        base_branch: &str,
        limit: u32,
        bounds: RunBounds,
    ) -> Result<Vec<String>> {
        self.config.validate()?;
        bounds.validate()?;
        let token = self.config.token.resolve()?;
        let request = build_list_open_change_requests_request(
            &self.config,
            base_branch,
            limit,
            bounds,
            &token,
        )?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        parse_open_change_request_ids_response(&response, limit, bounds)
    }

    pub fn fetch_code_review_input(
        &self,
        forge: ForgeKind,
        change_request_id: &str,
        bounds: RunBounds,
        policy: ReviewPolicy,
        observed_at_unix_ms: u64,
    ) -> Result<CodeReviewInput> {
        self.config.validate()?;
        bounds.validate()?;
        validate_path_segment("review.change_request_id", change_request_id)?;
        policy.validate_against_capabilities(self.config.capabilities)?;
        let repository = RepositoryRef {
            forge,
            owner: self.config.owner.clone(),
            name: self.config.repository.clone(),
            default_branch: BranchName {
                value: self.config.base_branch.clone(),
            },
        };
        validate_repository(&self.config, &repository)?;
        let token = self.config.token.resolve()?;
        let metadata_request =
            build_get_change_request_request(&self.config, change_request_id, &token)?;
        let metadata_response = send_bounded(&self.config, &self.transport, &metadata_request)?;
        let change_request = parse_change_request_response(&metadata_response)?;
        let head_sha = parse_change_request_head_sha(&metadata_response)?;
        let diff_request =
            build_get_change_request_diff_request(&self.config, change_request_id, &token)?;
        let diff_response = send_bounded(&self.config, &self.transport, &diff_request)?;
        if diff_response.status < 200 || diff_response.status > 299 {
            return Err(Error::InvalidPolicy {
                field: "forgejo.response.status",
                reason: format!(
                    "provider returned non-success status {}",
                    diff_response.status
                ),
            });
        }
        let diff =
            parse_diff_observation_with_inline_anchors(&diff_response.body, bounds, &head_sha)?;
        let statuses_request =
            build_get_commit_statuses_request(&self.config, &head_sha, &token, bounds)?;
        let statuses_response = send_bounded(&self.config, &self.transport, &statuses_request)?;
        let ci_failures = parse_status_failures_response(&statuses_response, bounds)?;
        Ok(CodeReviewInput {
            repository,
            change_request,
            diff,
            deterministic_findings: Vec::new(),
            ci_failures,
            policy,
            bounds,
            forge_capabilities: self.config.capabilities,
            observed_at_unix_ms,
        })
    }
}

impl<T> ForgeClient for ForgejoForgeClient<T>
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
        self.config.validate()?;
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
        self.config.validate()?;
        validate_repository(&self.config, repository)?;
        validate_comment_capability(self.config.capabilities)?;
        validate_path_segment(
            "review_comment.change_request_id",
            &comment.change_request_id,
        )?;
        validate_text("review_comment.file_path", &comment.file_path)?;
        validate_text("review_comment.body", &comment.body)?;
        let token = self.config.token.resolve()?;
        let channel = forgejo_review_comment_channel(&self.config, comment)?;
        let request = build_review_comment_request(&self.config, comment, &token)?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        parse_review_comment_response_with_channel(&response, channel)
    }

    fn submit_review(
        &self,
        repository: &RepositoryRef,
        summary: &ReviewSummaryDraft,
    ) -> Result<ReviewSubmissionResult> {
        self.config.validate()?;
        validate_repository(&self.config, repository)?;
        validate_comment_capability(self.config.capabilities)?;
        validate_path_segment(
            "review_summary.change_request_id",
            &summary.change_request_id,
        )?;
        validate_text("review_summary.body", &summary.body)?;
        let token = self.config.token.resolve()?;
        let request = build_review_summary_request(&self.config, summary, &token)?;
        let response = send_bounded(&self.config, &self.transport, &request)?;
        let comment = parse_review_comment_response(&response)?;
        Ok(ReviewSubmissionResult {
            id: comment.id,
            url: comment.url,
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

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use changebot_core::{BranchName, LineRange, ReviewInlineAnchor, ReviewSeverity};

    fn config() -> ForgejoAdapterConfig {
        ForgejoAdapterConfig {
            api_base_url: "https://forge.example".to_owned(),
            owner: "acme".to_owned(),
            repository: "project".to_owned(),
            base_branch: "main".to_owned(),
            head_branch: "changebot/update".to_owned(),
            token: ForgejoTokenSource::Literal {
                value: "secret-token".to_owned(),
            },
            capabilities: ForgeCapabilities {
                draft_change_requests: true,
                labels: true,
                reviewers: false,
                status_checks: true,
                comments: true,
                inline_review_comments: false,
                review_submission: false,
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
            branch_name: "changebot/update".to_owned(),
            mode: PublicationMode::DraftChangeRequest,
        }
    }

    fn review_comment() -> ReviewCommentDraft {
        ReviewCommentDraft {
            change_request_id: "7".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line_range: Some(LineRange { start: 3, end: 4 }),
            inline_anchor: None,
            body: "Preserve the explicit output bound.".to_owned(),
            severity: ReviewSeverity::Warning,
        }
    }

    fn review_summary() -> ReviewSummaryDraft {
        ReviewSummaryDraft {
            change_request_id: "7".to_owned(),
            body: "Changebot found one bounded review item.".to_owned(),
            finding_count: 1,
        }
    }

    fn repository() -> RepositoryRef {
        RepositoryRef {
            forge: ForgeKind::Forgejo,
            owner: "acme".to_owned(),
            name: "project".to_owned(),
            default_branch: BranchName {
                value: "main".to_owned(),
            },
        }
    }

    struct RecordingTransport {
        response: HttpResponse,
        requests: RefCell<Vec<HttpRequest>>,
    }

    struct QueueTransport {
        responses: RefCell<Vec<HttpResponse>>,
        requests: RefCell<Vec<HttpRequest>>,
    }

    impl QueueTransport {
        fn new(responses: Vec<HttpResponse>) -> Self {
            Self {
                responses: RefCell::new(responses),
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl HttpTransport for QueueTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
            self.requests.borrow_mut().push(request.clone());
            if self.responses.borrow().is_empty() {
                return invalid_policy("forgejo.test.response", "missing queued response");
            }
            Ok(self.responses.borrow_mut().remove(0))
        }
    }

    impl RecordingTransport {
        fn new(response: HttpResponse) -> Self {
            Self {
                response,
                requests: RefCell::new(Vec::new()),
            }
        }
    }

    impl HttpTransport for RecordingTransport {
        fn send(&self, request: &HttpRequest) -> Result<HttpResponse> {
            self.requests.borrow_mut().push(request.clone());
            Ok(self.response.clone())
        }
    }

    #[test]
    fn forgejo_config_validates_required_fields() -> core::result::Result<(), String> {
        let mut config = config();
        config.validate().map_err(|error| error.to_string())?;

        config.owner = "acme/team".to_owned();
        let error = config
            .validate()
            .err()
            .ok_or_else(|| "expected invalid owner".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.owner",
                reason: "must be a single URL path segment".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn forgejo_config_rejects_plaintext_http_api_base_url() -> core::result::Result<(), String> {
        let mut config = config();
        config.api_base_url = "http://forge.example".to_owned();

        let error = config
            .validate()
            .err()
            .ok_or_else(|| "expected plaintext API URL to fail".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.api_base_url",
                reason: "must start with https://".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn list_open_change_requests_encodes_discovery_query_values() -> core::result::Result<(), String>
    {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_list_open_change_requests_request(
            &config,
            "release/1 & injected=true",
            7,
            RunBounds::conservative_default(),
            &token,
        )
        .map_err(|error| error.to_string())?;

        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls?state=open&base=release%2F1%20%26%20injected%3Dtrue&limit=7"
        );
        assert!(!request.url.contains("&injected=true"));
        Ok(())
    }

    #[test]
    fn forgejo_config_rejects_missing_env_token() -> core::result::Result<(), String> {
        let source = ForgejoTokenSource::Env {
            name: "CHANGEBOT_TEST_FORGEJO_TOKEN_SHOULD_NOT_EXIST".to_owned(),
        };
        let error = source
            .resolve()
            .err()
            .ok_or_else(|| "expected missing env token".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.token.env",
                reason: "environment variable is not set".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn create_change_request_mapping_is_bounded_and_neutral() -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_create_change_request(&config, &draft(), &token)
            .map_err(|error| error.to_string())?;

        assert_eq!(request.method, "POST");
        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls"
        );

        let body: ForgejoCreateChangeRequestBody =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert_eq!(body.title, "Update serde");
        assert_eq!(body.base, "main");
        assert_eq!(body.head, "changebot/update");
        assert!(body.draft);
        Ok(())
    }

    #[test]
    fn request_redaction_removes_authorization_token() -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_create_change_request(&config, &draft(), &token)
            .map_err(|error| error.to_string())?;
        let redacted = redact_request(&request);

        assert!(
            request
                .headers
                .iter()
                .any(|header| header.value.contains("secret-token"))
        );
        assert!(
            !redacted
                .headers
                .iter()
                .any(|header| header.value.contains("secret-token"))
        );
        assert!(
            redacted
                .headers
                .iter()
                .any(|header| header.value == SecretToken::redacted())
        );
        Ok(())
    }

    struct StaticTransport {
        response: HttpResponse,
    }

    impl HttpTransport for StaticTransport {
        fn send(&self, _request: &HttpRequest) -> Result<HttpResponse> {
            Ok(self.response.clone())
        }
    }

    #[test]
    fn fake_transport_seam_returns_bounded_response() -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_create_change_request(&config, &draft(), &token)
            .map_err(|error| error.to_string())?;
        let transport = StaticTransport {
            response: HttpResponse {
                status: 201,
                body: "{\"id\":7,\"html_url\":\"https://forge.example/acme/project/pulls/7\"}"
                    .to_owned(),
            },
        };

        let response =
            send_bounded(&config, &transport, &request).map_err(|error| error.to_string())?;
        assert_eq!(response.status, 201);
        assert!(response.body.contains("html_url"));
        Ok(())
    }

    #[test]
    fn fake_transport_response_body_cap_fails_closed() -> core::result::Result<(), String> {
        let mut config = config();
        config.max_response_bytes = 4;
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_create_change_request(&config, &draft(), &token)
            .map_err(|error| error.to_string())?;
        let transport = StaticTransport {
            response: HttpResponse {
                status: 500,
                body: "provider failure body".to_owned(),
            },
        };

        let error = send_bounded(&config, &transport, &request)
            .err()
            .ok_or_else(|| "expected oversized response error".to_owned())?;
        assert_eq!(
            error,
            Error::BoundExceeded {
                field: "forgejo.response_body_bytes",
                actual: 21,
                max: 4,
            }
        );
        Ok(())
    }

    #[test]
    fn forge_client_opens_change_request_and_maps_neutral_result()
    -> core::result::Result<(), String> {
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":7,\"html_url\":\"https://forge.example/acme/project/pulls/7\",\"draft\":true}".to_owned(),
        });
        let client = ForgejoForgeClient::new(config(), transport);

        let result = client
            .open_change_request(&repository(), &draft())
            .map_err(|error| error.to_string())?;
        assert_eq!(result.id, "7");
        assert_eq!(result.url, "https://forge.example/acme/project/pulls/7");
        assert!(result.is_draft);
        assert_eq!(client.transport.requests.borrow().len(), 1);
        let redacted = {
            let requests = client.transport.requests.borrow();
            let request = requests
                .first()
                .ok_or_else(|| "expected recorded request".to_owned())?;
            redact_request(request)
        };
        assert!(redacted.headers.iter().any(|header| {
            header.name.eq_ignore_ascii_case(AUTHORIZATION_HEADER)
                && header.value == SecretToken::redacted()
        }));
        Ok(())
    }

    #[test]
    fn forge_client_rejects_repository_mismatch_before_sending() -> core::result::Result<(), String>
    {
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":7,\"html_url\":\"https://forge.example/acme/project/pulls/7\"}"
                .to_owned(),
        });
        let client = ForgejoForgeClient::new(config(), transport);
        let mut repository = repository();
        repository.name = "other".to_owned();

        let error = client
            .open_change_request(&repository, &draft())
            .err()
            .ok_or_else(|| "expected repository mismatch".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "repository.name",
                reason: "does not match Forgejo adapter config".to_owned(),
            }
        );
        assert_eq!(client.transport.requests.borrow().len(), 0);
        Ok(())
    }

    #[test]
    fn forge_client_rejects_missing_credentials_before_sending() -> core::result::Result<(), String>
    {
        let mut config = config();
        config.token = ForgejoTokenSource::Env {
            name: "CHANGEBOT_TEST_FORGEJO_OPEN_TOKEN_SHOULD_NOT_EXIST".to_owned(),
        };
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":7,\"html_url\":\"https://forge.example/acme/project/pulls/7\"}"
                .to_owned(),
        });
        let client = ForgejoForgeClient::new(config, transport);

        let error = client
            .open_change_request(&repository(), &draft())
            .err()
            .ok_or_else(|| "expected missing credentials".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.token.env",
                reason: "environment variable is not set".to_owned(),
            }
        );
        assert_eq!(client.transport.requests.borrow().len(), 0);
        Ok(())
    }

    #[test]
    fn provider_non_success_status_fails_closed() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 422,
            body: "{\"message\":\"validation failed\"}".to_owned(),
        };
        let error = parse_create_change_request_response(&response)
            .err()
            .ok_or_else(|| "expected non-success error".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.response.status",
                reason: "provider returned non-success status 422".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn malformed_provider_response_fails_closed() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 201,
            body: "{\"html_url\":\"https://forge.example/acme/project/pulls/7\"}".to_owned(),
        };
        let error = parse_create_change_request_response(&response)
            .err()
            .ok_or_else(|| "expected malformed response error".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.response.body",
                reason: "missing field `id` at line 1 column 57".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn review_comment_mapping_uses_issue_comment_endpoint() -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let request = build_review_comment_request(&config, &review_comment(), &token)
            .map_err(|error| error.to_string())?;

        assert_eq!(request.method, "POST");
        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/issues/7/comments"
        );
        let body: ForgejoCommentBody =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert!(body.body.contains("src/lib.rs:3-4"));
        assert!(body.body.contains("Preserve the explicit output bound."));
        Ok(())
    }

    #[test]
    fn anchored_review_comment_uses_pull_review_endpoint() -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.inline_review_comments = true;
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let mut comment = review_comment();
        comment.inline_anchor = Some(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 3,
            side: ReviewInlineSide::Right,
            start_line: None,
            start_side: None,
        });

        let request = build_review_comment_request(&config, &comment, &token)
            .map_err(|error| error.to_string())?;

        assert_eq!(request.method, "POST");
        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls/7/reviews"
        );
        let body: ForgejoPullReviewBody =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        assert_eq!(body.event, "COMMENT");
        assert_eq!(body.commit_id, "abc123");
        assert_eq!(body.comments.len(), 1);
        let inline = body
            .comments
            .first()
            .ok_or_else(|| "expected inline review comment body".to_owned())?;
        assert_eq!(inline.path, "src/lib.rs");
        assert_eq!(inline.old_position, 0);
        assert_eq!(inline.new_position, 3);
        assert_eq!(inline.body, "Preserve the explicit output bound.");
        Ok(())
    }

    #[test]
    fn anchored_left_review_comment_sets_old_position() -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.inline_review_comments = true;
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let mut comment = review_comment();
        comment.inline_anchor = Some(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 2,
            side: ReviewInlineSide::Left,
            start_line: None,
            start_side: None,
        });

        let request = build_review_comment_request(&config, &comment, &token)
            .map_err(|error| error.to_string())?;
        let body: ForgejoPullReviewBody =
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?;
        let inline = body
            .comments
            .first()
            .ok_or_else(|| "expected inline review comment body".to_owned())?;
        assert_eq!(inline.old_position, 2);
        assert_eq!(inline.new_position, 0);
        Ok(())
    }

    #[test]
    fn anchored_review_comment_falls_back_when_capability_disabled()
    -> core::result::Result<(), String> {
        let config = config();
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let mut comment = review_comment();
        comment.inline_anchor = Some(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 3,
            side: ReviewInlineSide::Right,
            start_line: None,
            start_side: None,
        });

        let request = build_review_comment_request(&config, &comment, &token)
            .map_err(|error| error.to_string())?;

        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/issues/7/comments"
        );
        Ok(())
    }

    #[test]
    fn ranged_anchor_falls_back_to_issue_thread_for_forgejo() -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.inline_review_comments = true;
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let mut comment = review_comment();
        comment.inline_anchor = Some(ReviewInlineAnchor {
            commit_id: "abc123".to_owned(),
            file_path: "src/lib.rs".to_owned(),
            line: 3,
            side: ReviewInlineSide::Right,
            start_line: Some(2),
            start_side: Some(ReviewInlineSide::Right),
        });

        let request = build_review_comment_request(&config, &comment, &token)
            .map_err(|error| error.to_string())?;
        let channel =
            forgejo_review_comment_channel(&config, &comment).map_err(|error| error.to_string())?;

        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/issues/7/comments"
        );
        assert_eq!(channel, ReviewCommentPublicationChannel::IssueThread);
        Ok(())
    }

    #[test]
    fn forge_client_posts_review_comment_and_maps_neutral_result()
    -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.inline_review_comments = true;
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":11,\"html_url\":\"https://forge.example/acme/project/issues/7#comment-11\"}".to_owned(),
        });
        let client = ForgejoForgeClient::new(config, transport);

        let result = client
            .post_review_comment(&repository(), &review_comment())
            .map_err(|error| error.to_string())?;
        assert_eq!(result.id, "11");
        assert_eq!(
            result.url,
            "https://forge.example/acme/project/issues/7#comment-11"
        );
        assert_eq!(result.channel, ReviewCommentPublicationChannel::IssueThread);
        assert_eq!(client.transport.requests.borrow().len(), 1);
        Ok(())
    }

    #[test]
    fn forge_client_submits_review_summary_as_provider_comment() -> core::result::Result<(), String>
    {
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":12,\"html_url\":\"https://forge.example/acme/project/issues/7#comment-12\"}".to_owned(),
        });
        let client = ForgejoForgeClient::new(config(), transport);

        let result = client
            .submit_review(&repository(), &review_summary())
            .map_err(|error| error.to_string())?;
        assert_eq!(result.id, "12");
        assert_eq!(result.finding_count, 1);
        let body: ForgejoCommentBody = {
            let requests = client.transport.requests.borrow();
            let request = requests
                .first()
                .ok_or_else(|| "expected recorded request".to_owned())?;
            serde_json::from_str(&request.body).map_err(|error| error.to_string())?
        };
        assert!(body.body.contains("Changebot review summary (1 findings)"));
        Ok(())
    }

    #[test]
    fn review_publication_rejects_comment_capability_before_sending()
    -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.comments = false;
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":11,\"html_url\":\"https://forge.example/acme/project/issues/7#comment-11\"}".to_owned(),
        });
        let client = ForgejoForgeClient::new(config, transport);

        let error = client
            .post_review_comment(&repository(), &review_comment())
            .err()
            .ok_or_else(|| "expected unsupported comments".to_owned())?;
        assert_eq!(
            error,
            Error::CapabilityMismatch {
                capability: "comments",
            }
        );
        assert_eq!(client.transport.requests.borrow().len(), 0);
        Ok(())
    }

    #[test]
    fn review_publication_rejects_missing_token_before_sending() -> core::result::Result<(), String>
    {
        let mut config = config();
        config.token = ForgejoTokenSource::Env {
            name: "CHANGEBOT_TEST_FORGEJO_REVIEW_TOKEN_SHOULD_NOT_EXIST".to_owned(),
        };
        let transport = RecordingTransport::new(HttpResponse {
            status: 201,
            body: "{\"id\":11,\"html_url\":\"https://forge.example/acme/project/issues/7#comment-11\"}".to_owned(),
        });
        let client = ForgejoForgeClient::new(config, transport);

        let error = client
            .submit_review(&repository(), &review_summary())
            .err()
            .ok_or_else(|| "expected missing credentials".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.token.env",
                reason: "environment variable is not set".to_owned(),
            }
        );
        assert_eq!(client.transport.requests.borrow().len(), 0);
        Ok(())
    }

    #[test]
    fn malformed_review_comment_response_fails_closed() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 201,
            body: "{\"html_url\":\"https://forge.example/acme/project/issues/7#comment-11\"}"
                .to_owned(),
        };
        let error = parse_review_comment_response(&response)
            .err()
            .ok_or_else(|| "expected malformed response".to_owned())?;
        assert_eq!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.response.body",
                reason: "missing field `id` at line 1 column 69".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn forgejo_diff_parser_records_bounded_inline_anchors() -> core::result::Result<(), String> {
        let parsed = parse_diff_observation_with_inline_anchors(
            "diff --git a/src/lib.rs b/src/lib.rs\nindex 111..222 100644\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,2 +10,3 @@\n context\n+added one\n-old line\n+added two\n",
            RunBounds::conservative_default(),
            "abc123",
        )
        .map_err(|error| error.to_string())?;
        let anchors = parsed
            .files
            .first()
            .ok_or_else(|| "expected parsed file".to_owned())?
            .inline_anchors
            .clone();
        assert_eq!(anchors.len(), 4);
        let first = anchors
            .first()
            .ok_or_else(|| "expected first inline anchor".to_owned())?;
        let second = anchors
            .get(1)
            .ok_or_else(|| "expected second inline anchor".to_owned())?;
        let third = anchors
            .get(2)
            .ok_or_else(|| "expected third inline anchor".to_owned())?;
        let fourth = anchors
            .get(3)
            .ok_or_else(|| "expected fourth inline anchor".to_owned())?;
        assert_eq!(first.commit_id, "abc123");
        assert_eq!(first.file_path, "src/lib.rs");
        assert_eq!(first.line, 10);
        assert_eq!(first.side, ReviewInlineSide::Right);
        assert_eq!(second.line, 11);
        assert_eq!(second.side, ReviewInlineSide::Right);
        assert_eq!(third.line, 2);
        assert_eq!(third.side, ReviewInlineSide::Left);
        assert_eq!(fourth.line, 12);
        assert_eq!(fourth.side, ReviewInlineSide::Right);
        Ok(())
    }

    #[test]
    fn forgejo_diff_parser_accepts_zero_count_deleted_file_hunk() -> core::result::Result<(), String>
    {
        let parsed = parse_diff_observation_with_inline_anchors(
            "diff --git a/docs/new.md b/docs/new.md
--- /dev/null
+++ b/docs/new.md
@@ -0,0 +1,2 @@
+one
+two
",
            RunBounds::conservative_default(),
            "abc123",
        )
        .map_err(|error| error.to_string())?;

        let anchors = &parsed
            .files
            .first()
            .ok_or_else(|| "expected parsed file".to_owned())?
            .inline_anchors;
        assert_eq!(anchors.len(), 2);
        assert!(
            anchors
                .iter()
                .all(|anchor| anchor.side == ReviewInlineSide::Right)
        );
        Ok(())
    }

    #[test]
    fn forgejo_inline_anchor_cap_fails_closed() -> core::result::Result<(), String> {
        let mut bounds = RunBounds::conservative_default();
        bounds.max_review_comments = 1;
        let error = parse_diff_observation_with_inline_anchors(
            "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,1 +1,2 @@\n+added one\n+added two\n",
            bounds,
            "abc123",
        )
        .err()
        .ok_or_else(|| "expected inline anchor bound failure".to_owned())?;
        assert_eq!(
            error,
            Error::BoundExceeded {
                field: "forgejo.review.inline_anchors",
                actual: 2,
                max: 1,
            }
        );
        Ok(())
    }

    #[test]
    fn review_retrieval_fetches_metadata_and_diff_into_input() -> core::result::Result<(), String> {
        let metadata = HttpResponse {
            status: 200,
            body: "{\"id\":17,\"number\":7,\"title\":\"Update serde\",\"head\":{\"ref\":\"changebot/update\",\"sha\":\"abc123\"},\"base\":{\"ref\":\"main\"}}".to_owned(),
        };
        let diff = HttpResponse {
            status: 200,
            body: "diff --git a/src/lib.rs b/src/lib.rs\n@@ -1,1 +1,2 @@\n-old\n+new\n+line\n"
                .to_owned(),
        };
        let statuses = HttpResponse {
            status: 200,
            body: r#"[{"context":"ci/test","state":"failure","description":"cargo test failed","target_url":"https://forge.example/actions/1"},{"context":"fmt","state":"success"}]"#.to_owned(),
        };
        let transport = QueueTransport::new(vec![metadata, diff, statuses]);
        let client = ForgejoForgeClient::new(config(), transport);
        let input = client
            .fetch_code_review_input(
                ForgeKind::Forgejo,
                "7",
                RunBounds::conservative_default(),
                ReviewPolicy {
                    publish_inline_comments: false,
                    allow_summary_fallback: true,
                    request_hermes_for_complex_diff: true,
                    min_comment_confidence: 70,
                    max_repair_attempts: 1,
                },
                42,
            )
            .map_err(|error| error.to_string())?;

        assert_eq!(input.repository.name, "project");
        assert_eq!(input.change_request.id, "7");
        assert_eq!(input.change_request.title, "Update serde");
        assert_eq!(input.change_request.source_branch, "changebot/update");
        assert_eq!(input.diff.total_hunks, 1);
        assert_eq!(input.diff.total_added_lines, 2);
        assert_eq!(input.diff.total_deleted_lines, 1);
        assert_eq!(input.diff.files.len(), 1);
        assert_eq!(input.ci_failures.len(), 1);
        let failure = input
            .ci_failures
            .first()
            .ok_or_else(|| "expected status failure".to_owned())?;
        assert_eq!(failure.check_name, "ci/test");
        assert!(failure.log_excerpt.contains("cargo test failed"));
        let file = input
            .diff
            .files
            .first()
            .ok_or_else(|| "expected one diff file".to_owned())?;
        assert_eq!(file.path, "src/lib.rs");
        assert_eq!(file.inline_anchors.len(), 3);
        let first_anchor = file
            .inline_anchors
            .first()
            .ok_or_else(|| "expected first inline anchor".to_owned())?;
        let second_anchor = file
            .inline_anchors
            .get(1)
            .ok_or_else(|| "expected second inline anchor".to_owned())?;
        let third_anchor = file
            .inline_anchors
            .get(2)
            .ok_or_else(|| "expected third inline anchor".to_owned())?;
        assert_eq!(first_anchor.commit_id, "abc123");
        assert_eq!(first_anchor.line, 1);
        assert_eq!(first_anchor.side, ReviewInlineSide::Left);
        assert_eq!(second_anchor.line, 1);
        assert_eq!(second_anchor.side, ReviewInlineSide::Right);
        assert_eq!(third_anchor.line, 2);
        assert_eq!(third_anchor.side, ReviewInlineSide::Right);
        assert_eq!(input.observed_at_unix_ms, 42);
        let requests = client.transport.requests.borrow();
        assert_eq!(requests.len(), 3);
        let metadata_request = requests
            .first()
            .ok_or_else(|| "expected metadata request".to_owned())?;
        let diff_request = requests
            .get(1)
            .ok_or_else(|| "expected diff request".to_owned())?;
        let statuses_request = requests
            .get(2)
            .ok_or_else(|| "expected statuses request".to_owned())?;
        assert_eq!(metadata_request.method, "GET");
        assert_eq!(
            metadata_request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls/7"
        );
        assert_eq!(
            diff_request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls/7.diff"
        );
        assert_eq!(
            statuses_request.url,
            "https://forge.example/api/v1/repos/acme/project/statuses/abc123?limit=32"
        );
        Ok(())
    }

    #[test]
    fn review_retrieval_rejects_oversized_diff_before_input() -> core::result::Result<(), String> {
        let metadata = HttpResponse {
            status: 200,
            body: "{\"id\":17,\"number\":7,\"title\":\"Update serde\",\"head\":{\"ref\":\"changebot/update\",\"sha\":\"abc123\"},\"base\":{\"ref\":\"main\"}}".to_owned(),
        };
        let mut bounds = RunBounds::conservative_default();
        bounds.max_generated_diff_bytes = 4;
        let transport = QueueTransport::new(vec![
            metadata,
            HttpResponse {
                status: 200,
                body: "diff --git a/a b/a\n@@ -1 +1 @@\n-a\n+b\n".to_owned(),
            },
        ]);
        let client = ForgejoForgeClient::new(config(), transport);
        let error = client
            .fetch_code_review_input(
                ForgeKind::Forgejo,
                "7",
                bounds,
                ReviewPolicy {
                    publish_inline_comments: false,
                    allow_summary_fallback: true,
                    request_hermes_for_complex_diff: true,
                    min_comment_confidence: 70,
                    max_repair_attempts: 1,
                },
                42,
            )
            .err()
            .ok_or_else(|| "expected oversized diff rejection".to_owned())?;
        assert_eq!(
            error,
            Error::BoundExceeded {
                field: "review.diff_bytes",
                actual: 37,
                max: 4,
            }
        );
        Ok(())
    }

    #[test]
    fn forgejo_status_failures_are_bounded_and_filtered() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 200,
            body: r#"[{"context":"ci/test","state":"failure","description":"tests failed"},{"context":"fmt","state":"success"},{"context":"build","state":"error","target_url":"https://forge.example/actions/2"}]"#.to_owned(),
        };

        let failures = parse_status_failures_response(&response, RunBounds::conservative_default())
            .map_err(|error| error.to_string())?;

        assert_eq!(failures.len(), 2);
        let first = failures
            .first()
            .ok_or_else(|| "expected first failure".to_owned())?;
        assert_eq!(first.check_name, "ci/test");
        assert!(first.log_excerpt.contains("tests failed"));
        let second = failures
            .get(1)
            .ok_or_else(|| "expected second failure".to_owned())?;
        assert_eq!(second.check_name, "build");
        assert!(second.log_excerpt.contains("target_url"));
        Ok(())
    }

    #[test]
    fn forgejo_status_failures_reject_too_many_statuses() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 200,
            body: r#"[{"context":"one","state":"success"},{"context":"two","state":"success"}]"#
                .to_owned(),
        };
        let mut bounds = RunBounds::conservative_default();
        bounds.max_review_comments = 1;

        let error = parse_status_failures_response(&response, bounds)
            .err()
            .ok_or_else(|| "expected status bound error".to_owned())?;

        assert!(matches!(
            error,
            Error::BoundExceeded {
                field: "forgejo.statuses",
                actual: 2,
                max: 1,
            }
        ));
        Ok(())
    }

    #[test]
    fn forgejo_status_failures_reject_oversized_excerpt() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 200,
            body: r#"[{"context":"ci/test","state":"failure","description":"too long"}]"#
                .to_owned(),
        };
        let mut bounds = RunBounds::conservative_default();
        bounds.max_ci_log_context_bytes = 8;

        let error = parse_status_failures_response(&response, bounds)
            .err()
            .ok_or_else(|| "expected excerpt bound error".to_owned())?;

        assert!(matches!(
            error,
            Error::BoundExceeded {
                field: "forgejo.status.excerpt",
                ..
            }
        ));
        Ok(())
    }

    #[test]
    fn review_retrieval_rejects_missing_head_sha_before_statuses()
    -> core::result::Result<(), String> {
        let metadata = HttpResponse {
            status: 200,
            body: "{\"id\":17,\"number\":7,\"title\":\"Update serde\",\"head\":{\"ref\":\"changebot/update\"},\"base\":{\"ref\":\"main\"}}".to_owned(),
        };
        let transport = QueueTransport::new(vec![metadata]);
        let client = ForgejoForgeClient::new(config(), transport);
        let error = client
            .fetch_code_review_input(
                ForgeKind::Forgejo,
                "7",
                RunBounds::conservative_default(),
                ReviewPolicy {
                    publish_inline_comments: false,
                    allow_summary_fallback: true,
                    request_hermes_for_complex_diff: true,
                    min_comment_confidence: 70,
                    max_repair_attempts: 1,
                },
                42,
            )
            .err()
            .ok_or_else(|| "expected missing head sha rejection".to_owned())?;

        assert!(matches!(
            error,
            Error::InvalidPolicy {
                field: "forgejo.response.head.sha",
                ..
            }
        ));
        assert_eq!(client.transport.requests.borrow().len(), 1);
        Ok(())
    }

    #[test]
    fn unsupported_draft_mode_fails_closed() -> core::result::Result<(), String> {
        let mut config = config();
        config.capabilities.draft_change_requests = false;
        let token = config.token.resolve().map_err(|error| error.to_string())?;
        let error = build_create_change_request(&config, &draft(), &token)
            .err()
            .ok_or_else(|| "expected unsupported draft mode".to_owned())?;
        assert_eq!(
            error,
            Error::CapabilityMismatch {
                capability: "draft_change_requests",
            }
        );
        Ok(())
    }

    #[test]
    fn forgejo_discovers_open_change_request_ids_with_bounds() -> core::result::Result<(), String> {
        let client = ForgejoForgeClient::new(
            config(),
            RecordingTransport::new(HttpResponse {
                status: 200,
                body: r#"[{"id":70,"number":7},{"id":80,"number":8}]"#.to_owned(),
            }),
        );

        let ids = client
            .list_open_change_request_ids("main", 2, RunBounds::conservative_default())
            .map_err(|error| error.to_string())?;

        assert_eq!(ids, vec!["7".to_owned(), "8".to_owned()]);
        let requests = client.transport.requests.borrow();
        let request = requests
            .first()
            .ok_or_else(|| "missing discovery request".to_owned())?;
        assert_eq!(request.method, "GET");
        assert_eq!(
            request.url,
            "https://forge.example/api/v1/repos/acme/project/pulls?state=open&base=main&limit=2"
        );
        Ok(())
    }

    #[test]
    fn forgejo_discovery_rejects_more_ids_than_limit() -> core::result::Result<(), String> {
        let response = HttpResponse {
            status: 200,
            body: r#"[{"id":70,"number":7},{"id":80,"number":8}]"#.to_owned(),
        };

        let error =
            parse_open_change_request_ids_response(&response, 1, RunBounds::conservative_default())
                .err()
                .ok_or_else(|| "expected discovery bound error".to_owned())?;

        assert!(matches!(
            error,
            Error::BoundExceeded {
                field: "forgejo.discovery.change_requests",
                actual: 2,
                max: 1,
            }
        ));
        Ok(())
    }
}

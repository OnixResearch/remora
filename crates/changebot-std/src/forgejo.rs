use std::env;

use changebot_core::{ChangeRequestDraft, Error, ForgeCapabilities, PublicationMode, Result};
use serde::{Deserialize, Serialize};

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
        url: format!(
            "{}/api/v1/repos/{}/{}/pulls",
            config.normalized_api_base_url(),
            config.owner,
            config.repository
        ),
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

pub fn send_bounded(
    config: &ForgejoAdapterConfig,
    transport: &dyn HttpTransport,
    request: &HttpRequest,
) -> Result<HttpResponse> {
    config.validate()?;
    let response = transport.send(request)?;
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
    let trimmed = value.trim();
    if trimmed != value || trimmed.is_empty() {
        return invalid_policy(
            "forgejo.api_base_url",
            "must be non-empty without surrounding whitespace",
        );
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return invalid_policy(
            "forgejo.api_base_url",
            "must start with http:// or https://",
        );
    }
    if trimmed.contains('?') || trimmed.contains('#') {
        return invalid_policy("forgejo.api_base_url", "must not include query or fragment");
    }
    Ok(())
}

fn validate_path_segment(field: &'static str, value: &str) -> Result<()> {
    validate_text(field, value)?;
    if value.contains('/') || value.contains('?') || value.contains('#') {
        return invalid_policy(field, "must be a single URL path segment");
    }
    Ok(())
}

fn validate_text(field: &'static str, value: &str) -> Result<()> {
    if value.trim() != value || value.is_empty() {
        return invalid_policy(field, "must be non-empty without surrounding whitespace");
    }
    Ok(())
}

fn validate_capabilities(capabilities: ForgeCapabilities) -> Result<()> {
    if capabilities.patch_series {
        return Err(Error::CapabilityMismatch {
            capability: "forgejo.patch_series",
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

#[cfg(test)]
mod tests {
    use super::*;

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
}

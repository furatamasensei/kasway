use reqwest::{Client, Method};
use serde_json::Value;
use thiserror::Error;
use url::Url;

pub const DEFAULT_BASE_URL: &str = "https://api-sandbox.kasway.xyz/api";

#[derive(Debug, Error)]
pub enum KaswayError {
    #[error("invalid URL: {0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("kasway api error ({status}): {message}")]
    Api {
        status: u16,
        message: String,
        code: Option<String>,
        raw_body: String,
    },
}

#[derive(Debug, Clone)]
pub struct KaswayClient {
    base_url: String,
    bearer_token: Option<String>,
    internal_token: Option<String>,
    http: Client,
}

#[derive(Debug, Default)]
pub struct KaswayClientBuilder {
    base_url: Option<String>,
    bearer_token: Option<String>,
    internal_token: Option<String>,
    http: Option<Client>,
}

impl KaswayClientBuilder {
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = Some(url.into());
        self
    }

    pub fn bearer_token(mut self, token: impl Into<String>) -> Self {
        self.bearer_token = Some(token.into());
        self
    }

    pub fn internal_token(mut self, token: impl Into<String>) -> Self {
        self.internal_token = Some(token.into());
        self
    }

    pub fn http_client(mut self, http: Client) -> Self {
        self.http = Some(http);
        self
    }

    pub fn build(self) -> KaswayClient {
        KaswayClient {
            base_url: self
                .base_url
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
                .trim_end_matches('/')
                .to_string(),
            bearer_token: self.bearer_token,
            internal_token: self.internal_token,
            http: self.http.unwrap_or_default(),
        }
    }
}

impl KaswayClient {
    pub fn builder() -> KaswayClientBuilder {
        KaswayClientBuilder::default()
    }

    pub fn new(base_url: impl Into<String>) -> Self {
        Self::builder().base_url(base_url).build()
    }

    pub fn build_url(
        &self,
        path: &str,
        query: Option<&[(&str, &str)]>,
    ) -> Result<Url, KaswayError> {
        let normalized_path = if path.starts_with('/') {
            path.to_string()
        } else {
            format!("/{path}")
        };
        let mut url = Url::parse(&format!("{}{}", self.base_url, normalized_path))?;
        if let Some(params) = query {
            let mut pairs = url.query_pairs_mut();
            let mut added = false;
            for (k, v) in params {
                if !v.is_empty() {
                    pairs.append_pair(k, v);
                    added = true;
                }
            }
            drop(pairs);
            if !added {
                url.set_query(None);
            }
        }
        Ok(url)
    }

    pub async fn request(
        &self,
        method: &str,
        path: &str,
        query: Option<&[(&str, &str)]>,
        body: Option<&Value>,
    ) -> Result<Value, KaswayError> {
        let url = self.build_url(path, query)?;
        let parsed_method = Method::from_bytes(method.as_bytes()).unwrap_or(Method::GET);
        let mut req = self.http.request(parsed_method, url).header("Accept", "application/json");

        if let Some(token) = &self.bearer_token {
            req = req.bearer_auth(token);
        }
        if let Some(token) = &self.internal_token {
            req = req.header("x-internal-api-token", token);
        }
        if let Some(payload) = body {
            req = req.json(payload);
        }

        let resp = req.send().await?;
        let status = resp.status();
        let raw_body = resp.text().await?;

        if !status.is_success() {
            let mut message = format!("Kasway API error ({})", status.as_u16());
            let mut code = None;
            if let Ok(parsed) = serde_json::from_str::<Value>(&raw_body) {
                if let Some(m) = parsed.get("message").and_then(Value::as_str)
                    && !m.is_empty()
                {
                    message = m.to_string();
                }
                if let Some(c) = parsed.get("code").and_then(Value::as_str)
                    && !c.is_empty()
                {
                    code = Some(c.to_string());
                }
            } else {
                let trimmed = raw_body.trim();
                if !trimmed.is_empty() {
                    message = trimmed.chars().take(200).collect();
                }
            }
            return Err(KaswayError::Api {
                status: status.as_u16(),
                message,
                code,
                raw_body,
            });
        }

        if status.as_u16() == 204 || raw_body.trim().is_empty() {
            return Ok(Value::Null);
        }
        Ok(serde_json::from_str(&raw_body)?)
    }
}

pub fn encode_path_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

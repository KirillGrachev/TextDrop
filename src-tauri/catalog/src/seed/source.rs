//! HTTP client for the source: the browse page and the tag dictionary (WP REST).
//!
//! The REST API does not expose art bodies (`content.rendered = null`, ACF is
//! empty), so content comes from the `/browse/` markup while the tag
//! dictionary comes from REST: it carries the stable ids used in `data-terms`.
//!
//! Hardening applied to every request:
//! - one shared client, so connections and the TLS session are reused;
//! - separate connect and total timeouts;
//! - a hard byte cap while streaming the body, because `response.text()`
//!   would buffer whatever the remote side decides to send;
//! - bounded retries with exponential backoff for transient failures only;
//! - tag pagination, because `per_page=100` silently truncated the dictionary
//!   as soon as the source grew past 100 tags.

use std::sync::OnceLock;
use std::time::Duration;

use serde_json::Value;

use crate::error::AppError;

/// Browse page: every card of the source catalog.
const BROWSE_URL: &str = "https://valoranttextart.com/browse/";
/// Tag dictionary of the `textart` custom post type: id, name, work count.
const TAGS_URL: &str = "https://valoranttextart.com/wp-json/wp/v2/textart-tag";

/// Honest user agent: the authors permit parsing of the public listing, and
/// the site should still be able to see who is asking.
const USER_AGENT: &str = concat!("TextDrop/", env!("CARGO_PKG_VERSION"), " (desktop seed)");

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Browse page cap. The observed page is ~300 KiB; 8 MiB is generous headroom
/// and still bounded.
const MAX_BROWSE_BYTES: usize = 8 * 1024 * 1024;
/// Tag dictionary page cap.
const MAX_TAGS_BYTES: usize = 1024 * 1024;
/// Total attempts per request (first try plus two retries).
const MAX_ATTEMPTS: u32 = 3;
const BACKOFF_BASE: Duration = Duration::from_millis(500);
/// WP REST page size and the number of pages we are willing to walk.
const TAGS_PER_PAGE: u32 = 100;
const MAX_TAG_PAGES: u32 = 20;

/// A tag as published by the source: id, name, number of works.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceTag {
    pub id: i64,
    pub name: String,
    pub count: i64,
}

/// Shared client. Building it once keeps the connection pool and the rustls
/// session cache alive across the browse and tag requests.
fn client() -> Result<&'static reqwest::Client, AppError> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .user_agent(USER_AGENT)
                .connect_timeout(CONNECT_TIMEOUT)
                .timeout(REQUEST_TIMEOUT)
                .build()
                .map_err(|e| e.to_string())
        })
        .as_ref()
        .map_err(|e| AppError::SeedNetwork(format!("cannot build HTTP client: {e}")))
}

/// A failure plus whether retrying it could plausibly help.
struct FetchError {
    error: AppError,
    retryable: bool,
}

impl FetchError {
    fn permanent(error: AppError) -> Self {
        Self {
            error,
            retryable: false,
        }
    }

    fn transient(error: AppError) -> Self {
        Self {
            error,
            retryable: true,
        }
    }
}

/// The browse page HTML.
pub async fn fetch_browse() -> Result<String, AppError> {
    let bytes = fetch_with_retry(BROWSE_URL, &[], MAX_BROWSE_BYTES).await?;
    String::from_utf8(bytes)
        .map_err(|e| AppError::SeedParse(format!("browse page is not valid UTF-8: {e}")))
}

/// The full tag dictionary, walking WP REST pagination.
///
/// An empty dictionary is a parse error rather than a quiet zero: cards would
/// lose their categories and the catalog would silently degrade.
pub async fn fetch_tags() -> Result<Vec<SourceTag>, AppError> {
    let mut tags: Vec<SourceTag> = Vec::new();
    for page in 1..=MAX_TAG_PAGES {
        let per_page = TAGS_PER_PAGE.to_string();
        let page_param = page.to_string();
        let bytes = fetch_with_retry(
            TAGS_URL,
            &[
                ("per_page", per_page.as_str()),
                ("page", page_param.as_str()),
            ],
            MAX_TAGS_BYTES,
        )
        .await?;
        let payload: Value = serde_json::from_slice(&bytes)
            .map_err(|e| AppError::SeedParse(format!("tag JSON is not readable: {e}")))?;
        let items = payload
            .as_array()
            .ok_or_else(|| AppError::SeedParse("tag REST did not return an array".to_string()))?;
        let received = items.len();
        tags.extend(parse_tags(items));
        if received < TAGS_PER_PAGE as usize {
            break;
        }
        if page == MAX_TAG_PAGES {
            tracing::warn!("tag dictionary hit the {MAX_TAG_PAGES}-page cap; it may be incomplete");
        }
    }
    if tags.is_empty() {
        return Err(AppError::SeedParse(
            "source tag dictionary is empty".to_string(),
        ));
    }
    Ok(tags)
}

/// Map raw REST items to tags, skipping entries without a usable id or name.
fn parse_tags(items: &[Value]) -> Vec<SourceTag> {
    let mut tags = Vec::with_capacity(items.len());
    for item in items {
        let id = item.get("id").and_then(Value::as_i64);
        let name = item
            .get("name")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|name| !name.is_empty());
        let count = item
            .get("count")
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0);
        match (id, name) {
            (Some(id), Some(name)) => tags.push(SourceTag {
                id,
                name: name.to_string(),
                count,
            }),
            _ => tracing::warn!("source tag without id or name skipped: {item}"),
        }
    }
    tags
}

/// GET with bounded retries. Only transient failures are retried; a 404 or a
/// malformed body will not fix itself and must surface immediately.
async fn fetch_with_retry(
    url: &str,
    query: &[(&str, &str)],
    max_bytes: usize,
) -> Result<Vec<u8>, AppError> {
    let mut attempt: u32 = 1;
    loop {
        match fetch_once(url, query, max_bytes).await {
            Ok(bytes) => return Ok(bytes),
            Err(failure) => {
                if !failure.retryable || attempt >= MAX_ATTEMPTS {
                    return Err(failure.error);
                }
                let delay = BACKOFF_BASE * 2u32.saturating_pow(attempt - 1);
                tracing::warn!(
                    "source request failed (attempt {attempt}/{MAX_ATTEMPTS}), retrying in {}ms: {}",
                    delay.as_millis(),
                    failure.error
                );
                tokio::time::sleep(delay).await;
                attempt += 1;
            }
        }
    }
}

/// One GET, streaming the body under a hard byte cap.
async fn fetch_once(
    url: &str,
    query: &[(&str, &str)],
    max_bytes: usize,
) -> Result<Vec<u8>, FetchError> {
    let mut response = client()
        .map_err(FetchError::permanent)?
        .get(url)
        .query(query)
        .send()
        .await
        .map_err(|e| {
            let retryable = e.is_connect() || e.is_timeout() || e.is_request();
            let error = AppError::SeedNetwork(format!("source did not answer: {e}"));
            FetchError { error, retryable }
        })?;

    let status = response.status();
    if !status.is_success() {
        let error = AppError::SeedNetwork(format!("source answered with status {status}"));
        // 429 and 5xx are worth another attempt; 4xx (other than 429) are not.
        return Err(
            if status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
                FetchError::transient(error)
            } else {
                FetchError::permanent(error)
            },
        );
    }

    if let Some(length) = response.content_length() {
        if length as usize > max_bytes {
            return Err(FetchError::permanent(AppError::SeedParse(format!(
                "source body declares {length} bytes, over the {max_bytes}-byte cap"
            ))));
        }
    }

    let mut body: Vec<u8> = Vec::new();
    loop {
        let chunk = response.chunk().await.map_err(|e| {
            FetchError::transient(AppError::SeedNetwork(format!(
                "source body is not readable: {e}"
            )))
        })?;
        let Some(chunk) = chunk else { break };
        if body.len() + chunk.len() > max_bytes {
            return Err(FetchError::permanent(AppError::SeedParse(format!(
                "source body exceeds the {max_bytes}-byte cap"
            ))));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tags_without_id_or_name_are_skipped() {
        let items = vec![
            json!({ "id": 7, "name": " NSFW ", "count": 12 }),
            json!({ "id": 8, "name": "   " }),
            json!({ "name": "no id" }),
            json!({ "id": 9 }),
        ];
        let tags = parse_tags(&items);
        assert_eq!(
            tags,
            vec![SourceTag {
                id: 7,
                name: "NSFW".to_string(),
                count: 12
            }]
        );
    }

    #[test]
    fn negative_tag_count_is_clamped() {
        let tags = parse_tags(&[json!({ "id": 1, "name": "Korea", "count": -5 })]);
        assert_eq!(tags[0].count, 0);
    }

    #[test]
    fn missing_count_defaults_to_zero() {
        let tags = parse_tags(&[json!({ "id": 1, "name": "Korea" })]);
        assert_eq!(tags[0].count, 0);
    }

    #[test]
    fn retry_budget_is_bounded() {
        assert_eq!(MAX_ATTEMPTS, 3);
        // Backoff for attempts 1 and 2 stays well inside the request timeout.
        let total: Duration = (1..MAX_ATTEMPTS)
            .map(|attempt| BACKOFF_BASE * 2u32.saturating_pow(attempt - 1))
            .sum();
        assert!(total < REQUEST_TIMEOUT);
    }
}

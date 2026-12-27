//! What a list request says about its batch: the `limit` query parameter and
//! the `List-Cursor` header (spec 0017, ADR 0001).
use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
};
use kernel::{Continuation, PageLimit};
use serde::Serialize;

use crate::ApiError;

/// Request header holding the `next` of the previous answer. A header keeps
/// the names in the key out of access logs.
pub(crate) const CONTINUATION_HEADER: &str = "list-cursor";

/// One batch as every list answers it.
#[derive(Serialize)]
pub(crate) struct PageResponse<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

impl<T> PageResponse<T> {
    pub(crate) fn new<U>(page: kernel::Page<U>, convert: impl FnMut(U) -> T) -> Self {
        let page = page.map(convert);
        Self {
            items: page.items,
            next: page.next.map(|next| next.encode()),
        }
    }
}

/// One batch of a list whose answer also counts every item.
#[derive(Serialize)]
pub(crate) struct CountedPageResponse<T> {
    #[serde(flatten)]
    pub page: PageResponse<T>,
    pub total: usize,
}

/// The continuation a list request carries, if any.
pub(crate) struct ListContinuation(pub Option<Continuation>);

impl<S> FromRequestParts<S> for ListContinuation
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let Some(value) = parts.headers.get(CONTINUATION_HEADER) else {
            return Ok(Self(None));
        };
        value
            .to_str()
            .ok()
            .and_then(|text| Continuation::parse(text).ok())
            .map(|continuation| Self(Some(continuation)))
            .ok_or(ApiError::StatusCode(StatusCode::BAD_REQUEST))
    }
}

/// The query of a list that takes no filter.
#[derive(serde::Deserialize)]
pub(crate) struct ListParameters {
    pub limit: Option<usize>,
}

/// The batch size a `limit` parameter asks for; refused outside 1..=100.
pub(crate) fn page_limit(requested: Option<usize>, default: usize) -> Result<PageLimit, ApiError> {
    PageLimit::new(requested.unwrap_or(default))
        .ok_or(ApiError::StatusCode(StatusCode::BAD_REQUEST))
}

#[cfg(test)]
#[path = "page_request.tests.rs"]
mod tests;

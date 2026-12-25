//! Card-sized copies of cover images. A list asks for `?size=card`; the handler
//! behind the route still does its own access check and answers with the stored
//! original, which is shrunk here on the way out. Copies live in memory only,
//! keyed by the original's content, so a replaced cover is never served stale
//! and nothing on disk needs converting or cleaning up.

use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    io::Cursor,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use axum::{
    body::{to_bytes, Body, Bytes},
    extract::{Request, State},
    http::{header, HeaderValue, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use tokio::sync::Semaphore;

use crate::image_normalization::{normalize_blocking, ImageSpec};

const CARD_QUERY: &str = "size=card";
/// The longer side of a copy. A program card (192 CSS px wide, 3:4) gets two
/// picture pixels for each CSS pixel. An article card is wider (256 px, the full
/// width on a phone) and looks softer on a sharp screen: accepted, because a
/// fast list matters more and the article page shows the original.
const CARD_IMAGE: ImageSpec = ImageSpec {
    maximum_dimension: 512,
    maximum_output_bytes: 512 * 1024,
    square: false,
};
const MAX_SOURCE_BYTES: usize = 16 * 1024 * 1024;
/// Room for well over a thousand cover cards of about 40 KB.
const MAX_CACHED_BYTES: usize = 64 * 1024 * 1024;
/// Its own limit: the upload normalizer refuses when busy, a card must wait.
const CONCURRENT_SHRINKS: usize = 2;

#[derive(Default)]
struct Cache {
    cards: HashMap<u64, Bytes>,
    bytes: usize,
}

#[derive(Clone)]
pub struct CardImages {
    cache: Arc<Mutex<Cache>>,
    hasher: RandomState,
    shrinks: Arc<Semaphore>,
}

impl Default for CardImages {
    fn default() -> Self {
        Self {
            cache: Arc::default(),
            hasher: RandomState::new(),
            shrinks: Arc::new(Semaphore::new(CONCURRENT_SHRINKS)),
        }
    }
}

impl CardImages {
    /// `None` when the original is already card-sized or cannot be shrunk.
    async fn card_for(&self, original: Bytes) -> Option<Bytes> {
        let key = self.hasher.hash_one(&original);
        if let Some(card) = self.cached(key) {
            return Some(card);
        }
        let permit = self.shrinks.clone().acquire_owned().await.ok()?;
        // Another request may have made it while this one waited.
        if let Some(card) = self.cached(key) {
            return Some(card);
        }
        let cards = self.clone();
        // The worker stores the copy itself: it outlives a reader who leaves.
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let card = shrink(&original)?;
            cards.keep(key, card.clone());
            Some(card)
        })
        .await
        .ok()?
    }

    fn cached(&self, key: u64) -> Option<Bytes> {
        self.cache().cards.get(&key).cloned()
    }

    fn keep(&self, key: u64, card: Bytes) {
        let mut cache = self.cache();
        // ponytail: start over when full; an LRU only if covers outgrow the cap.
        if cache.bytes + card.len() > MAX_CACHED_BYTES {
            *cache = Cache::default();
        }
        let added = card.len();
        if cache.cards.insert(key, card).is_none() {
            cache.bytes += added;
        }
    }

    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn shrink(original: &[u8]) -> Option<Bytes> {
    let (width, height) = image::ImageReader::new(Cursor::new(original))
        .with_guessed_format()
        .ok()?
        .into_dimensions()
        .ok()?;
    if width.max(height) <= CARD_IMAGE.maximum_dimension {
        return None;
    }
    normalize_blocking(original, CARD_IMAGE)
        .ok()
        .map(Bytes::from)
}

fn wants_card(request: &Request) -> bool {
    request.method() == Method::GET
        && request
            .uri()
            .query()
            .is_some_and(|query| query.split('&').any(|pair| pair == CARD_QUERY))
}

fn is_whole_image(response: &Response) -> bool {
    response.status() == StatusCode::OK
        && response
            .headers()
            .get(header::CONTENT_TYPE)
            .is_some_and(|value| value.as_bytes().starts_with(b"image/"))
}

pub async fn shrink_for_cards(
    State(cards): State<CardImages>,
    request: Request,
    next: Next,
) -> Response {
    let wanted = wants_card(&request);
    let response = next.run(request).await;
    if !wanted || !is_whole_image(&response) {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(original) = to_bytes(body, MAX_SOURCE_BYTES).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(card) = cards.card_for(original.clone()).await else {
        return Response::from_parts(parts, Body::from(original));
    };
    parts
        .headers
        .insert(header::CONTENT_TYPE, HeaderValue::from_static("image/webp"));
    parts.headers.remove(header::CONTENT_LENGTH);
    parts.headers.remove(header::ACCEPT_RANGES);
    Response::from_parts(parts, Body::from(card))
}

#[cfg(test)]
#[path = "card_images.tests.rs"]
mod tests;

//! Bounded lists (spec 0017): every module answers a growing list with one
//! batch and a continuation.

mod continuation;
mod invalid_continuation;
// The topic's main type is named after the topic, as in `actor`.
#[allow(clippy::module_inception)]
mod page;
mod page_limit;

pub use continuation::Continuation;
pub use invalid_continuation::InvalidContinuation;
pub use page::Page;
pub use page_limit::PageLimit;

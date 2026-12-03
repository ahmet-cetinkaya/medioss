//! Articles presentation: HTTP routes for categories, articles, and media.

pub mod extractors;
pub mod handlers;
pub mod router;
pub mod support;
pub use router::{articles_router, ArticlesDependencies, SharedDependencies};

#[cfg(test)]
mod test_support;

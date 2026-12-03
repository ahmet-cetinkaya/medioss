use crate::ApplicationError;

/// Executes one query (read-only, display-shaped). Each use case implements
/// this once, for its own `<Name>Query`.
#[async_trait::async_trait]
pub trait QueryHandler<Q>: Send + Sync {
    type Output;

    async fn handle(&self, query: Q) -> Result<Self::Output, ApplicationError>;
}

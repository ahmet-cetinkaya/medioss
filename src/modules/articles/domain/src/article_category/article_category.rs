use crate::error::DomainError;
use crate::text::valid_category_name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleCategory {
    pub id: i64,
    pub name: String,
}

impl ArticleCategory {
    pub fn new(id: i64, name: &str) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            name: valid_category_name(name)?,
        })
    }
}

#[cfg(test)]
#[path = "article_category.tests.rs"]
mod tests;

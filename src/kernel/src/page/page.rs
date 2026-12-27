use super::{Continuation, PageLimit};

/// One batch of a list. `next` is present exactly when more items follow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next: Option<Continuation>,
}

impl<T> Page<T> {
    /// Cuts the first batch out of `remaining`, which already starts after
    /// the caller's continuation and holds only what the caller may see.
    pub fn take(
        remaining: impl IntoIterator<Item = T>,
        limit: PageLimit,
        key_of: impl FnOnce(&T) -> Continuation,
    ) -> Self {
        let mut rest = remaining.into_iter();
        let items: Vec<T> = rest.by_ref().take(limit.get()).collect();
        let next = rest.next().and_then(|_| items.last().map(key_of));
        Self { items, next }
    }

    pub fn map<U>(self, convert: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(convert).collect(),
            next: self.next,
        }
    }
}

#[cfg(test)]
#[path = "page.tests.rs"]
mod tests;

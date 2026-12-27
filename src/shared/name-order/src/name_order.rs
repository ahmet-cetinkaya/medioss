use std::cmp::Ordering;
use std::sync::OnceLock;

use icu_collator::options::{CollatorOptions, Strength};
use icu_collator::{Collator, CollatorBorrowed};
use icu_locale::locale;

fn collator() -> &'static CollatorBorrowed<'static> {
    static COLLATOR: OnceLock<CollatorBorrowed<'static>> = OnceLock::new();
    COLLATOR.get_or_init(|| {
        let mut options = CollatorOptions::default();
        // Tertiary: letters first, then accents, then case ("ada" before "Ada").
        options.strength = Some(Strength::Tertiary);
        Collator::try_new(locale!("tr").into(), options)
            .expect("the Turkish collation data is compiled in")
    })
}

/// Orders two names for display. Equal-looking names compare equal, so the
/// caller breaks the tie, normally by id.
pub fn compare_names(left: &str, right: &str) -> Ordering {
    collator().compare(left, right)
}

/// Sorts `items` by the name `name_of` returns, then by `id_of`, so the
/// order is stable when two names are alike.
pub fn sort_by_name<T, I: Ord>(
    items: &mut [T],
    name_of: impl Fn(&T) -> &str,
    id_of: impl Fn(&T) -> I,
) {
    items.sort_by(|left, right| {
        compare_names(name_of(left), name_of(right)).then_with(|| id_of(left).cmp(&id_of(right)))
    });
}

/// Index of the first item of a [`sort_by_name`]-ordered slice that comes
/// after the key `(name, id)`, whether or not the keyed item is still there.
pub fn first_after_name<T, I: Ord>(
    sorted: &[T],
    name: &str,
    id: &I,
    name_of: impl Fn(&T) -> &str,
    id_of: impl Fn(&T) -> I,
) -> usize {
    sorted.partition_point(|item| {
        compare_names(name_of(item), name)
            .then_with(|| id_of(item).cmp(id))
            .is_le()
    })
}

#[cfg(test)]
#[path = "name_order.tests.rs"]
mod tests;

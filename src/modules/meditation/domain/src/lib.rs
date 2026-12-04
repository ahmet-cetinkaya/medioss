//! Meditation domain: entities and invariants (ARCHITECTURE.md module pattern).
pub mod meditation;
pub mod tag;

pub use meditation::{Meditation, MeditationError, MAX_DESCRIPTION_LENGTH, STORED_CONTENT_TYPE};
pub use tag::{TagName, TagNameError, MAX_TAGS_PER_MEDITATION, MAX_TAG_NAME_LENGTH};

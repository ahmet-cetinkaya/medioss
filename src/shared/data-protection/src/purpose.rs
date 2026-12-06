#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    MoodNote,
    PracticeNote,
    MixName,
    Avatar,
    Key,
    KeyCheck,
}

impl Purpose {
    pub fn as_str(&self) -> &'static str {
        match self {
            Purpose::MoodNote => "mood.note",
            Purpose::PracticeNote => "practice.note",
            Purpose::MixName => "mix.name",
            Purpose::Avatar => "avatar",
            Purpose::Key => "key",
            Purpose::KeyCheck => "keycheck",
        }
    }
}

#[cfg(test)]
#[path = "purpose.tests.rs"]
mod tests;

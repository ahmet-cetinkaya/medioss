//! The database columns that hold protected user text.

use data_protection::Purpose;

pub struct ProtectedColumn {
    pub table: &'static str,
    pub column: &'static str,
    pub purpose: Purpose,
}

pub const PROTECTED_COLUMNS: [ProtectedColumn; 3] = [
    ProtectedColumn {
        table: "mood_tracker_entries",
        column: "note",
        purpose: Purpose::MoodNote,
    },
    ProtectedColumn {
        table: "meditation_notes",
        column: "text",
        purpose: Purpose::PracticeNote,
    },
    ProtectedColumn {
        table: "soundscape_mixes",
        column: "name",
        purpose: Purpose::MixName,
    },
];

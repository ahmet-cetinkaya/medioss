use chrono::Utc;

use super::*;
use crate::ports::Program;

fn program() -> Program {
    Program {
        id: 7,
        title: "Işık".to_owned(),
        folder: "isik-7".to_owned(),
        description: None,
        cover_storage_key: None,
        category_id: Some(3),
        created_at: Utc::now(),
    }
}

#[test]
fn a_position_round_trips_with_and_without_its_category() {
    for category in [None, Some(("Uyku", 3))] {
        let cursor = ProgramCursor::parse(&ProgramCursor::of(&program(), category))
            .expect("own text parses");

        assert_eq!((cursor.title.as_str(), cursor.id), ("Işık", 7));
        assert_eq!(
            cursor.category,
            category.map(|(name, id)| (name.to_owned(), id))
        );
    }
}

#[test]
fn an_id_that_is_not_a_number_is_refused() {
    for fields in [["", "", "Işık", "x"], ["Uyku", "x", "Işık", "7"]] {
        let continuation = Continuation::new(fields.map(str::to_owned));

        assert_eq!(
            ProgramCursor::parse(&continuation),
            Err(InvalidContinuation)
        );
    }
}

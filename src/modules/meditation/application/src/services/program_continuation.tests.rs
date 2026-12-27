use chrono::Utc;

use super::program_continuation;
use crate::ports::Program;

#[test]
fn it_holds_the_title_and_id_without_a_category() {
    let program = Program {
        id: 7,
        title: "Işık".to_owned(),
        folder: "isik-7".to_owned(),
        description: None,
        cover_storage_key: None,
        category_id: Some(3),
        created_at: Utc::now(),
    };

    assert_eq!(
        program_continuation(&program).fields::<4>(),
        Ok(["", "", "Işık", "7"])
    );
}

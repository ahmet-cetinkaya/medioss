use super::*;

fn command(tag_ids: Vec<i64>) -> SetMeditationTagsCommand {
    SetMeditationTagsCommand {
        meditation_id: 1,
        tag_ids,
    }
}

#[test]
fn repeats_count_once_and_ten_is_allowed() {
    let validator = SetMeditationTagsCommandValidator;
    assert_eq!(
        validator.validate(&command(vec![3, 3, 4])).unwrap(),
        vec![3, 4]
    );
    assert!(validator.validate(&command((1..=10).collect())).is_ok());
}

#[test]
fn eleven_distinct_tags_are_refused() {
    assert_eq!(
        SetMeditationTagsCommandValidator
            .validate(&command((1..=11).collect()))
            .unwrap_err(),
        ApplicationError::InvalidInput("a meditation can have at most 10 tags")
    );
}

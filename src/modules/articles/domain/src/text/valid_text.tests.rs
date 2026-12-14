use super::*;

#[test]
fn category_name_accepts_trimmed_and_turkish() {
    assert_eq!(
        valid_category_name("  Uyku Rehberi "),
        Ok("Uyku Rehberi".to_owned())
    );
    let turkish = "İ".repeat(MAX_CATEGORY_NAME_LENGTH);
    assert_eq!(valid_category_name(&turkish), Ok(turkish.clone()));
}

#[test]
fn category_name_rejects_empty_and_too_long() {
    assert_eq!(
        valid_category_name("   "),
        Err(DomainError::InvalidCategoryName)
    );
    let too_long = "a".repeat(MAX_CATEGORY_NAME_LENGTH + 1);
    assert_eq!(
        valid_category_name(&too_long),
        Err(DomainError::InvalidCategoryName)
    );
}

#[test]
fn title_cap_counts_chars_not_bytes() {
    // 200 two-byte chars = 400 bytes; the cap is on characters (spec edge case).
    let title = "é".repeat(MAX_TITLE_LENGTH);
    assert_eq!(valid_title(&title), Ok(title.clone()));
    let over = "b".repeat(MAX_TITLE_LENGTH + 1);
    assert_eq!(valid_title(&over), Err(DomainError::InvalidTitle));
    assert_eq!(valid_title(""), Err(DomainError::InvalidTitle));
}

#[test]
fn body_allows_empty_and_media_only() {
    assert_eq!(valid_body(""), Ok(String::new()));
    assert_eq!(valid_body("   "), Ok(String::new()));
    assert_eq!(
        valid_body("![](media://7)"),
        Ok("![](media://7)".to_owned())
    );
    let over = "x".repeat(MAX_BODY_LENGTH + 1);
    assert_eq!(valid_body(&over), Err(DomainError::InvalidBody));
}

#[test]
fn description_allows_empty_trims_and_caps_at_300_chars() {
    assert_eq!(valid_description(""), Ok(String::new()));
    assert_eq!(valid_description("   "), Ok(String::new()));
    assert_eq!(
        valid_description("  Short summary  "),
        Ok("Short summary".to_owned())
    );
    let ok_desc = "é".repeat(MAX_DESCRIPTION_LENGTH);
    assert_eq!(valid_description(&ok_desc), Ok(ok_desc.clone()));
    let over = "x".repeat(MAX_DESCRIPTION_LENGTH + 1);
    assert_eq!(
        valid_description(&over),
        Err(DomainError::InvalidDescription)
    );
}

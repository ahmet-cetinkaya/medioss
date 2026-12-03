use super::*;

#[test]
fn new_validates_name_and_keeps_id() {
    let category = ArticleCategory::new(3, "  Nefes Egzersizleri ").unwrap();
    assert_eq!(category.id, 3);
    assert_eq!(category.name, "Nefes Egzersizleri");
    assert!(ArticleCategory::new(3, "").is_err());
}

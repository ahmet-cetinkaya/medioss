use super::*;

fn sorted(names: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    owned.sort_by(|left, right| compare_names(left, right));
    owned
}

#[test]
fn turkish_letters_follow_the_turkish_alphabet() {
    assert_eq!(
        sorted(&[
            "zeki", "şiir", "sakin", "çay", "cam", "ğ", "gül", "ağaç", "ılık", "iyi", "öz", "ok",
            "üzüm", "uyku"
        ]),
        [
            "ağaç", "cam", "çay", "gül", "ğ", "ılık", "iyi", "ok", "öz", "sakin", "şiir", "uyku",
            "üzüm", "zeki"
        ]
    );
}

#[test]
fn dotted_and_dotless_capitals_sort_with_their_lower_case_letters() {
    assert_eq!(
        sorted(&["Işık", "İyi", "ılık", "izin"]),
        ["ılık", "Işık", "İyi", "izin"]
    );
}

#[test]
fn case_does_not_move_a_name_away_from_its_letters() {
    assert_eq!(
        sorted(&["breathe", "Calm", "anchor", "Deep"]),
        ["anchor", "breathe", "Calm", "Deep"]
    );
}

#[test]
fn a_name_in_two_cases_is_ordered_the_same_way_every_time() {
    assert_eq!(compare_names("ada", "Ada"), Ordering::Less);
    assert_eq!(compare_names("Ada", "ada"), Ordering::Greater);
}

#[test]
fn equal_names_fall_back_to_the_id() {
    let mut items = vec![(3, "Calm"), (1, "Calm"), (2, "Ada")];
    sort_by_name(&mut items, |item| item.1, |item| item.0);
    assert_eq!(items, [(2, "Ada"), (1, "Calm"), (3, "Calm")]);
}

#[test]
fn the_next_item_after_a_key_is_found_in_turkish_and_id_order() {
    let items = [(2, "cam"), (1, "çay"), (3, "çay"), (4, "dere")];
    let after =
        |name: &str, id: i32| first_after_name(&items, name, &id, |item| item.1, |item| item.0);

    assert_eq!(after("cam", 2), 1);
    assert_eq!(after("çay", 1), 2);
    assert_eq!(after("çay", 3), 3);
    assert_eq!(after("dere", 4), 4);
}

#[test]
fn a_key_whose_item_is_gone_still_has_its_place() {
    let items = [(2, "cam"), (4, "dere")];

    let next = first_after_name(&items, "çay", &1, |item| item.1, |item| item.0);

    assert_eq!(next, 1);
}

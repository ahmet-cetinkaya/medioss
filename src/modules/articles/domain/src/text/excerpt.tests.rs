use super::*;

#[test]
fn a_short_body_is_returned_as_plain_text() {
    assert_eq!(excerpt("A calm start."), "A calm start.");
}

#[test]
fn markdown_marks_headings_and_link_targets_are_removed() {
    let body = "# Sleep well\n\nTry **slow** breathing, _gently_, and read [the guide](https://example.test/guide).";
    assert_eq!(
        excerpt(body),
        "Sleep well Try slow breathing, gently, and read the guide."
    );
}

#[test]
fn embeds_code_blocks_and_html_are_skipped() {
    let body = "![](media://3)\n\n```\nlet hidden = 1;\n```\n\n<video src=\"x\"></video>Real text here.\n![alt](media://4)";
    assert_eq!(excerpt(body), "Real text here.");
}

#[test]
fn list_and_quote_markers_are_dropped() {
    assert_eq!(excerpt("> Quote\n- First\n- Second"), "Quote First Second");
}

#[test]
fn a_long_body_is_cut_at_a_word_with_an_ellipsis() {
    let body = "word ".repeat(100);
    let short = excerpt(&body);
    assert!(short.chars().count() <= MAX_EXCERPT_LENGTH);
    assert!(short.ends_with("word…"));
}

#[test]
fn turkish_letters_survive_the_cut() {
    let body = "çalışma ".repeat(60);
    let short = excerpt(&body);
    assert!(short.chars().count() <= MAX_EXCERPT_LENGTH);
    assert!(short.ends_with("çalışma…"));
}

#[test]
fn an_empty_or_embed_only_body_has_no_excerpt() {
    assert_eq!(excerpt(""), "");
    assert_eq!(excerpt("![](media://1)\n![](media://2)"), "");
}

#[test]
fn table_rows_and_separators_are_skipped() {
    let body = "Start small.\n\n| Day | Minutes |\n|---|---|\n| Mon | 5 |\n\nThen build up.";
    assert_eq!(excerpt(body), "Start small. Then build up.");
}

#[test]
fn a_separator_row_without_outer_pipes_is_skipped() {
    assert_eq!(excerpt("Intro.\n--- | :---:"), "Intro.");
}

#[test]
fn a_lone_less_than_sign_keeps_the_rest_of_the_line() {
    assert_eq!(
        excerpt("Breathe when a < b and rest."),
        "Breathe when a < b and rest."
    );
}

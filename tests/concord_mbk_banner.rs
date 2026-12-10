use maelstrom_concord::concord::mbk::banner::{
    AllianceBannerError, alliance_banner, alliance_banner_with_authors,
    alliance_banner_with_contrib,
};

#[test]
fn plain_banner_renders_art_and_cartouche_without_optional_rows() {
    let rendered = alliance_banner("Ab9", "1.0", "Comment", "1990", "5.1")
        .expect("a short alphanumeric tool name should render");

    assert!(
        rendered.contains('@'),
        "digits and letters should render glyph art"
    );
    assert!(
        rendered.contains("Alliance CAD System 5.1,"),
        "cartouche should name the Alliance version"
    );
    assert!(
        rendered.contains("ab9 1.0\n"),
        "tool name should be lowercased in the cartouche"
    );
    assert!(
        rendered.contains("Copyright (c) 1990-"),
        "copyright should start at the requested year"
    );
    assert!(
        !rendered.contains("Author(s):") && !rendered.contains("Contributor(s):"),
        "optional rows should be omitted"
    );
}

#[test]
fn empty_tool_name_renders_no_art_rows() {
    let rendered = alliance_banner("", "1", "Comment", "2000", "5.1")
        .expect("an empty tool name has no glyphs to reject");

    let centered_comment = format!("{}Comment", " ".repeat((81 - "Comment".len()) / 2));
    assert!(
        rendered.starts_with(&format!("\n\n{centered_comment}\n\n")),
        "empty art should precede the centered comment without glyph rows"
    );
}

#[test]
fn authors_wrapper_adds_author_row_only() {
    let rendered = alliance_banner_with_authors("A", "1", "Comment", "2000", "5.1", "Ada")
        .expect("short author text should fit");

    assert!(
        rendered.contains("Author(s):"),
        "author row should be present"
    );
    assert!(
        rendered.contains("Ada\n"),
        "author value should be rendered"
    );
    assert!(
        !rendered.contains("Contributor(s):"),
        "contributor row should be absent"
    );
}

#[test]
fn contributor_only_banner_omits_author_row() {
    let rendered =
        alliance_banner_with_contrib("A", "1", "Comment", "2000", "5.1", None, Some("Grace"))
            .expect("short contributor text should fit");

    assert!(
        rendered.contains("Contributor(s):"),
        "contributor row should be present"
    );
    assert!(
        !rendered.contains("Author(s):"),
        "author row should be absent"
    );
}

#[test]
fn invalid_tool_character_is_reported_with_its_message() {
    let error = alliance_banner("chip-1", "1", "Comment", "2000", "5.1")
        .expect_err("a hyphen is outside the banner alphabet");

    assert_eq!(error, AllianceBannerError::InvalidToolCharacter('-'));
    assert_eq!(
        error.to_string(),
        "alliancebanner: Error: Character out of [0-9A-Za-z] range"
    );
}

#[test]
fn over_wide_art_is_reported_with_its_message() {
    let error = alliance_banner("AAAAAAA", "1", "Comment", "2000", "5.1")
        .expect_err("seven wide glyphs exceed 80 columns");

    assert_eq!(error, AllianceBannerError::BannerTooWide { width: 90 });
    assert_eq!(
        error.to_string(),
        "alliancebanner: Error: Resulting size bigger than 80 columns not allowed"
    );
}

#[test]
fn over_wide_comment_is_reported() {
    let comment = "c".repeat(81);
    let error = alliance_banner("A", "1", &comment, "2000", "5.1")
        .expect_err("an 81-byte comment exceeds the buffer");

    assert_eq!(error, AllianceBannerError::CartoucheTooWide { width: 81 });
    assert_eq!(
        error.to_string(),
        "alliancebanner: Error: Cartouche line is 81 bytes; maximum is 80"
    );
}

#[test]
fn over_wide_cartouche_line_is_reported() {
    let authors = "a".repeat(70);
    let error = alliance_banner_with_authors("A", "1", "Comment", "2000", "5.1", &authors)
        .expect_err("an 81-byte author line exceeds the buffer");

    assert_eq!(error, AllianceBannerError::CartoucheTooWide { width: 81 });
}

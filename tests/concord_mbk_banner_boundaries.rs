use maelstrom_concord::concord::mbk::banner::{
    AllianceBannerError, alliance_banner, alliance_banner_with_contrib,
};

#[test]
fn c_string_prefixes_apply_to_every_public_field() {
    let truncated = alliance_banner_with_contrib(
        "A\0-ignored",
        "1\0ignored",
        "Comment\0ignored",
        "2000\0ignored",
        "5.1\0ignored",
        Some("Ada\0ignored"),
        Some("Grace\0ignored"),
    )
    .expect("C-string prefixes should render");
    let prefixes = alliance_banner_with_contrib(
        "A",
        "1",
        "Comment",
        "2000",
        "5.1",
        Some("Ada"),
        Some("Grace"),
    )
    .expect("matching prefixes should render");

    assert_eq!(truncated, prefixes);
}

#[test]
fn cartouche_width_limit_counts_bytes_and_accepts_eighty() {
    let comment = "é".repeat(40);
    let rendered =
        alliance_banner("", "1", &comment, "2000", "5.1").expect("an 80-byte comment fits");
    assert!(rendered.contains(&comment));

    let too_wide = format!("{comment}x");
    assert_eq!(
        alliance_banner("", "1", &too_wide, "2000", "5.1"),
        Err(AllianceBannerError::CartoucheTooWide { width: 81 })
    );
}

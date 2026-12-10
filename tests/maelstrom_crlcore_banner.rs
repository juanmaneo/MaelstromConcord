use maelstrom_concord::maelstrom::crlcore::banner::{Banner, BannerError};

fn default_email_line() -> String {
    let email = "alliance-users@asim.lip6.fr";
    format!(
        "\n\n        E-mail:{}{email}\n",
        " ".repeat(56 - email.len())
    )
}

#[test]
fn default_has_empty_fields_eighty_columns_and_canonical_print() {
    let banner = Banner::default();

    assert_eq!(banner.get_name(), "");
    assert_eq!(banner.get_version(), "");
    assert_eq!(banner.get_purpose(), "");
    assert_eq!(banner.get_date(), "");
    assert_eq!(banner.get_authors(), "");
    assert_eq!(banner.get_contributors(), "");
    assert_eq!(banner.get_screen_width(), 80);
    assert_eq!(banner.get_print(), default_email_line());
    assert_eq!(banner.to_string(), banner.get_print());
    assert_eq!(format!("{banner:?}"), banner.get_print());
}

#[test]
fn default_font_renders_the_source_a_glyph_and_centering() {
    let banner = Banner::new("A", "", "", "", "", "").expect("A is in the built-in font");
    let mut expected = String::from("\n");
    let glyph_rows = [
        "      @     ",
        "      @     ",
        "     @@@    ",
        "     @@@    ",
        "    @  @@   ",
        "    @  @@   ",
        "   @    @@  ",
        "   @@@@@@@  ",
        "  @      @@ ",
        "  @      @@ ",
        "@@@@    @@@@",
    ];

    for row in glyph_rows {
        expected.push_str(&" ".repeat(33));
        expected.push_str(row);
        expected.push(' ');
        expected.push('\n');
    }
    expected.push_str("\n        E-mail:");
    expected.push_str(&" ".repeat(56 - "alliance-users@asim.lip6.fr".len()));
    expected.push_str("alliance-users@asim.lip6.fr\n");

    assert_eq!(banner.get_print(), expected);
}

#[test]
fn cartouche_layout_preserves_field_widths_newlines_and_comma_lines() {
    let banner = Banner::new("", "v1", "", "", "Ada,Grace", "Linus,Other")
        .expect("the cartouche fields need no banner glyphs");
    let email = "alliance-users@asim.lip6.fr";
    let expected = format!(
        concat!(
            "\n\n        Coriolis CAD System 1.0,{} v1\n",
            "        Author(s):{}Ada\n",
            "        {}Grace\n",
            "        Contributors(s):{}Linus\n",
            "        {}Other\n",
            "        E-mail:{}{}\n",
        ),
        " ".repeat(36),
        " ".repeat(50),
        " ".repeat(58),
        " ".repeat(42),
        " ".repeat(58),
        " ".repeat(56 - email.len()),
        email,
    );

    assert_eq!(banner.get_print(), expected);
}

#[test]
fn setters_update_getters_and_redraw_the_cached_output() {
    let mut banner = Banner::default();
    let mut previous = banner.get_print().to_owned();

    banner.set_name("tool").expect("tool glyphs are supported");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner.set_version("1.2").expect("version redraws");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner
        .set_purpose("Logic synthesis")
        .expect("purpose fits the screen");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner.set_date("2008").expect("date redraws");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner
        .set_authors("Ada Lovelace,Grace Hopper")
        .expect("author rows redraw");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner
        .set_contributors("Linus Torvalds")
        .expect("contributor row redraws");
    assert_ne!(banner.get_print(), previous);
    previous = banner.get_print().to_owned();

    banner
        .set_screen_width(100)
        .expect("the cartouche fits at 100 columns");
    assert_ne!(banner.get_print(), previous);

    assert_eq!(banner.get_name(), "tool");
    assert_eq!(banner.get_version(), "1.2");
    assert_eq!(banner.get_purpose(), "Logic synthesis");
    assert_eq!(banner.get_date(), "2008");
    assert_eq!(banner.get_authors(), "Ada Lovelace,Grace Hopper");
    assert_eq!(banner.get_contributors(), "Linus Torvalds");
    assert_eq!(banner.get_screen_width(), 100);
    assert!(banner.get_print().contains("Logic synthesis"));
    assert!(banner.get_print().contains("Copyright (c) 2008-"));
    assert!(banner.get_print().contains("Author(s):"));
    assert!(banner.get_print().contains("Contributors(s):"));
}

#[test]
fn narrow_widths_return_typed_errors_without_mutating_the_banner() {
    let mut banner = Banner::default();
    let original_print = banner.get_print().to_owned();

    assert_eq!(
        banner.set_screen_width(63),
        Err(BannerError::ScreenWidthTooNarrow {
            screen_width: 63,
            minimum: 64,
        })
    );
    assert_eq!(banner.get_screen_width(), 80);
    assert_eq!(banner.get_print(), original_print);

    assert_eq!(
        banner.set_purpose(&"p".repeat(81)),
        Err(BannerError::PurposeTooWide {
            width: 81,
            screen_width: 80,
        })
    );
    assert_eq!(banner.get_purpose(), "");
    assert_eq!(banner.get_print(), original_print);

    let mut named = Banner::new("A", "", "", "", "", "").expect("A fits in 80 columns");
    let named_print = named.get_print().to_owned();
    assert_eq!(
        named.set_screen_width(12),
        Err(BannerError::NameTooWide {
            width: 13,
            screen_width: 12,
        })
    );
    assert_eq!(named.get_screen_width(), 80);
    assert_eq!(named.get_print(), named_print);
}

#[test]
fn unsupported_name_glyphs_return_typed_errors_and_leave_setters_unchanged() {
    assert!(matches!(
        Banner::new("tool-name", "", "", "", "", ""),
        Err(BannerError::UnsupportedGlyph('-'))
    ));
    assert!(matches!(
        Banner::new("café", "", "", "", "", ""),
        Err(BannerError::UnsupportedGlyph('é'))
    ));

    let mut banner = Banner::new("tool", "", "", "", "", "").expect("tool is supported");
    let original_print = banner.get_print().to_owned();
    assert_eq!(
        banner.set_name("bad!"),
        Err(BannerError::UnsupportedGlyph('!'))
    );
    assert_eq!(banner.get_name(), "tool");
    assert_eq!(banner.get_print(), original_print);
}

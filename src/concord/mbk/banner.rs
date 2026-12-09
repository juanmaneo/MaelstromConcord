use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "banner_font.rs"]
mod banner_font;

const WINDOW_WIDTH: usize = 81;
const MAX_LINE_WIDTH: usize = WINDOW_WIDTH - 1;

struct BannerDetails<'a> {
    tool: &'a str,
    tool_version: &'a str,
    comment: &'a str,
    copyright_start_year: &'a str,
    alliance_version: &'a str,
    authors: Option<&'a str>,
    contributors: Option<&'a str>,
    year: i32,
}

/// Errors returned while rendering an Alliance banner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AllianceBannerError {
    /// The banner tool name contains a character outside Alliance's ASCII alphanumeric alphabet.
    InvalidToolCharacter(char),
    /// The rendered ASCII-art banner would exceed Alliance's 80-column content limit.
    BannerTooWide { width: usize },
    /// A cartouche line would exceed the 80-byte content limit of Alliance's fixed buffer.
    CartoucheTooWide { width: usize },
}

impl Display for AllianceBannerError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidToolCharacter(_) => {
                formatter.write_str("alliancebanner: Error: Character out of [0-9A-Za-z] range")
            }
            Self::BannerTooWide { .. } => formatter.write_str(
                "alliancebanner: Error: Resulting size bigger than 80 columns not allowed",
            ),
            Self::CartoucheTooWide { width } => write!(
                formatter,
                "alliancebanner: Error: Cartouche line is {width} bytes; maximum is 80",
            ),
        }
    }
}

impl Error for AllianceBannerError {}

/// Renders the standard Alliance ASCII-art banner and cartouche.
///
/// The Oracle writes to stdout and terminates the process for invalid or over-wide input. This
/// Rust equivalent returns the complete text and reports those conditions as errors. Its
/// copyright year uses UTC; Alliance's `ctime` uses the process-local timezone.
pub fn alliance_banner(
    tool: &str,
    tool_version: &str,
    comment: &str,
    copyright_start_year: &str,
    alliance_version: &str,
) -> Result<String, AllianceBannerError> {
    alliance_banner_with_contrib(
        tool,
        tool_version,
        comment,
        copyright_start_year,
        alliance_version,
        None,
        None,
    )
}

/// Renders an Alliance banner with an author line and no contributor line.
pub fn alliance_banner_with_authors(
    tool: &str,
    tool_version: &str,
    comment: &str,
    copyright_start_year: &str,
    alliance_version: &str,
    authors: &str,
) -> Result<String, AllianceBannerError> {
    alliance_banner_with_contrib(
        tool,
        tool_version,
        comment,
        copyright_start_year,
        alliance_version,
        Some(authors),
        None,
    )
}

/// Renders an Alliance banner with optional author and contributor lines.
pub fn alliance_banner_with_contrib(
    tool: &str,
    tool_version: &str,
    comment: &str,
    copyright_start_year: &str,
    alliance_version: &str,
    authors: Option<&str>,
    contributors: Option<&str>,
) -> Result<String, AllianceBannerError> {
    let tool = c_string_prefix(tool);
    let tool_version = c_string_prefix(tool_version);
    let comment = c_string_prefix(comment);
    let copyright_start_year = c_string_prefix(copyright_start_year);
    let alliance_version = c_string_prefix(alliance_version);
    let authors = authors.map(c_string_prefix);
    let contributors = contributors.map(c_string_prefix);

    render_at_year(BannerDetails {
        tool,
        tool_version,
        comment,
        copyright_start_year,
        alliance_version,
        authors,
        contributors,
        year: current_utc_year(),
    })
}

fn c_string_prefix(value: &str) -> &str {
    value.split('\0').next().unwrap_or_default()
}

fn render_at_year(details: BannerDetails<'_>) -> Result<String, AllianceBannerError> {
    let mut output = render_art(details.tool)?;
    output.push_str(&render_cartouche(details)?);
    Ok(output)
}

fn render_art(tool: &str) -> Result<String, AllianceBannerError> {
    let mut glyphs = Vec::with_capacity(tool.len());
    for character in tool.chars() {
        let Some(index) = glyph_index(character) else {
            return Err(AllianceBannerError::InvalidToolCharacter(character));
        };
        glyphs.push(index);
    }

    let width = glyphs
        .iter()
        .enumerate()
        .map(|(index, glyph)| banner_font::FONT[*glyph].0 + usize::from(index + 1 < glyphs.len()))
        .sum::<usize>();
    if width > MAX_LINE_WIDTH {
        return Err(AllianceBannerError::BannerTooWide { width });
    }

    let mut output = String::from("\n");
    if glyphs.is_empty() {
        return Ok(output);
    }

    let first_row = (0..15)
        .find(|row| {
            glyphs
                .iter()
                .any(|glyph| banner_font::FONT[*glyph].1[*row] != 0)
        })
        .expect("every supported glyph has visible rows");
    let last_row = (0..15)
        .rev()
        .find(|row| {
            glyphs
                .iter()
                .any(|glyph| banner_font::FONT[*glyph].1[*row] != 0)
        })
        .expect("every supported glyph has visible rows");

    let padding = (WINDOW_WIDTH - width) / 2;
    for row in first_row..=last_row {
        output.push_str(&" ".repeat(padding));
        for (glyph_position, glyph) in glyphs.iter().enumerate() {
            let (glyph_width, bitmap) = &banner_font::FONT[*glyph];
            for column in 0..*glyph_width {
                let bit = 1_u16 << (glyph_width - column - 1);
                output.push(if bitmap[row] & bit == 0 { ' ' } else { '@' });
            }
            if glyph_position + 1 < glyphs.len() {
                output.push(' ');
            }
        }
        output.push('\n');
    }
    Ok(output)
}

fn glyph_index(character: char) -> Option<usize> {
    match character {
        '0'..='9' => Some(character as usize - '0' as usize),
        'A'..='Z' => Some(10 + character as usize - 'A' as usize),
        'a'..='z' => Some(36 + character as usize - 'a' as usize),
        _ => None,
    }
}

fn render_cartouche(details: BannerDetails<'_>) -> Result<String, AllianceBannerError> {
    let lower_tool = details.tool.to_ascii_lowercase();
    let mut lines = vec![Some(format!(
        "Alliance CAD System {},\"{lower_tool} {}",
        details.alliance_version, details.tool_version
    ))];
    lines.push(Some(format!(
        "Copyright (c) {}-{},\"ASIM/LIP6/UPMC",
        details.copyright_start_year, details.year
    )));
    lines.push(details.authors.map(|value| format!("Author(s):\"{value}")));
    lines.push(
        details
            .contributors
            .map(|value| format!("Contributor(s):\"{value}")),
    );
    lines.push(Some(
        "E-mail        :\"alliance-users@asim.lip6.fr".to_owned(),
    ));

    let comment_width = details.comment.len();
    if comment_width > MAX_LINE_WIDTH {
        return Err(AllianceBannerError::CartoucheTooWide {
            width: comment_width,
        });
    }
    let max_width = lines
        .iter()
        .filter_map(Option::as_ref)
        .map(String::len)
        .max()
        .expect("the cartouche always includes the email line");
    if max_width > MAX_LINE_WIDTH {
        return Err(AllianceBannerError::CartoucheTooWide { width: max_width });
    }

    let mut output = String::from("\n");
    output.push_str(&" ".repeat((WINDOW_WIDTH - comment_width) / 2));
    output.push_str(details.comment);
    output.push_str("\n\n");

    for detail in lines.into_iter().flatten() {
        let (label, value) = detail
            .split_once('\"')
            .expect("Alliance cartouche lines have a quoted divider");
        output.push_str(&" ".repeat((WINDOW_WIDTH - max_width) / 2));
        output.push_str(label);
        output.push_str(&" ".repeat(max_width - detail.len() + 1));
        output.push_str(value);
        output.push('\n');
    }
    output.push('\n');
    Ok(output)
}

fn current_utc_year() -> i32 {
    let now = SystemTime::now();
    let days_since_epoch = match now.duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_secs() / 86_400).unwrap_or(i64::MAX),
        Err(error) => -i64::try_from(error.duration().as_secs() / 86_400).unwrap_or(i64::MAX),
    };
    year_from_days(days_since_epoch)
}

fn year_from_days(days_since_epoch: i64) -> i32 {
    let shifted_days = days_since_epoch + 719_468;
    let era = if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - 146_096
    }
    .div_euclid(146_097);
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    i32::try_from(year + i64::from(month <= 2)).expect("UTC year fits in i32")
}

#[cfg(test)]
mod tests {
    use super::{
        AllianceBannerError, BannerDetails, alliance_banner_with_contrib, render_art,
        render_at_year, year_from_days,
    };

    #[test]
    fn banner_art_matches_the_alliance_font_and_centers_to_eighty_columns() {
        let art = render_art("A").expect("A is a supported banner character");
        let rows = art.lines().skip(1).collect::<Vec<_>>();
        assert_eq!(rows.len(), 11);
        assert_eq!(rows[0].len(), 46);
        assert_eq!(&rows[0][34..], "      @     ");
        assert_eq!(&rows[7][34..], "   @@@@@@@  ");
        assert_eq!(&rows[10][34..], "@@@@    @@@@");
    }

    #[test]
    fn art_rejects_invalid_characters_and_content_wider_than_eighty_columns() {
        assert_eq!(
            render_art("chip-1"),
            Err(AllianceBannerError::InvalidToolCharacter('-'))
        );
        assert_eq!(
            render_art("AAAAAAA"),
            Err(AllianceBannerError::BannerTooWide { width: 90 })
        );
    }

    #[test]
    fn cartouche_renders_optional_authors_and_contributors_with_fixed_year() {
        let rendered = render_at_year(BannerDetails {
            tool: "MyTool",
            tool_version: "1.2",
            comment: "Logic synthesis",
            copyright_start_year: "1990",
            alliance_version: "5.1",
            authors: Some("Ada Lovelace"),
            contributors: Some("Grace Hopper"),
            year: 2024,
        })
        .expect("banner fields fit in the Alliance buffers");

        assert!(rendered.contains("Alliance CAD System 5.1,"));
        assert!(rendered.contains("mytool 1.2\n"));
        assert!(rendered.contains("Copyright (c) 1990-2024,"));
        assert!(rendered.contains("ASIM/LIP6/UPMC\n"));
        assert!(rendered.contains("Author(s):"));
        assert!(rendered.contains("Ada Lovelace\n"));
        assert!(rendered.contains("Contributor(s):"));
        assert!(rendered.contains("Grace Hopper\n"));
        assert!(!rendered.contains('"'));
        assert!(rendered.ends_with("\n\n"));
    }

    #[test]
    fn c_strings_stop_at_the_first_nul_and_missing_author_rows_are_omitted() {
        let rendered = alliance_banner_with_contrib(
            "A\0-invalid",
            "2\0ignored",
            "Comment",
            "2000",
            "5.1",
            None,
            None,
        )
        .expect("the C-string prefixes are valid");
        assert!(rendered.contains("Alliance CAD System 5.1,"));
        assert!(rendered.contains("a 2\n"));
        assert!(!rendered.contains("Author(s):"));
        assert!(!rendered.contains("Contributor(s):"));
    }

    #[test]
    fn utc_year_conversion_handles_epoch_and_leap_day_boundaries() {
        assert_eq!(year_from_days(0), 1970);
        assert_eq!(year_from_days(11_015), 2000);
        assert_eq!(year_from_days(19_782), 2024);
        assert_eq!(year_from_days(-1), 1969);
    }
}

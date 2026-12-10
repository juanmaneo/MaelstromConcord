use jiff::{Timestamp, tz::TimeZone};
use maelstrom_concord::maelstrom::crlcore::banner::Banner;

#[test]
fn copyright_year_matches_the_system_local_calendar_year() {
    let local_year = Timestamp::now().to_zoned(TimeZone::system()).year();
    let banner =
        Banner::new("", "", "", "2008", "", "").expect("a banner with an empty name should render");

    assert!(
        banner
            .get_print()
            .contains(&format!("Copyright (c) 2008-{local_year},")),
        "copyright should use the current system-local year"
    );
}

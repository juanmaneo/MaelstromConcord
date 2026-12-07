//! Lookup tables for FLUTE (`readLUT` in `flute/src/3.1/flute.cpp`).
//!
//! `POWV9.dat` lists, for every pin-order group of degrees 4 to 9, the
//! solutions that the wirelength and routing searches use. `POST9.dat` holds the
//! routing data of the same solutions as fixed-size binary records. The reader
//! walks both files in the same order as the C original. Malformed input yields a
//! [`FluteError::LutFormat`] instead of reading past the buffer.
//!
//! The tables are embedded with `include_bytes!` so the library needs no install
//! directory at run time. The C original reads them from `share/flute/3.1` (or the
//! working directory); [`Lut::from_directory`] and [`Lut::from_files`] keep that
//! option.

use std::fs;
use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::OnceLock;

use super::{DPARAM, FluteError};

const POWV_FILE: &str = "POWV9.dat";
const POST_FILE: &str = "POST9.dat";
const INSTALL_SUBDIR: &str = "share/flute/3.1";
const MIN_DEGREE: usize = 4;

/// Number of pin-order groups per degree (`numgrp` in `flute.cpp`).
const NUM_GROUPS: [usize; DPARAM + 1] = [0, 0, 0, 0, 6, 30, 180, 1260, 10080, 90720];

/// Number of `seg` slots in a solution (`seg[11]` in `struct csoln`).
const SEG_LEN: usize = 11;

/// Longest solution line the C reader accepts (`fgets(line, 32, ...)`).
const MAX_LINE_LEN: usize = 31;

const EMBEDDED_POWV: &[u8] = include_bytes!("data/POWV9.dat");
const EMBEDDED_POST: &[u8] = include_bytes!("data/POST9.dat");

static EMBEDDED: OnceLock<Lut> = OnceLock::new();

/// One Steiner-tree solution of a pin-order group (`struct csoln`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Csoln {
    /// Parent of the root in the wirelength-vector tree.
    pub parent: u8,
    /// Additive run from index 0 upward, subtractive run from index 10 downward.
    /// Each run ends with a zero entry.
    pub seg: [u8; SEG_LEN],
    /// Row/column codes of the Steiner points, stored as `charnum` values.
    pub rowcol: [u8; DPARAM - 2],
    /// Branch neighbor indices, two nibbles per POST byte.
    pub neighbor: [u8; 2 * DPARAM - 2],
}

/// Position of a group's solutions inside [`Lut::solutions`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Group {
    start: usize,
    len: usize,
}

/// The FLUTE lookup tables for degrees 4 to [`DPARAM`].
#[derive(Debug)]
pub struct Lut {
    solutions: Vec<Csoln>,
    /// Indexed by degree. Degrees below 4 have no groups.
    groups: Vec<Vec<Group>>,
}

impl Lut {
    /// Returns the tables compiled into the library, parsed once on first use.
    ///
    /// # Panics
    ///
    /// Panics only if the bundled data is corrupt. The crate's tests parse the
    /// bundled files, so a failure is caught before release.
    pub fn embedded() -> &'static Lut {
        EMBEDDED.get_or_init(|| {
            Lut::from_bytes(EMBEDDED_POWV, EMBEDDED_POST)
                .expect("embedded FLUTE tables must parse; see tests/maelstrom_flute_lut.rs")
        })
    }

    /// Reads the tables from `directory/share/flute/3.1/`, the layout of a
    /// Coriolis installation.
    pub fn from_directory(directory: &Path) -> Result<Self, FluteError> {
        let dir = directory.join(INSTALL_SUBDIR);
        Self::from_files(&dir.join(POWV_FILE), &dir.join(POST_FILE))
    }

    /// Reads the tables from explicit file paths.
    pub fn from_files(powv: &Path, post: &Path) -> Result<Self, FluteError> {
        let powv_bytes = read_table(powv)?;
        let post_bytes = read_table(post)?;
        Self::from_bytes(&powv_bytes, &post_bytes)
    }

    /// Parses the contents of `POWV9.dat` and `POST9.dat`.
    pub fn from_bytes(powv: &[u8], post: &[u8]) -> Result<Self, FluteError> {
        parse(powv, post, MIN_DEGREE..=DPARAM)
    }

    /// Returns the solutions of pin-order group `group` at degree `d`.
    ///
    /// # Panics
    ///
    /// Panics if `d` is not in `4..=DPARAM` or `group >= group_count(d)`.
    pub fn solutions(&self, d: usize, group: usize) -> &[Csoln] {
        let g = self.groups[d][group];
        &self.solutions[g.start..g.start + g.len]
    }

    /// Returns the number of pin-order groups at degree `d`.
    pub fn group_count(&self, d: usize) -> usize {
        self.groups[d].len()
    }
}

fn read_table(path: &Path) -> Result<Vec<u8>, FluteError> {
    fs::read(path).map_err(|source| FluteError::LutRead {
        path: path.to_path_buf(),
        source,
    })
}

/// Maps a byte to its code in the table files (`charnum` in `readLUT`).
fn charnum(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        // Every byte from 'A' up is a letter code, as in the C original.
        b'A'..=u8::MAX => byte - b'A' + 10,
        _ => 0,
    }
}

fn parse(powv: &[u8], post: &[u8], degrees: RangeInclusive<usize>) -> Result<Lut, FluteError> {
    let mut powv = Cursor::new(POWV_FILE, powv);
    let mut post = Cursor::new(POST_FILE, post);
    let mut solutions = Vec::new();
    let mut groups = vec![Vec::new(); DPARAM + 1];

    for d in degrees {
        powv.read_header(d)?;
        post.read_header(d)?;
        let mut degree_groups: Vec<Group> = Vec::with_capacity(NUM_GROUPS[d]);

        for k in 0..NUM_GROUPS[d] {
            let ns = usize::from(charnum(powv.next_byte()?));
            if ns == 0 {
                // Alias: this group shares the solutions of an earlier group.
                let kk = powv.read_uint_line()?;
                let target = degree_groups.get(kk).copied().ok_or_else(|| {
                    powv.error(format!(
                        "group {k} aliases group {kk}, which is not earlier"
                    ))
                })?;
                degree_groups.push(target);
            } else {
                powv.expect(b'\n')?;
                let start = solutions.len();
                for _ in 0..ns {
                    solutions.push(parse_solution(&mut powv, &mut post, d)?);
                }
                degree_groups.push(Group { start, len: ns });
            }
        }
        groups[d] = degree_groups;
    }

    powv.finish()?;
    post.finish()?;
    Ok(Lut { solutions, groups })
}

/// Parses one solution: a line of `POWV9.dat` plus its record in `POST9.dat`.
fn parse_solution(powv: &mut Cursor, post: &mut Cursor, d: usize) -> Result<Csoln, FluteError> {
    let mut line = powv.line()?;
    let mut csoln = Csoln {
        parent: charnum(line.next_byte()?),
        ..Csoln::default()
    };
    let additive_end = read_additive(&mut line, &mut csoln.seg)?;
    let subtractive_end = read_subtractive(&mut line, &mut csoln.seg)?;
    if additive_end > subtractive_end {
        return Err(line.error("additive and subtractive segments overlap"));
    }
    line.finish()?;

    let rowcol = post.take(d - 2)?;
    for (dst, &byte) in csoln.rowcol.iter_mut().zip(rowcol) {
        *dst = charnum(byte);
    }

    // The C reader ignores the last byte of each record, which is always a
    // newline in the shipped tables. Requiring it catches misaligned records.
    let nibbles = post.take(d)?;
    if nibbles[d - 1] != b'\n' {
        return Err(post.error("POST record does not end with a newline"));
    }
    for (index, &byte) in nibbles[..d - 1].iter().enumerate() {
        csoln.neighbor[2 * index] = byte / 16;
        csoln.neighbor[2 * index + 1] = byte % 16;
    }
    Ok(csoln)
}

/// Reads the additive run from index 0 up to its zero terminator and returns the
/// terminator's index.
fn read_additive(line: &mut Cursor, seg: &mut [u8; SEG_LEN]) -> Result<usize, FluteError> {
    let mut j = 0;
    loop {
        if j == SEG_LEN {
            return Err(line.error("additive segment does not terminate"));
        }
        let value = charnum(line.next_byte()?);
        seg[j] = value;
        if value == 0 {
            return Ok(j);
        }
        j += 1;
    }
}

/// Reads the subtractive run from index 10 down to its zero terminator and
/// returns the terminator's index.
fn read_subtractive(line: &mut Cursor, seg: &mut [u8; SEG_LEN]) -> Result<usize, FluteError> {
    let mut j = SEG_LEN - 1;
    loop {
        let value = charnum(line.next_byte()?);
        seg[j] = value;
        if value == 0 {
            return Ok(j);
        }
        if j == 0 {
            return Err(line.error("subtractive segment does not terminate"));
        }
        j -= 1;
    }
}

/// Byte cursor over a table file or over one solution line of it.
struct Cursor<'a> {
    file: &'static str,
    bytes: &'a [u8],
    pos: usize,
    /// Offset of `bytes[0]` within the file, for error messages.
    base: usize,
}

impl<'a> Cursor<'a> {
    fn new(file: &'static str, bytes: &'a [u8]) -> Self {
        Self {
            file,
            bytes,
            pos: 0,
            base: 0,
        }
    }

    fn error(&self, detail: impl Into<String>) -> FluteError {
        FluteError::LutFormat {
            file: self.file,
            offset: self.base + self.pos,
            detail: detail.into(),
        }
    }

    fn next_byte(&mut self) -> Result<u8, FluteError> {
        let byte = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| self.error("unexpected end of data"))?;
        self.pos += 1;
        Ok(byte)
    }

    fn expect(&mut self, expected: u8) -> Result<(), FluteError> {
        let found = self.next_byte()?;
        if found == expected {
            Ok(())
        } else {
            Err(self.error(format!("expected byte {expected:#04x}, found {found:#04x}")))
        }
    }

    fn read_uint(&mut self) -> Result<usize, FluteError> {
        let start = self.pos;
        while self.bytes.get(self.pos).is_some_and(u8::is_ascii_digit) {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.error("expected a decimal number"));
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()
            .and_then(|digits| digits.parse().ok())
            .ok_or_else(|| self.error("decimal number out of range"))
    }

    /// Reads `d=<n>\n` and checks that `n` is the expected degree.
    fn read_header(&mut self, d: usize) -> Result<(), FluteError> {
        self.expect(b'd')?;
        self.expect(b'=')?;
        let found = self.read_uint()?;
        self.expect(b'\n')?;
        if found == d {
            Ok(())
        } else {
            Err(self.error(format!("expected header d={d}, found d={found}")))
        }
    }

    /// Reads an alias index `<n>\n` written after a group's zero count.
    fn read_uint_line(&mut self) -> Result<usize, FluteError> {
        let value = self.read_uint()?;
        self.expect(b'\n')?;
        Ok(value)
    }

    /// Returns the next line, including its newline, as a cursor of its own.
    /// Mirrors `fgets(line, 32, ...)`: a line longer than 31 bytes is an error
    /// because the C reader would silently truncate it.
    fn line(&mut self) -> Result<Cursor<'a>, FluteError> {
        let bytes = self.bytes;
        let rest = &bytes[self.pos..];
        if rest.is_empty() {
            return Err(self.error("unexpected end of data, expected a solution line"));
        }
        let window = &rest[..rest.len().min(MAX_LINE_LEN)];
        let len = match window.iter().position(|&byte| byte == b'\n') {
            Some(newline) => newline + 1,
            None if rest.len() <= MAX_LINE_LEN => rest.len(),
            None => return Err(self.error("solution line longer than 31 bytes")),
        };
        let line = Cursor {
            file: self.file,
            bytes: &rest[..len],
            pos: 0,
            base: self.base + self.pos,
        };
        self.pos += len;
        Ok(line)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], FluteError> {
        let bytes = self.bytes;
        let end = self
            .pos
            .checked_add(n)
            .filter(|&end| end <= bytes.len())
            .ok_or_else(|| self.error("unexpected end of data in routing record"))?;
        let slice = &bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn finish(&self) -> Result<(), FluteError> {
        if self.pos == self.bytes.len() {
            Ok(())
        } else {
            Err(self.error("unexpected trailing data"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Degree-4 wirelength table: group 0 has one solution, group 2 has two,
    /// and groups 1, 3, 4 and 5 alias earlier groups.
    const POWV_D4: &[u8] = b"d=4\n1\n0$\n00\n2\n04$\n01$\n02\n02\n02\n";
    /// Three 6-byte routing records, one per solution in table order.
    const POST_D4: &[u8] = b"d=4\nIXDUU\nKZABC\nLYBCD\n";
    /// The single routing record that a one-solution table needs.
    const POST_D4_ONE: &[u8] = b"d=4\nIXDUU\n";

    fn parse_d4(powv: &[u8], post: &[u8]) -> Result<Lut, FluteError> {
        parse(powv, post, 4..=4)
    }

    /// Returns the detail of a format error, failing the test for any other outcome.
    fn format_detail(result: Result<Lut, FluteError>) -> String {
        match result {
            Err(FluteError::LutFormat { detail, .. }) => detail,
            Err(other) => panic!("expected a format error, got {other}"),
            Ok(_) => panic!("expected a format error, got a table"),
        }
    }

    /// Degree-4 table with one group whose line is `line`, followed by five
    /// aliases of that group.
    fn one_group_powv(line: &str) -> Vec<u8> {
        format!("d=4\n1\n{line}00\n00\n00\n00\n00\n").into_bytes()
    }

    #[test]
    fn charnum_matches_c_reader() {
        assert_eq!(charnum(b'0'), 0);
        assert_eq!(charnum(b'9'), 9);
        assert_eq!(charnum(b'A'), 10);
        assert_eq!(charnum(b'X'), 33);
        assert_eq!(charnum(b'$'), 0);
        assert_eq!(charnum(b'\n'), 0);
        assert_eq!(charnum(u8::MAX), 200);
    }

    #[test]
    fn synthetic_degree_four_parses_groups_and_aliases() {
        let lut = parse_d4(POWV_D4, POST_D4).unwrap();
        assert_eq!(lut.group_count(4), 6);
        assert_eq!(lut.solutions(4, 0).len(), 1);
        assert_eq!(lut.solutions(4, 1), lut.solutions(4, 0));
        assert_eq!(lut.solutions(4, 2).len(), 2);
        assert_eq!(lut.solutions(4, 3), lut.solutions(4, 2));
        assert_eq!(lut.solutions(4, 5), lut.solutions(4, 2));

        let first = lut.solutions(4, 0)[0];
        assert_eq!(first.parent, 0);
        assert_eq!(first.seg, [0; SEG_LEN]);
        assert_eq!(&first.rowcol[..2], &[18, 33]);
        assert_eq!(&first.rowcol[2..], &[0; DPARAM - 4]);
        assert_eq!(&first.neighbor[..6], &[4, 4, 5, 5, 5, 5]);
        assert_eq!(&first.neighbor[6..], &[0; 2 * DPARAM - 2 - 6]);

        let second = lut.solutions(4, 2);
        assert_eq!(second[0].parent, 0);
        assert_eq!(second[0].seg, [4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&second[0].rowcol[..2], &[20, 35]);
        assert_eq!(&second[0].neighbor[..6], &[4, 1, 4, 2, 4, 3]);
        assert_eq!(second[1].seg, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&second[1].rowcol[..2], &[21, 34]);
        assert_eq!(&second[1].neighbor[..6], &[4, 2, 4, 3, 4, 4]);
    }

    #[test]
    fn additive_and_subtractive_segments_are_stored_by_index() {
        let lut = parse_d4(&one_group_powv("056$12\n"), POST_D4_ONE).unwrap();
        let csoln = lut.solutions(4, 0)[0];
        assert_eq!(csoln.seg, [5, 6, 0, 0, 0, 0, 0, 0, 0, 2, 1]);
    }

    #[test]
    fn subtractive_run_only() {
        let lut = parse_d4(&one_group_powv("0$12\n"), POST_D4_ONE).unwrap();
        assert_eq!(
            lut.solutions(4, 0)[0].seg,
            [0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1]
        );
    }

    #[test]
    fn alias_must_name_an_earlier_group() {
        let detail = format_detail(parse_d4(b"d=4\n1\n0$\n01\n", POST_D4));
        assert_eq!(detail, "group 1 aliases group 1, which is not earlier");
    }

    #[test]
    fn group_header_must_end_with_newline() {
        let detail = format_detail(parse_d4(b"d=4\n1x", b"d=4\n"));
        assert_eq!(detail, "expected byte 0x0a, found 0x78");
    }

    #[test]
    fn alias_needs_an_index() {
        let detail = format_detail(parse_d4(b"d=4\n0\n", b"d=4\n"));
        assert_eq!(detail, "expected a decimal number");
    }

    #[test]
    fn alias_index_must_end_with_newline() {
        let detail = format_detail(parse_d4(b"d=4\n00x", b"d=4\n"));
        assert_eq!(detail, "expected byte 0x0a, found 0x78");
    }

    #[test]
    fn solution_line_longer_than_fgets_buffer_is_rejected() {
        let mut powv = b"d=4\n1\n".to_vec();
        powv.extend(vec![b'0'; 32]);
        powv.push(b'\n');
        let detail = format_detail(parse_d4(&powv, POST_D4));
        assert_eq!(detail, "solution line longer than 31 bytes");
    }

    #[test]
    fn missing_solution_line_is_rejected() {
        let detail = format_detail(parse_d4(b"d=4\n1\n", b"d=4\n"));
        assert_eq!(detail, "unexpected end of data, expected a solution line");
    }

    #[test]
    fn solution_line_truncated_at_end_of_file_is_rejected() {
        let detail = format_detail(parse_d4(b"d=4\n1\n0", b"d=4\n"));
        assert_eq!(detail, "unexpected end of data");
    }

    #[test]
    fn additive_run_must_terminate() {
        let detail = format_detail(parse_d4(&one_group_powv("011111111111\n"), POST_D4));
        assert_eq!(detail, "additive segment does not terminate");
    }

    #[test]
    fn subtractive_run_must_terminate() {
        let detail = format_detail(parse_d4(&one_group_powv("0$11111111111\n"), POST_D4));
        assert_eq!(detail, "subtractive segment does not terminate");
    }

    #[test]
    fn overlapping_segments_are_rejected() {
        let detail = format_detail(parse_d4(&one_group_powv("0123456$12345\n"), POST_D4));
        assert_eq!(detail, "additive and subtractive segments overlap");
    }

    #[test]
    fn solution_line_must_be_fully_consumed() {
        let detail = format_detail(parse_d4(&one_group_powv("0$0\n"), POST_D4));
        assert_eq!(detail, "unexpected trailing data");
    }

    #[test]
    fn routing_record_must_not_be_truncated() {
        let detail = format_detail(parse_d4(POWV_D4, b"d=4\nIX"));
        assert_eq!(detail, "unexpected end of data in routing record");
    }

    #[test]
    fn routing_record_must_end_with_newline() {
        let detail = format_detail(parse_d4(POWV_D4, b"d=4\nIXDUUZ"));
        assert_eq!(detail, "POST record does not end with a newline");
    }

    #[test]
    fn routing_header_must_match_degree() {
        let detail = format_detail(parse_d4(POWV_D4, b"d=5\n"));
        assert_eq!(detail, "expected header d=4, found d=5");
    }

    #[test]
    fn header_must_be_well_formed() {
        assert_eq!(
            format_detail(parse(b"x", b"d=4\n", 4..=4)),
            "expected byte 0x64, found 0x78"
        );
        assert_eq!(
            format_detail(parse(b"d=", b"d=4\n", 4..=4)),
            "expected a decimal number"
        );
        assert_eq!(
            format_detail(parse(b"d=4x", b"d=4\n", 4..=4)),
            "expected byte 0x0a, found 0x78"
        );
        assert_eq!(
            format_detail(parse(b"d=99999999999999999999999\n", b"d=4\n", 4..=4)),
            "decimal number out of range"
        );
    }

    #[test]
    fn trailing_data_is_rejected_in_both_files() {
        let powv = [POWV_D4, b"x"].concat();
        assert_eq!(
            format_detail(parse_d4(&powv, POST_D4)),
            "unexpected trailing data"
        );
        let post = [POST_D4, b"x"].concat();
        assert_eq!(
            format_detail(parse_d4(POWV_D4, &post)),
            "unexpected trailing data"
        );
    }
}

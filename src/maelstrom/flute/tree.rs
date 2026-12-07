//! Routing tree returned by FLUTE (`Branch` and `Tree` in `flute.h`), with the
//! text and gnuplot writers `printtree` and `plottree`.
//!
//! A tree of degree `deg` has `2 * deg - 2` branches. Entries `0..deg` are the
//! pins in increasing y order, entries `deg..2 * deg - 2` are Steiner points.
//! Each branch points to its neighbor by index; the root points to itself.

use std::fmt::{self, Write};

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use super::{Flute, FluteError, SortedPins, adiff, check_pins};

/// One node of a [`Tree`] and the index of the node it connects to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Branch {
    /// x coordinate of the node.
    pub x: Unit,
    /// y coordinate of the node.
    pub y: Unit,
    /// Index of the neighbor, towards the root.
    pub neighbor: usize,
}

/// A rectilinear Steiner tree (`struct Tree` in `flute.h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// Number of pins.
    pub deg: usize,
    /// Total wirelength of the tree.
    pub length: Unit,
    /// Pins followed by Steiner points, `2 * deg - 2` entries when `deg >= 1`.
    pub branch: Vec<Branch>,
}

impl Tree {
    /// A tree of `deg` pins with every branch at the origin and length zero.
    pub(super) fn with_degree(deg: usize) -> Self {
        Self {
            deg,
            length: 0,
            branch: vec![Branch::default(); 2 * deg - 2],
        }
    }

    /// Sum of the Manhattan lengths of all branches (`wirelength` in `flute.cpp`).
    ///
    /// This recomputes the total from the branches. It may differ from
    /// [`Tree::length`] only if the tree was built inconsistently.
    pub fn wirelength(&self) -> Unit {
        self.branch
            .iter()
            .map(|b| {
                let n = self.branch[b.neighbor];
                adiff(b.x, n.x) + adiff(b.y, n.y)
            })
            .sum()
    }

    /// Writes the branch table in the layout of `printtree`: one line per pin,
    /// then one per Steiner point, then an empty line.
    pub fn write_text(&self, out: &mut impl Write) -> fmt::Result {
        for (i, b) in self.branch.iter().enumerate() {
            let label = if i < self.deg { " " } else { "s" };
            writeln!(
                out,
                "{label}{i:<2}:  x={:>4}  y={:>4}  e={}",
                format_g(b.x as f32),
                format_g(b.y as f32),
                b.neighbor
            )?;
        }
        writeln!(out)
    }

    /// Writes each branch and its neighbor as gnuplot points, separated by blank
    /// lines (`plottree` in `flute.cpp`).
    ///
    /// C prints coordinates with `%d` from `int64_t` values. The output is the same
    /// for coordinates within the `int` range, which every net accepted by this
    /// crate satisfies.
    pub fn write_plot(&self, out: &mut impl Write) -> fmt::Result {
        for b in &self.branch {
            let n = self.branch[b.neighbor];
            writeln!(out, "{} {}", b.x, b.y)?;
            write!(out, "{} {}\n\n", n.x, n.y)?;
        }
        Ok(())
    }
}

/// Formats `value` like `printf("%g")`: six significant digits, trailing zeros
/// removed, scientific notation outside `1e-4 <= |value| < 1e6`.
fn format_g(value: f32) -> String {
    let scientific = format!("{:.5e}", f64::from(value));
    let (mantissa, exponent) = scientific
        .split_once('e')
        .expect("`{:e}` output always contains an exponent");
    let exponent: i32 = exponent
        .parse()
        .expect("`{:e}` exponent is always an integer");
    let (sign, mantissa) = match mantissa.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", mantissa),
    };
    let digits = mantissa.replace('.', "");

    if (-4..6).contains(&exponent) {
        let mut out = String::from(sign);
        if exponent >= 0 {
            let split = exponent as usize + 1;
            out.push_str(&digits[..split]);
            let fraction = digits[split..].trim_end_matches('0');
            if !fraction.is_empty() {
                out.push('.');
                out.push_str(fraction);
            }
        } else {
            out.push_str("0.");
            out.push_str(&"0".repeat((-exponent - 1) as usize));
            out.push_str(digits.trim_end_matches('0'));
        }
        out
    } else {
        let mut out = format!("{sign}{}", &digits[..1]);
        let fraction = digits[1..].trim_end_matches('0');
        if !fraction.is_empty() {
            out.push('.');
            out.push_str(fraction);
        }
        let sign = if exponent < 0 { '-' } else { '+' };
        out.push_str(&format!("e{sign}{:02}", exponent.unsigned_abs()));
        out
    }
}

impl Flute<'_> {
    /// Builds the Steiner tree of a net (`flute` in `flute.cpp`).
    ///
    /// Pins may be given in any order. Duplicate pins are dropped first when
    /// `remove_duplicate_pin` is set, which can leave a degree-1 tree.
    ///
    /// # Errors
    ///
    /// Returns [`FluteError::HighDegreeNotPorted`] only when no high-degree
    /// mode is available for the configured accuracy.
    pub fn tree(&self, pins: &[Point]) -> Result<Tree, FluteError> {
        check_pins(pins, 2)?;
        if let [p, q] = pins {
            return Ok(Tree {
                deg: 2,
                length: adiff(p.get_x(), q.get_x()) + adiff(p.get_y(), q.get_y()),
                branch: vec![
                    Branch {
                        x: p.get_x(),
                        y: p.get_y(),
                        neighbor: 1,
                    },
                    Branch {
                        x: q.get_x(),
                        y: q.get_y(),
                        neighbor: 1,
                    },
                ],
            });
        }

        let SortedPins { d, xs, ys, s } = self.sort_pins(pins);
        if d == 1 {
            // Only reachable with `remove_duplicate_pin`. The C original reads
            // past the end of the arrays here, so no tree is defined.
            return Ok(Tree::with_degree(1));
        }
        self.flutes_alld(d, &xs, &ys, &s, self.options().accuracy)
    }
}

/// Largest degree served by the medium-degree search at accuracy `acc`
/// (`D1` in `flute.h`, evaluated without the C `int` overflow).
fn medium_limit(acc: i32) -> i64 {
    25 + 120 / (i64::from(acc) * i64::from(acc))
}

/// Largest degree served by iterative MR (`D2` in `flute.h`).
fn high_degree_mr_limit(acc: i32) -> i64 {
    if acc <= 6 {
        500
    } else {
        75 + 5 * i64::from(acc)
    }
}

impl Flute<'_> {
    /// Dispatches on degree: lookup table, medium-degree search, or the
    /// high-degree search (`flutes_ALLD` in `flute.h`).
    pub(super) fn flutes_alld(
        &self,
        d: usize,
        xs: &[Unit],
        ys: &[Unit],
        s: &[usize],
        acc: i32,
    ) -> Result<Tree, FluteError> {
        if d <= super::DPARAM || d as i64 <= medium_limit(acc) {
            Ok(self.flutes_lmd(d, xs, ys, s, acc))
        } else if d as i64 <= high_degree_mr_limit(acc) {
            Ok(self.flutes_hd_mr(d, xs, ys, s, acc))
        } else {
            self.flutes_hd_am(d, xs, ys, s, acc)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_g;

    #[test]
    fn format_g_matches_printf() {
        let cases: [(f32, &str); 10] = [
            (0.0, "0"),
            (5.0, "5"),
            (-5.0, "-5"),
            (123456.0, "123456"),
            (1234567.0, "1.23457e+06"),
            (1234565.0, "1.23456e+06"),
            (0.5, "0.5"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (-1234567890.0, "-1.23457e+09"),
        ];
        for (value, expected) in cases {
            assert_eq!(format_g(value), expected, "value {value}");
        }
    }
}

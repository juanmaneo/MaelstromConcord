//! Rust port of the Coriolis FLUTE 3.1 rectilinear Steiner tree library
//! (`flute/src/3.1` in Coriolis v2.5.4).
//!
//! The C globals (`ACCURACY`, `LOCAL_REFINEMENT`, `REMOVE_DUPLICATE_PIN` and the
//! lookup tables) become the fields of [`Flute`], so several configurations can
//! coexist in one process.

use std::error::Error;
use std::fmt;
use std::path::PathBuf;

use crate::maelstrom::Unit;
use crate::maelstrom::point::Point;

use self::lut::Lut;

pub mod dist;
pub mod heap;
pub mod lut;
pub mod mst2;
pub mod neighbors;
pub mod wl;

mod high_degree_am;
mod high_degree_mr;
mod high_degree_mr_iter;
mod ld;
mod md;
mod merge;
mod refine;
mod tree;

pub use tree::{Branch, Tree};

/// Largest coordinate magnitude accepted at the API boundary. The C original
/// narrows coordinate differences to `int` in its neighbor comparator, so
/// larger coordinates have no defined behavior there. Bounding the input keeps
/// every intermediate value comfortably inside `i64`.
pub const MAX_COORDINATE_MAGNITUDE: Unit = 1 << 28;

/// Largest degree served by the lookup tables (`DPARAM` in `flute.h`).
pub const DPARAM: usize = 9;

/// Largest supported net degree (`MAXD` in `flute.h`).
pub const MAXD: usize = 150;

/// Largest number of pin-order solutions in one group at degree [`DPARAM`]
/// (`MPOWV` in `flute.cpp`).
const MPOWV: usize = 79;

/// Default accuracy (`ACCURACY` in `flute.h`).
pub const DEFAULT_ACCURACY: i32 = 3;

/// Compile-time configuration of the C original (`flute.h`), now run-time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Search effort (`acc` in `flute.cpp`). Must be at least 1.
    pub accuracy: i32,
    /// Apply local refinement to the routing tree (`LOCAL_REFINEMENT`).
    pub local_refinement: bool,
    /// Drop duplicate pins before searching (`REMOVE_DUPLICATE_PIN`).
    pub remove_duplicate_pin: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            accuracy: DEFAULT_ACCURACY,
            local_refinement: false,
            remove_duplicate_pin: false,
        }
    }
}

/// Errors raised while loading FLUTE data or validating its input.
#[derive(Debug)]
#[non_exhaustive]
pub enum FluteError {
    /// A lookup-table file could not be read.
    LutRead {
        /// Path that failed to open or read.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// A lookup-table file does not follow the layout `readLUT` expects.
    LutFormat {
        /// Name of the offending table file (`POWV9.dat` or `POST9.dat`).
        file: &'static str,
        /// Byte offset where the problem was detected.
        offset: usize,
        /// Human-readable description of the mismatch.
        detail: String,
    },
    /// The accuracy is below 1. The C original divides by it (`D1`) or runs a
    /// search with no iterations, so only positive values are meaningful.
    InvalidAccuracy {
        /// Rejected accuracy.
        accuracy: i32,
    },
    /// The number of pins is outside the range the operation supports.
    InvalidDegree {
        /// Number of pins supplied.
        degree: usize,
        /// Smallest supported number of pins.
        min: usize,
        /// Largest supported number of pins ([`MAXD`]).
        max: usize,
    },
    /// A pin coordinate exceeds [`MAX_COORDINATE_MAGNITUDE`].
    CoordinateOutOfRange {
        /// Rejected coordinate.
        value: Unit,
    },
    /// The net needs a high-degree mode not yet ported for the configured
    /// accuracy (currently accuracy greater than six).
    HighDegreeNotPorted {
        /// Number of pins in the net.
        degree: usize,
    },
}

impl fmt::Display for FluteError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LutRead { path, source } => {
                write!(
                    formatter,
                    "cannot read FLUTE table {}: {source}",
                    path.display()
                )
            }
            Self::LutFormat {
                file,
                offset,
                detail,
            } => write!(
                formatter,
                "malformed FLUTE table {file} at byte {offset}: {detail}"
            ),
            Self::InvalidAccuracy { accuracy } => {
                write!(
                    formatter,
                    "FLUTE accuracy must be at least 1, got {accuracy}"
                )
            }
            Self::InvalidDegree { degree, min, max } => write!(
                formatter,
                "FLUTE net has {degree} pins, expected between {min} and {max}"
            ),
            Self::CoordinateOutOfRange { value } => write!(
                formatter,
                "FLUTE coordinate {value} is outside +/-{MAX_COORDINATE_MAGNITUDE}"
            ),
            Self::HighDegreeNotPorted { degree } => write!(
                formatter,
                "FLUTE high-degree search (degree {degree}) is not ported yet"
            ),
        }
    }
}

impl Error for FluteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::LutRead { source, .. } => Some(source),
            Self::LutFormat { .. }
            | Self::InvalidAccuracy { .. }
            | Self::InvalidDegree { .. }
            | Self::CoordinateOutOfRange { .. }
            | Self::HighDegreeNotPorted { .. } => None,
        }
    }
}

/// A FLUTE instance: lookup tables plus the configuration the C globals held.
#[derive(Debug, Clone, Copy)]
pub struct Flute<'a> {
    lut: &'a Lut,
    options: Options,
}

impl Flute<'static> {
    /// Creates an instance backed by the tables compiled into the library.
    pub fn embedded(options: Options) -> Result<Self, FluteError> {
        Self::new(Lut::embedded(), options)
    }
}

impl<'a> Flute<'a> {
    /// Creates an instance backed by `lut`.
    pub fn new(lut: &'a Lut, options: Options) -> Result<Self, FluteError> {
        if options.accuracy < 1 {
            return Err(FluteError::InvalidAccuracy {
                accuracy: options.accuracy,
            });
        }
        Ok(Self { lut, options })
    }

    /// Returns the configuration of this instance.
    pub fn options(&self) -> Options {
        self.options
    }
}

/// Checks the pin count and coordinate bounds shared by every entry point.
fn check_pins(pins: &[Point], min: usize) -> Result<(), FluteError> {
    let degree = pins.len();
    if !(min..=MAXD).contains(&degree) {
        return Err(FluteError::InvalidDegree {
            degree,
            min,
            max: MAXD,
        });
    }
    for pin in pins {
        for value in [pin.get_x(), pin.get_y()] {
            if !(-MAX_COORDINATE_MAGNITUDE..=MAX_COORDINATE_MAGNITUDE).contains(&value) {
                return Err(FluteError::CoordinateOutOfRange { value });
            }
        }
    }
    Ok(())
}

/// Absolute difference (`ADIFF` in `flute.h`).
fn adiff(a: Unit, b: Unit) -> Unit {
    (a - b).abs()
}

/// One break-point score in the medium-degree searches.
///
/// The C original computes `(delta - penalty) - coef*diff - dd*dist` with
/// `float` penalty and `dd`, `double` coefficients, and a `float` result. The
/// promotions are kept here, because they decide the order of the breakpoints
/// and therefore which tree is returned.
fn score_term(delta: Unit, penalty: f32, coef: f64, diff: Unit, dd: f32, dist: Unit) -> f32 {
    let rest = ((delta as f32) - penalty) as f64 - coef * (diff as f64);
    (rest - f64::from(dd * (dist as f32))) as f32
}

/// Pins sorted as `flute()` sorts them before the search: `xs[i]` is the i-th
/// x coordinate, `ys[i]` the i-th y coordinate, and `s[i]` the x-rank of the
/// pin with the i-th y. Only the first `d` entries are meaningful.
pub(super) struct SortedPins {
    pub(super) d: usize,
    pub(super) xs: [Unit; MAXD],
    pub(super) ys: [Unit; MAXD],
    pub(super) s: [usize; MAXD],
}

impl Flute<'_> {
    /// Sorts the pins and, when `remove_duplicate_pin` is set, drops duplicates
    /// (`flute()` in `flute.cpp`). Pins must be checked and number at least one.
    pub(super) fn sort_pins(&self, pins: &[Point]) -> SortedPins {
        let mut d = pins.len();
        // Pins are referenced by index: `ptp` is the order sorted by x, `o` maps a
        // pin to its x-rank, and `s[i]` is the x-rank of the pin with the i-th y.
        let mut px = [0 as Unit; MAXD + 1];
        let mut py = [0 as Unit; MAXD + 1];
        let mut ptp = [0usize; MAXD + 1];
        let mut o = [0usize; MAXD + 1];
        for (i, pin) in pins.iter().enumerate() {
            px[i] = pin.get_x();
            py[i] = pin.get_y();
            ptp[i] = i;
        }

        for i in 0..d - 1 {
            let mut minidx = i;
            for j in i + 1..d {
                if px[ptp[minidx]] > px[ptp[j]] {
                    minidx = j;
                }
            }
            ptp.swap(i, minidx);
        }

        if self.options.remove_duplicate_pin {
            // `ptp[d]` is a sentinel in C. Bounds checks stand in for it here,
            // which matches C unless a pin has x == -999999.
            let mut j = 0;
            for i in 0..d {
                let mut k = i + 1;
                while k < d && px[ptp[k]] == px[ptp[i]] {
                    if py[ptp[k]] == py[ptp[i]] {
                        break;
                    }
                    k += 1;
                }
                if k == d || px[ptp[k]] != px[ptp[i]] {
                    ptp[j] = ptp[i];
                    j += 1;
                }
            }
            d = j;
        }

        let mut xs = [0 as Unit; MAXD];
        let mut ys = [0 as Unit; MAXD];
        let mut s = [0usize; MAXD];
        for i in 0..d {
            xs[i] = px[ptp[i]];
            o[ptp[i]] = i;
        }

        for i in 0..d - 1 {
            let mut minval = py[ptp[i]];
            let mut minidx = i;
            for j in i + 1..d {
                if minval > py[ptp[j]] {
                    minval = py[ptp[j]];
                    minidx = j;
                }
            }
            ys[i] = py[ptp[minidx]];
            s[i] = o[ptp[minidx]];
            ptp[minidx] = ptp[i];
        }
        ys[d - 1] = py[ptp[d - 1]];
        s[d - 1] = o[ptp[d - 1]];

        SortedPins { d, xs, ys, s }
    }
}

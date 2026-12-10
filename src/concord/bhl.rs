/// Header files installed by the upstream Alliance `bhl` package.
pub const UPSTREAM_HEADERS: &[&str] = &["bhl.h"];

use crate::concord::abl::{Expression, Operator};
use crate::concord::beh::{BehFigure, TIME_FS, TIME_MS, TIME_NS, TIME_PS, TIME_US};

/// The upstream replacement-mode mask type.
pub type ReplacementFlags = u32;

/// Replace output signals during state conversion (`BEH_STA_REPLACE_OUT`).
pub const REPLACE_OUTPUT: ReplacementFlags = 0x01;
/// Replace buses during state conversion (`BEH_STA_REPLACE_BUS`).
pub const REPLACE_BUS: ReplacementFlags = 0x02;
/// Replace auxiliary signals during state conversion (`BEH_STA_REPLACE_AUX`).
pub const REPLACE_AUXILIARY: ReplacementFlags = 0x04;
/// Replace BUX signals during state conversion (`BEH_STA_REPLACE_BUX`).
pub const REPLACE_BUX: ReplacementFlags = 0x08;
/// Replace messages during state conversion (`BEH_STA_REPLACE_MSG`).
pub const REPLACE_MESSAGE: ReplacementFlags = 0x10;
/// Replace registers during state conversion (`BEH_STA_REPLACE_REG`).
pub const REPLACE_REGISTER: ReplacementFlags = 0x20;

/// An invalid STABLE expression in an ABL expression tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameListError {
    /// STABLE must have exactly one atomic operand for its terminal-name rule.
    InvalidStableOperand,
}

impl std::fmt::Display for NameListError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidStableOperand => {
                formatter.write_str("STABLE expression must contain exactly one atom")
            }
        }
    }
}

impl std::error::Error for NameListError {}

/// A figure whose time unit is not one of the five Alliance units
/// (`beh_error(70)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeUnitError {
    /// The unrecognized `TIME_UNIT` code.
    pub code: u8,
}

impl std::fmt::Display for TimeUnitError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "unknown time unit code {}", self.code)
    }
}

impl std::error::Error for TimeUnitError {}

/// Returns the suffix of the figure's time unit (`beh_gettimeunit`).
///
/// The result is `fs`, `ps`, `ns`, `us` or `ms`. The upstream function
/// reports an unknown code through `beh_error(70, NULL)` (which does not exit)
/// and returns an empty string; this port returns a typed error instead.
///
/// # Errors
///
/// Returns [`TimeUnitError`] when `time_unit` is not one of the `TIME_*` codes.
pub const fn time_unit(figure: &BehFigure) -> Result<&'static str, TimeUnitError> {
    match figure.time_unit {
        TIME_FS => Ok("fs"),
        TIME_PS => Ok("ps"),
        TIME_NS => Ok("ns"),
        TIME_US => Ok("us"),
        TIME_MS => Ok("ms"),
        code => Err(TimeUnitError { code }),
    }
}

/// Collects terminal names in expression order, preserving duplicates.
///
/// The constants `'0'`, `'1'`, and `'d'` are omitted. A STABLE operation emits
/// its delayed name first (`name'delayed`) and then the original name, matching
/// Alliance's head-inserted chain ordering.
///
/// # Errors
///
/// Returns [`NameListError::InvalidStableOperand`] when STABLE does not contain exactly
/// one atomic operand.
pub fn terminal_names(expression: &Expression) -> Result<Vec<String>, NameListError> {
    let mut names = Vec::new();
    collect_terminal_names(expression, &mut names)?;
    Ok(names)
}

/// Collects unique terminal names, retaining the first occurrence of each value.
///
/// # Errors
///
/// Returns [`NameListError::InvalidStableOperand`] when STABLE does not contain exactly
/// one atomic operand.
pub fn unique_terminal_names(expression: &Expression) -> Result<Vec<String>, NameListError> {
    let mut names = Vec::new();
    for name in terminal_names(expression)? {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

fn collect_terminal_names(
    expression: &Expression,
    names: &mut Vec<String>,
) -> Result<(), NameListError> {
    match expression {
        Expression::Atom(name) => {
            if !matches!(name.as_str(), "'0'" | "'1'" | "'d'") {
                names.push(name.clone());
            }
        }
        Expression::Operation {
            operator: Operator::Stable,
            operands,
        } => match operands.as_slice() {
            [Expression::Atom(name)] => {
                names.push(format!("{name}'delayed"));
                names.push(name.clone());
            }
            _ => return Err(NameListError::InvalidStableOperand),
        },
        Expression::Operation { operands, .. } => {
            for operand in operands {
                collect_terminal_names(operand, names)?;
            }
        }
    }
    Ok(())
}

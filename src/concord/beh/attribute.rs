//! Rewriting of the VHDL `'stable` and `'delayed` attributes in ABL
//! expressions (`beh_expstable`, `beh_expdelayed`, `beh_rplstable`,
//! `beh_rpldelayed`).

use std::fmt;

use crate::concord::abl::{Expression, Operator};
use crate::concord::mbk::util::lowercase;

/// A failed attribute rewrite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttributeError {
    /// A STABLE operation whose first operand is not an atom; upstream reads
    /// garbage memory in that case.
    InvalidStableOperand,
}

impl fmt::Display for AttributeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidStableOperand => "STABLE needs an atom as its first operand",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for AttributeError {}

fn not_xor(first: String, second: String) -> Expression {
    Expression::Operation {
        operator: Operator::Not,
        operands: vec![Expression::Operation {
            operator: Operator::Xor,
            operands: vec![Expression::Atom(first), Expression::Atom(second)],
        }],
    }
}

/// Builds `NOT (signal XOR signal'delayed)`, the expansion of `signal'stable`
/// (`beh_expstable`).
///
/// The signal name is used as given; the delayed name is interned.
#[must_use]
pub fn stable_expression(signal: &str) -> Expression {
    not_xor(signal.to_owned(), lowercase(&format!("{signal}'delayed")))
}

/// Builds `NOT (signal XOR signal'stable)` from a `signal'delayed` name
/// (`beh_expdelayed`).
///
/// Everything from the first quote of `delayed` on is dropped to get the signal
/// name; both names are interned.
#[must_use]
pub fn delayed_expression(delayed: &str) -> Expression {
    let signal = delayed.split('\'').next().unwrap_or(delayed);
    not_xor(lowercase(signal), lowercase(&format!("{signal}'stable")))
}

/// Replaces every STABLE operation by its expansion (`beh_rplstable`).
///
/// Operations are rebuilt operand by operand; atoms are copied unchanged.
///
/// # Errors
///
/// Returns [`AttributeError::InvalidStableOperand`] when a STABLE operation
/// does not start with an atom operand.
pub fn replace_stable(expression: &Expression) -> Result<Expression, AttributeError> {
    match expression {
        Expression::Atom(_) => Ok(expression.clone()),
        Expression::Operation {
            operator: Operator::Stable,
            operands,
        } => match operands.first() {
            Some(Expression::Atom(signal)) => Ok(stable_expression(signal)),
            _ => Err(AttributeError::InvalidStableOperand),
        },
        Expression::Operation { operator, operands } => Ok(Expression::Operation {
            operator: *operator,
            operands: operands
                .iter()
                .map(replace_stable)
                .collect::<Result<Vec<_>, _>>()?,
        }),
    }
}

/// Replaces every atom containing `'delayed` by its expansion
/// (`beh_rpldelayed`).
#[must_use]
pub fn replace_delayed(expression: &Expression) -> Expression {
    match expression {
        Expression::Atom(name) if name.contains("'delayed") => delayed_expression(name),
        Expression::Atom(_) => expression.clone(),
        Expression::Operation { operator, operands } => Expression::Operation {
            operator: *operator,
            operands: operands.iter().map(replace_delayed).collect(),
        },
    }
}
